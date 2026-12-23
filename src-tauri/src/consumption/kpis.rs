//! Kennzahlen über alle Umsetzungen als Text (`consumption_kpis`): sechs Blöcke, höchstens
//! `MAX_LINES` Zeilen. Kosten, Stations-Schritte, Fertigmeldungen und Planänderungen zählen im
//! gewählten Zeitraum; die Wochenreihen zeigen immer die letzten `WEEKS` Kalenderwochen (UTC).
use std::collections::{BTreeMap, HashSet};

use super::STAGE_SESSION;
use super::model::{QuotaSample, QuotaWindow};
use super::quota::{median, quota_windows};
use super::render::{format_percent, format_tokens, format_usd, share_of};
use super::summary::{SummaryRow, model_family};
use crate::db::consumption_kpis::{
    CompletionCount, PhaseStationRow, PlanChangeRow, completion_counts, has_completion_calls,
    phase_stations, plan_changes,
};
use crate::db::station_completions::{CallOutcome, CallReason};
use crate::db::station_hook_runs::StepStats;
use crate::db::{Database, consumption as rows, enum_to_text, quota, station_hook_runs};
use crate::implementation::FIX_STAGE;
use crate::implementation::model::ChangeSummary;

const DEFAULT_RANGE_DAYS: u32 = 30;
const MAX_RANGE_DAYS: u32 = 90;
const MAX_LINES: usize = 80;
const MAX_COST_ROWS: usize = 12;
const MAX_REASON_CHARS: usize = 60;
const WEEKS: u32 = 6;
const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;
const REVIEW_STAGE: &str = "Review";
const MERGE_REVIEW_STAGE: &str = "Merge-Review";
/// Ab diesem Anteil gilt ein Fenster als gesperrt; das Kennzeichen `limited` eines Messpunkts
/// steht schon bei den Vorwarnungen.
const LOCKED_SHARE: f64 = 1.0;

/// Prüft `range_days`; ohne Angabe die Vorgabe.
pub fn range_days(requested: Option<i64>) -> Result<u32, String> {
    let Some(requested) = requested else {
        return Ok(DEFAULT_RANGE_DAYS);
    };
    u32::try_from(requested)
        .ok()
        .filter(|days: &u32| (1..=MAX_RANGE_DAYS).contains(days))
        .ok_or_else(|| {
            format!("range_days muss zwischen 1 und {MAX_RANGE_DAYS} liegen, nicht {requested}")
        })
}

struct Sources {
    summaries: Vec<SummaryRow>,
    stations: Vec<PhaseStationRow>,
    steps: Vec<StepStats>,
    has_calls: bool,
    calls: Vec<CompletionCount>,
    samples: Vec<QuotaSample>,
    changes: Vec<PlanChangeRow>,
}

pub fn consumption_kpis(database: &Database, days: u32, now_ms: f64) -> Result<String, String> {
    let since = now_ms - f64::from(days) * DAY_MS;
    // Eine Woche Zugabe: die älteste Kalenderwoche beginnt vor `WEEKS * 7` Tagen.
    let samples_since = now_ms - f64::from((WEEKS + 1) * 7) * DAY_MS;
    let sources = database
        .with(|connection| {
            Ok(Sources {
                summaries: rows::load_summaries_light(connection)?,
                stations: phase_stations(connection)?,
                steps: station_hook_runs::stats(connection, since)?,
                has_calls: has_completion_calls(connection)?,
                calls: completion_counts(connection, since)?,
                samples: quota::samples_since(connection, samples_since)?,
                changes: plan_changes(connection, since)?,
            })
        })
        .map_err(|error| error.to_string())?;

    let before = [
        vec![format!("# Kennzahlen der letzten {days} Tage")],
        costs(&sources.summaries, since),
        loops(&sources.stations, since, now_ms),
    ];
    let after = [
        completions(sources.has_calls, &sources.calls),
        quota_block(&sources.samples, now_ms),
        changes_block(&sources.changes)?,
    ];
    // Die Stations-Schritte bekommen die Zeilen, die die übrigen Blöcke samt Leerzeilen lassen.
    let used: usize = before
        .iter()
        .chain(after.iter())
        .map(|block: &Vec<String>| block.len() + 1)
        .sum();
    let steps = hook_steps(&sources.steps, MAX_LINES.saturating_sub(used));
    let blocks: Vec<String> = before
        .into_iter()
        .chain([steps])
        .chain(after)
        .map(|block: Vec<String>| block.join("\n"))
        .collect();
    Ok(blocks.join("\n\n"))
}

struct Cost {
    label: String,
    sessions: usize,
    usd: f64,
    peaks: Vec<f64>,
}

impl Cost {
    fn new(label: String) -> Cost {
        Cost {
            label,
            sessions: 0,
            usd: 0.0,
            peaks: Vec::new(),
        }
    }

