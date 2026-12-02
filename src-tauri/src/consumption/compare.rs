//! Vergleich über viele Sessions: Vergleichsgruppe einer Session, Wochenreihen, automatische Marken
//! und ihre Wirkung ([ADR 080](../../../docs/decisions/080-verbrauchsbeleg.md)). Reine Funktionen
//! über die gespeicherten Kennzahlen, ohne Datenbank und ohne Verlauf.
use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, Duration, Months, NaiveDate, NaiveTime};

use super::classify::THEME_BASE;
use super::model::{
    BackfillState, CompareFilter, CompareKpis, CompareView, ComparisonLine, Effect, MarkEffect,
    MetricSeries, SkillSize, WeekPoint,
};
use super::summary::SummaryRow;
use crate::db::consumption::MarkRow;

pub const METRICS: [&str; 6] = [
    "usd",
    "usd_per_call",
    "start",
    "peak",
    "calls",
    "base_share",
];

/// Kennzahlen, die der Beleg einer Session gegen ihre Vergleichsgruppe zeigt.
pub const RECEIPT_METRICS: [&str; 4] = ["usd", "calls", "start", "peak"];

const DAY_MS: f64 = 86_400_000.0;
/// Vergleichsgruppe: gleiche Stufe und Modellfamilie, erster Aufruf in den 30 Tagen davor.
const GROUP_DAYS: f64 = 30.0;
const GROUP_MIN_SESSIONS: usize = 5;
/// Zeichen je Token, wie im Beleg.
const CHARS_PER_TOKEN: f64 = 3.6;
const TOP_SKILLS: usize = 12;
const SKILL_THRESHOLD: f64 = 0.10;
const BASE_THRESHOLD: f64 = 0.08;
/// Tage nach einem Sprung, an denen der neue Stand bestehen bleiben muss.
const CONFIRM_DAYS: usize = 2;
/// Tageswerte unter diesem Anteil des Gesamtmedians sind abgeschnittene Ladungen und zählen nicht.
const FLOOR_SHARE: f64 = 0.30;
const EFFECT_DAYS: i64 = 7;
const EFFECT_MIN_SESSIONS: usize = 3;
const SKILL_NOW_DAYS: usize = 7;
const BASE_KEYS: [&str; 3] = ["Skill-Liste", "Anweisungen:CLAUDE.md", "Systemwerkzeuge"];
const KIND_AUTO: &str = "auto";
const KIND_HAND: &str = "hand";
const FILTER_ALL: &str = "all";
const FILTER_STATIONS: &str = "stations";
const OPUS_FAMILY: &str = "opus";

/// Wert einer Kennzahl; `None`, wenn sie für diese Session nicht definiert ist.
/// `base_share` ist der Anteil des Themas „Grundlast“ an den Kosten.
pub fn metric_value(row: &SummaryRow, metric: &str) -> Option<f64> {
    match metric {
        "usd" => Some(row.usd),
        "usd_per_call" => (row.calls > 0).then(|| row.usd / f64::from(row.calls)),
        "start" => Some(f64::from(row.start_context)),
        "peak" => Some(f64::from(row.peak_context)),
        "calls" => Some(f64::from(row.calls)),
        "base_share" => (row.usd > 0.0).then(|| {
            row.themes
                .get(THEME_BASE)
                .map_or(0.0, |base: &f64| base / row.usd)
        }),
        _ => None,
    }
}

/// Quantil mit linearer Interpolation; `sorted` ist aufsteigend und nicht leer.
fn quantile(sorted: &[f64], q: f64) -> f64 {
    let position = q * (sorted.len().saturating_sub(1)) as f64;
    let low = position.floor() as usize;
    let high = position.ceil() as usize;
    let at = |index: usize| sorted.get(index).copied().unwrap_or(0.0);
    at(low) + (at(high) - at(low)) * (position - low as f64)
}

fn sorted(values: &[f64]) -> Vec<f64> {
    let mut copy = values.to_vec();
    copy.sort_by(f64::total_cmp);
    copy
}

pub fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    quantile(&sorted(values), 0.5)
}

fn date_of(millis: f64) -> Option<NaiveDate> {
    if millis <= 0.0 {
        return None;
    }
    DateTime::from_timestamp_millis(millis as i64).map(|moment| moment.date_naive())
}

fn millis_of(date: NaiveDate) -> f64 {
    date.and_time(NaiveTime::MIN).and_utc().timestamp_millis() as f64
}

fn monday_of(date: NaiveDate) -> NaiveDate {
    date - Duration::days(i64::from(date.weekday().num_days_from_monday()))
}

