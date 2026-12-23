//! Session-Übersicht: Kosten, Kosten-Tempo und Kontingent-Anteil je Session, die heute beendeten
//! Sessions und die Prognose bis zum Reset des fünfstündigen Kontingents.
use std::collections::HashSet;

use chrono::{Local, NaiveTime};
use serde::Serialize;
use ts_rs::TS;

use super::cache::ConsumptionCache;
use super::model::QuotaSample;
use super::quota::{median, quota_windows, window_key};
use super::{analysis_cached, transcript_meta, transcript_of};
use crate::db::consumption::{self as rows, OverviewSession};
use crate::db::{Database, quota as quota_rows};

const MINUTE_MS: f64 = 60_000.0;
const TEMPO_WINDOW_MINUTES: f64 = 15.0;
const MIN_TEMPO_SPAN_MINUTES: f64 = 2.0;
const FIVE_HOURS_MS: f64 = 5.0 * 60.0 * MINUTE_MS;
/// Drei Tage decken mehr als 14 Fenster zu je fünf Stunden ab.
const SAMPLE_HISTORY_MS: f64 = 72.0 * 60.0 * MINUTE_MS;
const MEDIAN_WINDOWS: usize = 14;
const CAUTION_PERCENT: f64 = 85.0;
const CRITICAL_PERCENT: f64 = 100.0;
const MODEL_PREFIX: &str = "claude-";
const MODEL_MIN_PARTS: usize = 2;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SessionCost {
    pub session_id: String,
    /// Ganze Session, API-Gegenwert.
    pub usd: f64,
    /// Kosten der letzten 15 Minuten geteilt durch 15.
    pub usd_per_min: f64,
    /// Prozentpunkte des laufenden Fünf-Stunden-Fensters.
    pub quota_share: Option<f64>,
    pub usd_estimated: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EndedSession {
    pub session_id: String,
    pub project_id: String,
    pub name: String,
    /// Änderungszeit des Transkripts, Millisekunden seit 1970.
    pub ended_at: f64,
    /// Anzeigename des Hauptmodells.
    pub model: String,
    /// Kosten seit 0:00 Ortszeit.
    pub usd: f64,
    pub quota_share: Option<f64>,
    pub running_ms: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ForecastKind {
    Ok,
    Caution,
    Critical,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuotaForecast {
    /// Aktueller Stand in Prozent.
    pub percent: f64,
    /// Prozentpunkte je Minute; `None` ohne zwei Messpunkte im Abstand von mindestens zwei Minuten.
    pub tempo: Option<f64>,
    /// Millisekunden seit 1970.
    pub resets_at: Option<f64>,
    /// Stand plus Tempo mal Minuten bis zum Reset.
    pub at_reset: Option<f64>,
    /// Nur wenn die 100 Prozent vor dem Reset erreicht werden; Millisekunden seit 1970.
    pub hits_limit_at: Option<f64>,
    pub kind: ForecastKind,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SessionOverview {
    /// Sessions mit laufendem Agenten.
    pub live: Vec<SessionCost>,
    /// Heute beendet, alle; die Oberfläche kürzt.
    pub ended: Vec<EndedSession>,
    /// Stand minus Summe aller Anteile: andere Geräte und claude.ai.
    pub foreign_share: Option<f64>,
    pub forecast: Option<QuotaForecast>,
    pub computed_at: f64,
}

/// Das laufende Fünf-Stunden-Fenster: Beginn, Stand und Umrechnung von Dollar in Prozentpunkte.
struct QuotaWindowNow {
    start_ms: f64,
    resets_ms: f64,
    percent: f64,
    usd_per_percent: Option<f64>,
}

/// Messpunkte und Kennzahlen, kurz in einer Abfrage gelesen; danach bleibt die Verbindung frei.
struct Inputs {
    sessions: Vec<OverviewSession>,
    samples: Vec<QuotaSample>,
    summaries: Vec<super::summary::SummaryRow>,
}

pub fn session_overview(
    database: &Database,
    cache: &ConsumptionCache,
    live_ids: &HashSet<String>,
    now_ms: f64,
) -> Result<SessionOverview, String> {
    let inputs = read_inputs(database, now_ms)?;
    let quota = current_window(&inputs, now_ms);
    let midnight_ms = local_midnight_ms(now_ms);
    let since_ms = quota
        .as_ref()
        .map_or(midnight_ms, |window: &QuotaWindowNow| {
            midnight_ms.min(window.start_ms)
        });

    let mut live = Vec::new();
    let mut ended = Vec::new();
    let mut share_sum = 0.0;
    for session in &inputs.sessions {
        let is_live = live_ids.contains(&session.id);
        let Some(path) = transcript_of(&session.id) else {
            continue;
        };
        let Ok(meta) = transcript_meta(&path) else {
            continue;
        };
        if !is_live && meta.modified < since_ms {
            continue;
        }
        let Ok((receipt, row)) = analysis_cached(database, &session.id, &path, cache) else {
            continue;
        };
        let share = quota.as_ref().and_then(|window: &QuotaWindowNow| {
            let per_percent = window.usd_per_percent.filter(|value: &f64| *value > 0.0)?;
            Some(row.usd_since(window.start_ms) / per_percent)
        });
        share_sum += share.unwrap_or(0.0);
        if is_live {
            live.push(SessionCost {
                session_id: session.id.clone(),
                usd: receipt.usd,
                usd_per_min: row.usd_since(now_ms - TEMPO_WINDOW_MINUTES * MINUTE_MS)
                    / TEMPO_WINDOW_MINUTES,
                quota_share: share,
                usd_estimated: receipt.usd_estimated,
            });
            continue;
        }
        let usd_today = row.usd_since(midnight_ms);
        if meta.modified >= midnight_ms && usd_today > 0.0 {
            ended.push(EndedSession {
                session_id: session.id.clone(),
                project_id: session.project_id.clone(),
                name: session.name.clone(),
                ended_at: meta.modified,
                model: display_model(&row.model),
                usd: usd_today,
                quota_share: share,
                running_ms: session.running_ms,
            });
        }
    }
    let foreign_share = quota
        .as_ref()
        .filter(|window: &&QuotaWindowNow| window.usd_per_percent.is_some())
        .map(|window: &QuotaWindowNow| (window.percent - share_sum).max(0.0));
    Ok(SessionOverview {
        live,
        ended,
        foreign_share,
        forecast: quota
            .as_ref()
            .map(|window: &QuotaWindowNow| forecast_of(&inputs.samples, window, now_ms)),
        computed_at: now_ms,
    })
}

fn read_inputs(database: &Database, now_ms: f64) -> Result<Inputs, String> {
    database
        .with(|connection| {
            Ok(Inputs {
                sessions: rows::overview_sessions(connection)?,
                samples: quota_rows::samples_since(connection, now_ms - SAMPLE_HISTORY_MS)?,
                summaries: rows::load_summaries_light(connection)?,
            })
        })
        .map_err(|error| error.to_string())
}

/// `None`, wenn es keinen Messpunkt gibt oder das Fenster des jüngsten Messpunkts schon vorbei ist.
fn current_window(inputs: &Inputs, now_ms: f64) -> Option<QuotaWindowNow> {
    let latest = inputs
        .samples
        .iter()
        .filter(|sample: &&QuotaSample| sample.resets_at.is_some() && sample.five_hour.is_some())
        .max_by(|first: &&QuotaSample, second: &&QuotaSample| first.at.total_cmp(&second.at))?;
    let resets_at = window_key(latest.resets_at?);
    let resets_ms = resets_at as f64 * 1000.0;
    if resets_ms <= now_ms {
        return None;
    }
    let windows = quota_windows(&inputs.samples, &inputs.summaries);
    let current = windows
        .iter()
        .find(|window: &&super::model::QuotaWindow| window.resets_at == resets_at)
        .and_then(|window: &super::model::QuotaWindow| window.usd_per_percent);
    let usd_per_percent = current.or_else(|| {
        let recent: Vec<f64> = windows
            .iter()
            .rev()
            .filter(|window: &&super::model::QuotaWindow| window.resets_at != resets_at)
            .filter_map(|window: &super::model::QuotaWindow| window.usd_per_percent)
            .take(MEDIAN_WINDOWS)
            .collect();
        median(recent)
    });
    Some(QuotaWindowNow {
        start_ms: resets_ms - FIVE_HOURS_MS,
        resets_ms,
        percent: latest.five_hour? * 100.0,
        usd_per_percent,
    })
}

fn forecast_of(samples: &[QuotaSample], window: &QuotaWindowNow, now_ms: f64) -> QuotaForecast {
    let tempo = tempo_of(samples, window, now_ms);
    let minutes_to_reset = ((window.resets_ms - now_ms) / MINUTE_MS).max(0.0);
    let at_reset =
        tempo.map(|value: f64| (window.percent + value * minutes_to_reset).max(window.percent));
    let hits_limit_at = tempo
        .filter(|value: &f64| *value > 0.0)
        .zip(at_reset)
        .filter(|(_, projected): &(f64, f64)| *projected >= CRITICAL_PERCENT)
        .map(|(value, _): (f64, f64)| {
            now_ms + ((CRITICAL_PERCENT - window.percent).max(0.0) / value) * MINUTE_MS
        });
    let outlook = at_reset.unwrap_or(window.percent);
    let kind = if outlook >= CRITICAL_PERCENT {
        ForecastKind::Critical
    } else if outlook >= CAUTION_PERCENT {
        ForecastKind::Caution
    } else {
        ForecastKind::Ok
    };
    QuotaForecast {
        percent: window.percent,
        tempo,
        resets_at: Some(window.resets_ms),
        at_reset,
        hits_limit_at,
        kind,
    }
}

/// Anstieg in Prozentpunkten je Minute über die Messpunkte der letzten 15 Minuten im selben Fenster.
fn tempo_of(samples: &[QuotaSample], window: &QuotaWindowNow, now_ms: f64) -> Option<f64> {
    let from_ms = now_ms - TEMPO_WINDOW_MINUTES * MINUTE_MS;
    let mut points: Vec<(f64, f64)> = samples
        .iter()
        .filter(|sample: &&QuotaSample| {
            sample.at >= from_ms
                && sample
                    .resets_at
                    .is_some_and(|reset: i64| reset as f64 * 1000.0 == window.resets_ms)
        })
        .filter_map(|sample: &QuotaSample| sample.five_hour.map(|share: f64| (sample.at, share)))
        .collect();
    points.sort_by(|first: &(f64, f64), second: &(f64, f64)| first.0.total_cmp(&second.0));
    let (first_at, first_share) = *points.first()?;
    let (last_at, last_share) = *points.last()?;
    let span_minutes = (last_at - first_at) / MINUTE_MS;
    if points.len() < 2 || span_minutes < MIN_TEMPO_SPAN_MINUTES {
        return None;
    }
    Some((last_share - first_share) * 100.0 / span_minutes)
}

/// Mitternacht der Ortszeit, die `now_ms` enthält, in Millisekunden seit 1970.
fn local_midnight_ms(now_ms: f64) -> f64 {
    let now = chrono::DateTime::from_timestamp_millis(now_ms as i64)
        .map_or_else(Local::now, |stamp| stamp.with_timezone(&Local));
    now.date_naive()
        .and_time(NaiveTime::MIN)
        .and_local_timezone(Local)
        .earliest()
        .map_or(now_ms - 24.0 * 60.0 * MINUTE_MS, |midnight| {
            midnight.timestamp_millis() as f64
        })
}

/// `opus-4-7` wird `Opus 4.7`; dieselbe Schreibweise wie `formatModelName` in der Oberfläche.
fn display_model(model: &str) -> String {
    let bare = model.strip_prefix(MODEL_PREFIX).unwrap_or(model);
    let parts: Vec<&str> = bare.split('-').collect();
    if parts.len() < MODEL_MIN_PARTS {
        return bare.to_owned();
    }
    let family = parts[0];
    let mut letters = family.chars();
    let capitalized: String = letters
        .next()
        .map(|first: char| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default();
    format!("{capitalized} {}", parts[1..].join("."))
}