    fn add(&mut self, row: &SummaryRow) {
        self.sessions += 1;
        self.usd += row.usd;
        self.peaks.push(f64::from(row.peak_context));
    }

    fn line(&self, total: f64) -> String {
        let peak = median(self.peaks.clone()).unwrap_or(0.0);
        format!(
            "- {}: {} Sitzungen, {}, {}, Kontext-Spitze {}",
            self.label,
            self.sessions,
            format_usd(self.usd),
            format_percent(share_of(self.usd, total)),
            format_tokens(peak.round() as u32)
        )
    }
}

fn costs(summaries: &[SummaryRow], since: f64) -> Vec<String> {
    let mut stations: BTreeMap<(&str, &str), Cost> = BTreeMap::new();
    let mut free = Cost::new("freie Sitzungen".to_owned());
    let mut total = 0.0;
    for row in summaries.iter().filter(|row| row.first_call_at >= since) {
        total += row.usd;
        if row.stage == STAGE_SESSION {
            free.add(row);
            continue;
        }
        let family = model_family(&row.model);
        stations
            .entry((row.stage.as_str(), family))
            .or_insert_with(|| Cost::new(format!("{} · {family}", row.stage)))
            .add(row);
    }
    let mut lines = vec!["## Kosten je Stufe und Modell (Kontext-Spitze: Median)".to_owned()];
    let mut ordered: Vec<Cost> = stations.into_values().collect();
    ordered.sort_by(|left: &Cost, right: &Cost| right.usd.total_cmp(&left.usd));
    for cost in ordered.iter().take(MAX_COST_ROWS) {
        lines.push(cost.line(total));
    }
    if ordered.len() > MAX_COST_ROWS {
        let rest = &ordered[MAX_COST_ROWS..];
        let usd: f64 = rest.iter().map(|cost: &Cost| cost.usd).sum();
        let sessions: usize = rest.iter().map(|cost: &Cost| cost.sessions).sum();
        lines.push(format!(
            "- übrige {} Zeilen: {sessions} Sitzungen, {}, {}",
            rest.len(),
            format_usd(usd),
            format_percent(share_of(usd, total))
        ));
    }
    if free.sessions > 0 {
        lines.push(free.line(total));
    }
    if total <= 0.0 {
        lines.push("- keine Daten im Zeitraum".to_owned());
    }
    lines
}

/// Schleifen einer Phase; die Stationen stehen in ihrer Reihenfolge.
struct PhaseLoop {
    kind: PhaseKind,
    started_at: f64,
    reviews: u32,
    fix_rounds: u32,
    /// `None`, solange kein Review fertig ist.
    first_review_fixed: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PhaseKind {
    Review,
    WithoutReview,
    MergeReview,
}

impl PhaseKind {
    const ALL: [PhaseKind; 3] = [
        PhaseKind::Review,
        PhaseKind::WithoutReview,
        PhaseKind::MergeReview,
    ];

    fn label(self) -> &'static str {
        match self {
            PhaseKind::Review => "mit Review",
            PhaseKind::WithoutReview => "ohne Review",
            PhaseKind::MergeReview => "Merge-Review",
        }
    }
}

/// `None`, solange keine Station der Phase begonnen hat.
fn phase_loop(stations: &[PhaseStationRow]) -> Option<PhaseLoop> {
    let started_at = stations
        .iter()
        .filter_map(|station: &PhaseStationRow| station.started_at.or(station.completed_at))
        .min_by(f64::total_cmp)?;
    let has_stage = |stage: &str| {
        stations
            .iter()
            .any(|station: &PhaseStationRow| station.stage == stage)
    };
    let kind = if has_stage(MERGE_REVIEW_STAGE) {
        PhaseKind::MergeReview
    } else if has_stage(REVIEW_STAGE) {
        PhaseKind::Review
    } else {
        PhaseKind::WithoutReview
    };
    let is_done_review = |station: &PhaseStationRow| {
        station.completed_at.is_some()
            && (station.stage == REVIEW_STAGE || station.stage == MERGE_REVIEW_STAGE)
    };
    let reviews = stations
        .iter()
        .filter(|station| is_done_review(station))
        .count();
    let fix_rounds = stations
        .iter()
        .filter(|station: &&PhaseStationRow| station.stage == FIX_STAGE)
        .count();
    let first_review_fixed = stations
        .iter()
        .position(is_done_review)
        .map(|index: usize| {
            stations
                .get(index + 1)
                .is_some_and(|next: &PhaseStationRow| next.stage == FIX_STAGE)
        });
    Some(PhaseLoop {
        kind,
        started_at,
        reviews: u32::try_from(reviews).unwrap_or(u32::MAX),
        fix_rounds: u32::try_from(fix_rounds).unwrap_or(u32::MAX),
        first_review_fixed,
    })
}