/// Die Kennzahlen dieser Session gegen die Vergleichsgruppe; leer bei weniger als 5 Sessions.
pub fn comparison_for(
    rows: &[SummaryRow],
    stage: &str,
    family: &str,
    first_call_at: f64,
    values: &[(&str, f64)],
) -> Vec<ComparisonLine> {
    if first_call_at <= 0.0 {
        return Vec::new();
    }
    let since = first_call_at - GROUP_DAYS * DAY_MS;
    let group: Vec<&SummaryRow> = rows
        .iter()
        .filter(|row: &&SummaryRow| {
            row.calls > 0
                && row.stage == stage
                && row.family() == family
                && row.first_call_at < first_call_at
                && row.first_call_at >= since
        })
        .collect();
    if group.len() < GROUP_MIN_SESSIONS {
        return Vec::new();
    }
    values
        .iter()
        .filter_map(|(metric, value): &(&str, f64)| {
            let own = sorted(
                &group
                    .iter()
                    .filter_map(|row: &&SummaryRow| metric_value(row, metric))
                    .collect::<Vec<f64>>(),
            );
            if own.len() < GROUP_MIN_SESSIONS {
                return None;
            }
            let p75 = quantile(&own, 0.75);
            Some(ComparisonLine {
                metric: (*metric).to_owned(),
                median: quantile(&own, 0.5),
                p75,
                n: u32::try_from(own.len()).unwrap_or(u32::MAX),
                high: *value >= p75,
            })
        })
        .collect()
}

fn stage_matches(row: &SummaryRow, stage: &str) -> bool {
    match stage {
        FILTER_ALL => true,
        FILTER_STATIONS => row.is_station(),
        other => row.stage == other,
    }
}

fn selected(row: &SummaryRow, filter: &CompareFilter) -> bool {
    stage_matches(row, &filter.stage)
        && filter
            .model_family
            .as_deref()
            .is_none_or(|family: &str| row.family() == family)
}

/// Eine automatisch erkannte Änderung.
struct Marker {
    date: NaiveDate,
    label: String,
    /// Tokens vorher und nachher.
    from: u32,
    to: u32,
    skill: Option<String>,
}

/// Tagesmedian je UTC-Datum aus (Zeitpunkt, Zeichen)-Paaren, aufsteigend nach Datum.
fn day_medians(samples: impl Iterator<Item = (f64, f64)>) -> Vec<(NaiveDate, f64)> {
    let mut per_day: BTreeMap<NaiveDate, Vec<f64>> = BTreeMap::new();
    for (at, chars) in samples {
        if let Some(date) = date_of(at) {
            per_day.entry(date).or_default().push(chars);
        }
    }
    per_day
        .into_iter()
        .map(|(date, values): (NaiveDate, Vec<f64>)| (date, median(&values)))
        .collect()
}

/// Sprünge im Tagesverlauf: Der Wert weicht um mindestens `threshold` vom bisherigen Stand ab
/// und hält an den zwei folgenden Tagen mit Daten. Gibt (Datum, vorher, nachher) in Zeichen.
fn jumps(days: &[(NaiveDate, f64)], threshold: f64) -> Vec<(NaiveDate, f64, f64)> {
    let values: Vec<f64> = days
        .iter()
        .map(|(_, value): &(NaiveDate, f64)| *value)
        .collect();
    let floor = median(&values) * FLOOR_SHARE;
    let usable: Vec<(NaiveDate, f64)> = days
        .iter()
        .copied()
        .filter(|(_, value): &(NaiveDate, f64)| *value > 0.0 && *value >= floor)
        .collect();
    let mut found = Vec::new();
    let Some(&(_, mut reference)) = usable.first() else {
        return found;
    };
    for (index, &(date, value)) in usable.iter().enumerate().skip(1) {
        if (value - reference).abs() / reference < threshold {
            continue;
        }
        let following: Vec<f64> = usable
            .iter()
            .skip(index + 1)
            .take(CONFIRM_DAYS)
            .map(|(_, next): &(NaiveDate, f64)| *next)
            .collect();
        let holds = following.len() == CONFIRM_DAYS
            && following
                .iter()
                .all(|next: &f64| (next - value).abs() / value < threshold);
        if holds {
            found.push((date, reference, value));
            reference = value;
        }
    }
    found
}

fn tokens_of(chars: f64) -> u32 {
    (chars / CHARS_PER_TOKEN).round() as u32
}

fn skill_counts(rows: &[SummaryRow]) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for row in rows {
        for (name, loads) in &row.skills {
            *counts.entry(name).or_insert(0) += loads.len();
        }
    }
    let mut ranked: Vec<(String, usize)> = counts
        .into_iter()
        .map(|(name, count): (&str, usize)| (name.to_owned(), count))
        .collect();
    ranked.sort_by(|a: &(String, usize), b: &(String, usize)| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked.truncate(TOP_SKILLS);
    ranked
}