fn loops(stations: &[PhaseStationRow], since: f64, now_ms: f64) -> Vec<String> {
    let phases: Vec<PhaseLoop> = stations
        .chunk_by(|left: &PhaseStationRow, right: &PhaseStationRow| left.phase_id == right.phase_id)
        .filter_map(phase_loop)
        .collect();
    let mut lines = vec!["## Schleifen je Phasenart".to_owned()];
    for kind in PhaseKind::ALL {
        let selected: Vec<&PhaseLoop> = phases
            .iter()
            .filter(|phase: &&PhaseLoop| phase.kind == kind && phase.started_at >= since)
            .collect();
        if selected.is_empty() {
            lines.push(format!("- {}: keine Phasen", kind.label()));
            continue;
        }
        let count = selected.len() as f64;
        let reviews: u32 = selected.iter().map(|phase| phase.reviews).sum();
        let fix_rounds: u32 = selected.iter().map(|phase| phase.fix_rounds).sum();
        let first_reviews: Vec<bool> = selected
            .iter()
            .filter_map(|phase| phase.first_review_fixed)
            .collect();
        let fixed = first_reviews.iter().filter(|fixed: &&bool| **fixed).count();
        let fixed_share = if first_reviews.is_empty() {
            "–".to_owned()
        } else {
            format_percent(share_of(fixed as f64, first_reviews.len() as f64))
        };
        lines.push(format!(
            "- {}: {} Phasen, {} Reviews je Phase, {} Fix-Runden je Phase, erstes Review mit Fix-Runde {fixed_share}",
            kind.label(),
            selected.len(),
            decimal(f64::from(reviews) / count),
            decimal(f64::from(fix_rounds) / count),
        ));
    }
    lines.push("Fix-Runden je Phase nach Kalenderwoche des Phasenbeginns:".to_owned());
    for week in last_weeks(now_ms) {
        let selected: Vec<&PhaseLoop> = phases
            .iter()
            .filter(|phase: &&PhaseLoop| week_of(phase.started_at) == week)
            .collect();
        if selected.is_empty() {
            lines.push(format!("- {week}: keine Phasen"));
            continue;
        }
        let fix_rounds: u32 = selected.iter().map(|phase| phase.fix_rounds).sum();
        lines.push(format!(
            "- {week}: {} ({fix_rounds} in {} Phasen)",
            decimal(f64::from(fix_rounds) / selected.len() as f64),
            selected.len()
        ));
    }
    lines
}

/// Höchstens `max_lines` Zeilen samt Überschrift. Reicht das nicht, bleiben die Schritte mit den
/// meisten gescheiterten und übersprungenen Läufen.
fn hook_steps(steps: &[StepStats], max_lines: usize) -> Vec<String> {
    let mut lines = vec!["## Stations-Schritte (Gruppe · Zeitpunkt · Schritt)".to_owned()];
    if steps.is_empty() {
        lines.push("- keine Läufe im Zeitraum".to_owned());
        return lines;
    }
    let room = max_lines.saturating_sub(1).max(2);
    let mut shown: Vec<usize> = (0..steps.len()).collect();
    if steps.len() > room {
        shown.sort_by_key(|&index: &usize| {
            let step = &steps[index];
            std::cmp::Reverse((step.failed + step.skipped, step.runs))
        });
        shown.truncate(room - 1);
        shown.sort_unstable();
    }
    for &index in &shown {
        lines.push(step_line(&steps[index]));
    }
    if shown.len() < steps.len() {
        let runs: u32 = steps.iter().map(|step: &StepStats| step.runs).sum();
        let shown_runs: u32 = shown.iter().map(|&index: &usize| steps[index].runs).sum();
        lines.push(format!(
            "- … {} weitere Schritte mit zusammen {} Läufen",
            steps.len() - shown.len(),
            runs - shown_runs
        ));
    }
    lines
}

fn step_line(step: &StepStats) -> String {
    let mut line = format!(
        "- {} · {} · {}: {} Läufe, {} ok, {} gescheitert, {} übersprungen, Median {} ms",
        step.repo,
        step.hook,
        step.step,
        step.runs,
        step.runs.saturating_sub(step.failed + step.skipped),
        step.failed,
        step.skipped,
        step.median_ms
    );
    if let Some(reason) = &step.top_skip_reason {
        let first_line = reason.lines().next().unwrap_or_default();
        let short: String = first_line.chars().take(MAX_REASON_CHARS).collect();
        line.push_str(&format!(", meist: {short}"));
    }
    line
}

/// `queued_ok` und `queued_failed` sind Enden von Vormerkungen, keine Aufrufe.
fn is_call(outcome: CallOutcome) -> bool {
    matches!(
        outcome,
        CallOutcome::Ok | CallOutcome::Rejected | CallOutcome::Queued
    )
}

fn completions(has_calls: bool, counts: &[CompletionCount]) -> Vec<String> {
    let mut lines = vec!["## Fertigmeldungen".to_owned()];
    if !has_calls {
        lines.push("- noch keine Daten (ab Version mit Phase 3)".to_owned());
        return lines;
    }
    let sum = |wanted: &dyn Fn(CallOutcome) -> bool| -> u32 {
        counts
            .iter()
            .filter(|entry: &&CompletionCount| wanted(entry.outcome))
            .map(|entry: &CompletionCount| entry.count)
            .sum()
    };
    lines.push(format!(
        "- Aufrufe {}, abgewiesen {}, vorgemerkt {}",
        sum(&is_call),
        sum(&|outcome| outcome == CallOutcome::Rejected),
        sum(&|outcome| outcome == CallOutcome::Queued)
    ));
    lines.push(format!(
        "- Vormerkungen später wirksam {}, gescheitert {}",
        sum(&|outcome| outcome == CallOutcome::QueuedOk),
        sum(&|outcome| outcome == CallOutcome::QueuedFailed)
    ));
    let mut reasons: BTreeMap<String, u32> = BTreeMap::new();
    for entry in counts.iter().filter(|entry| is_call(entry.outcome)) {
        if let Some(reason) = entry.reason {
            *reasons.entry(reason_text(reason)).or_default() += entry.count;
        }
    }
    let parts: Vec<String> = reasons
        .iter()
        .map(|(reason, count): (&String, &u32)| format!("{reason} {count}"))
        .collect();
    let joined = if parts.is_empty() {
        "keine".to_owned()
    } else {
        parts.join(", ")
    };
    lines.push(format!("- Gründe der Aufrufe: {joined}"));
    lines
}

fn reason_text(reason: CallReason) -> String {
    enum_to_text(&reason).unwrap_or_else(|_| format!("{reason:?}"))
}

fn quota_block(samples: &[QuotaSample], now_ms: f64) -> Vec<String> {
    let windows = quota_windows(samples, &[]);
    let reset_ms = |window: &QuotaWindow| window.resets_at as f64 * 1000.0;
    let mut lines = vec!["## Kontingent (5-Stunden-Fenster, gesperrt = 100 %)".to_owned()];
    for week in last_weeks(now_ms) {
        let of_week: Vec<&QuotaWindow> = windows
            .iter()
            .filter(|window: &&QuotaWindow| week_of(reset_ms(window)) == week)
            .collect();
        if of_week.is_empty() {
            lines.push(format!("- {week}: keine Messpunkte"));
            continue;
        }
        let locked = of_week
            .iter()
            .filter(|window: &&&QuotaWindow| window.peak_share >= LOCKED_SHARE)
            .count();
        lines.push(format!(
            "- {week}: {locked} gesperrt, {} Fenster mit Messpunkten",
            of_week.len()
        ));
    }
    let mut peaks: Vec<f64> = windows
        .iter()
        .filter(|window: &&QuotaWindow| reset_ms(window) >= now_ms - 7.0 * DAY_MS)
        .map(|window: &QuotaWindow| window.peak_share)
        .collect();
    peaks.sort_by(f64::total_cmp);
    let rank = (peaks.len() * 9).div_ceil(10);
    let p90 = rank
        .checked_sub(1)
        .and_then(|index: usize| peaks.get(index))
        .map_or_else(|| "–".to_owned(), |share: &f64| format_percent(*share));
    lines.push(format!(
        "- 90-Prozent-Wert der Fenster-Spitzen, letzte 7 Tage: {p90}"
    ));
    lines
}

fn changes_block(changes: &[PlanChangeRow]) -> Result<Vec<String>, String> {
    let mut implementations: HashSet<&str> = HashSet::new();
    let mut added = 0;
    for change in changes {
        implementations.insert(&change.implementation_id);
        let summary: ChangeSummary = serde_json::from_str(&change.summary)
            .map_err(|error| format!("Planänderung nicht lesbar: {error}"))?;
        added += summary.added.len();
    }
    Ok(vec![
        "## Planänderungen".to_owned(),
        format!(
            "- {} Änderungen in {} Umsetzungen, {added} Phasen hinzugefügt",
            changes.len(),
            implementations.len()
        ),
    ])
}

/// Die letzten `WEEKS` Kalenderwochen, älteste zuerst.
fn last_weeks(now_ms: f64) -> Vec<String> {
    (0..WEEKS)
        .rev()
        .map(|back: u32| week_of(now_ms - f64::from(back * 7) * DAY_MS))
        .collect()
}

fn week_of(at_ms: f64) -> String {
    chrono::DateTime::from_timestamp_millis(at_ms as i64)
        .map(|date| date.format("%G-W%V").to_string())
        .unwrap_or_default()
}

fn decimal(value: f64) -> String {
    format!("{value:.2}").replace('.', ",")
}