fn skill_days(rows: &[SummaryRow], name: &str) -> Vec<(NaiveDate, f64)> {
    day_medians(rows.iter().flat_map(|row: &SummaryRow| {
        row.skills
            .get(name)
            .into_iter()
            .flatten()
            .map(|(at, chars): &(f64, u32)| (*at, f64::from(*chars)))
    }))
}

/// Automatische Marken: Änderungen der zwölf meistgeladenen Skills und der Grundlast-Teile.
fn auto_markers(rows: &[SummaryRow]) -> Vec<Marker> {
    let mut markers = Vec::new();
    for (name, _) in skill_counts(rows) {
        for (date, before, after) in jumps(&skill_days(rows, &name), SKILL_THRESHOLD) {
            markers.push(Marker {
                date,
                label: format!("Skill {name} geändert"),
                from: tokens_of(before),
                to: tokens_of(after),
                skill: Some(name.clone()),
            });
        }
    }
    for key in BASE_KEYS {
        for (scope, stations) in [("Stationen", true), ("Sessions", false)] {
            let days = day_medians(rows.iter().filter_map(|row: &SummaryRow| {
                (row.is_station() == stations)
                    .then(|| row.base_parts.get(key))
                    .flatten()
                    .map(|chars: &u32| (row.first_call_at, f64::from(*chars)))
            }));
            for (date, before, after) in jumps(&days, BASE_THRESHOLD) {
                markers.push(Marker {
                    date,
                    label: format!("Grundlast {key} ({scope})"),
                    from: tokens_of(before),
                    to: tokens_of(after),
                    skill: None,
                });
            }
        }
    }
    markers
}

/// Median je Kennzahl in den 7 Tagen vor und ab dem Tag der Marke.
fn effects_of(rows: &[&SummaryRow], date: NaiveDate) -> Vec<Effect> {
    let from = millis_of(date - Duration::days(EFFECT_DAYS));
    let middle = millis_of(date);
    let to = millis_of(date + Duration::days(EFFECT_DAYS));
    METRICS
        .iter()
        .map(|metric: &&str| {
            let side = |low: f64, high: f64| -> Vec<f64> {
                rows.iter()
                    .filter(|row: &&&SummaryRow| {
                        row.first_call_at >= low && row.first_call_at < high
                    })
                    .filter_map(|row: &&SummaryRow| metric_value(row, metric))
                    .collect()
            };
            let before = side(from, middle);
            let after = side(middle, to);
            let before_median = median(&before);
            let after_median = median(&after);
            let delta = (before.len() >= EFFECT_MIN_SESSIONS
                && after.len() >= EFFECT_MIN_SESSIONS
                && before_median > 0.0)
                .then(|| after_median / before_median - 1.0);
            Effect {
                metric: (*metric).to_owned(),
                before_n: u32::try_from(before.len()).unwrap_or(u32::MAX),
                before_median,
                after_n: u32::try_from(after.len()).unwrap_or(u32::MAX),
                after_median,
                delta,
            }
        })
        .collect()
}

fn series_of(rows: &[&SummaryRow], metric: &str) -> MetricSeries {
    let mut weeks: BTreeMap<NaiveDate, Vec<f64>> = BTreeMap::new();
    for row in rows {
        if let (Some(date), Some(value)) = (date_of(row.first_call_at), metric_value(row, metric)) {
            weeks.entry(monday_of(date)).or_default().push(value);
        }
    }
    MetricSeries {
        metric: metric.to_owned(),
        points: weeks
            .into_iter()
            .map(|(monday, values): (NaiveDate, Vec<f64>)| {
                let ordered = sorted(&values);
                WeekPoint {
                    week_start: monday.format("%Y-%m-%d").to_string(),
                    n: u32::try_from(ordered.len()).unwrap_or(u32::MAX),
                    median: quantile(&ordered, 0.5),
                    p25: quantile(&ordered, 0.25),
                    p75: quantile(&ordered, 0.75),
                }
            })
            .collect(),
    }
}

fn kpis_of(rows: &[&SummaryRow]) -> CompareKpis {
    let values = |metric: &str| -> Vec<f64> {
        rows.iter()
            .filter_map(|row: &&SummaryRow| metric_value(row, metric))
            .collect()
    };
    let usd_sum: f64 = rows.iter().map(|row: &&SummaryRow| row.usd).sum();
    let opus: f64 = rows
        .iter()
        .filter(|row: &&&SummaryRow| row.family() == OPUS_FAMILY)
        .map(|row: &&SummaryRow| row.usd)
        .sum();
    CompareKpis {
        usd_sum,
        median_usd: median(&values("usd")),
        median_usd_per_call: median(&values("usd_per_call")),
        median_start: median(&values("start")),
        opus_share: if usd_sum > 0.0 { opus / usd_sum } else { 0.0 },
    }
}

fn skill_sizes(rows: &[SummaryRow], markers: &[Marker], now: f64) -> Vec<SkillSize> {
    let since = date_of(now)
        .and_then(|today: NaiveDate| today.with_day(1))
        .and_then(|first: NaiveDate| first.checked_sub_months(Months::new(1)))
        .map_or(0.0, millis_of);
    skill_counts(rows)
        .into_iter()
        .map(|(name, _): (String, usize)| {
            let loads_since = rows
                .iter()
                .filter_map(|row: &SummaryRow| row.skills.get(&name))
                .flatten()
                .filter(|(at, _): &&(f64, u32)| *at >= since)
                .count();
            let days = skill_days(rows, &name);
            let recent: Vec<f64> = days
                .iter()
                .rev()
                .take(SKILL_NOW_DAYS)
                .map(|(_, value): &(NaiveDate, f64)| *value)
                .collect();
            let last = markers
                .iter()
                .filter(|marker: &&Marker| marker.skill.as_deref() == Some(name.as_str()))
                .max_by_key(|marker: &&Marker| marker.date);
            SkillSize {
                loads_since: u32::try_from(loads_since).unwrap_or(u32::MAX),
                now_tokens: (!recent.is_empty()).then(|| tokens_of(median(&recent))),
                before_tokens: last.map(|marker: &Marker| marker.from),
                changed: last.map(|marker: &Marker| marker.date.format("%Y-%m-%d").to_string()),
                name,
            }
        })
        .collect()
}

/// Die Vergleichsansicht. Marken werden aus allen Zeilen erkannt; ihre Wirkung gilt für Stufe und
/// Modell des Filters, aber unabhängig vom Zeitraum. `backfill` füllt der Aufrufer.
pub fn compare(
    rows: &[SummaryRow],
    marks: &[MarkRow],
    filter: &CompareFilter,
    now: f64,
) -> CompareView {
    let by_kind: Vec<&SummaryRow> = rows
        .iter()
        .filter(|row: &&SummaryRow| row.calls > 0 && selected(row, filter))
        .collect();
    let range_start = filter
        .range_days
        .map(|days: u32| now - f64::from(days) * DAY_MS);
    let in_range: Vec<&SummaryRow> = by_kind
        .iter()
        .copied()
        .filter(|row: &&SummaryRow| range_start.is_none_or(|start: f64| row.first_call_at >= start))
        .collect();

    let markers = auto_markers(rows);
    let mut effects: Vec<MarkEffect> = markers
        .iter()
        .map(|marker: &Marker| MarkEffect {
            id: None,
            date: marker.date.format("%Y-%m-%d").to_string(),
            label: marker.label.clone(),
            kind: KIND_AUTO.to_owned(),
            from_tokens: Some(marker.from),
            to_tokens: Some(marker.to),
            effects: effects_of(&by_kind, marker.date),
        })
        .collect();
    for mark in marks {
        let Ok(date) = NaiveDate::parse_from_str(&mark.date, "%Y-%m-%d") else {
            continue;
        };
        effects.push(MarkEffect {
            id: Some(mark.id),
            date: mark.date.clone(),
            label: mark.label.clone(),
            kind: KIND_HAND.to_owned(),
            from_tokens: None,
            to_tokens: None,
            effects: effects_of(&by_kind, date),
        });
    }
    if let Some(start) = range_start {
        let start_date = date_of(start);
        effects.retain(|mark: &MarkEffect| {
            NaiveDate::parse_from_str(&mark.date, "%Y-%m-%d")
                .is_ok_and(|date: NaiveDate| start_date.is_none_or(|from: NaiveDate| date >= from))
        });
    }
    effects.sort_by(|a: &MarkEffect, b: &MarkEffect| {
        (&a.date, &a.label, a.from_tokens, a.to_tokens).cmp(&(
            &b.date,
            &b.label,
            b.from_tokens,
            b.to_tokens,
        ))
    });

    CompareView {
        total_sessions: u32::try_from(rows.len()).unwrap_or(u32::MAX),
        sessions: u32::try_from(in_range.len()).unwrap_or(u32::MAX),
        kpis: kpis_of(&in_range),
        series: METRICS
            .iter()
            .map(|metric: &&str| series_of(&in_range, metric))
            .collect(),
        marks: effects,
        skills: skill_sizes(rows, &markers, now),
        backfill: BackfillState::default(),
    }
}
