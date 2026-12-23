//! Das Kontingent des Google-Kontos aus `agy usage --json` (ohne Modellaufruf).
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::cli;
use crate::agents::claude::stats::clamped_percent;
use crate::cli_update::tail;
use crate::usage::model::{UsageLimit, UsageSnapshot};

const QUERY_TIMEOUT: Duration = Duration::from_secs(15);
const PERCENT_PER_SHARE: f64 = 100.0;
const SEVERITY_NORMAL: &str = "normal";
const WEEK_MINUTES: u32 = 7 * 24 * 60;
const FIVE_HOUR_MINUTES: u32 = 5 * 60;
const UNREADABLE: &str = "Antwort von `agy usage` unlesbar";

/// Ein Fenster eines Kontingents, wie `agy` es nennt.
pub struct Bucket<'a> {
    pub group: &'a str,
    pub id: &'a str,
    window: &'a str,
    /// Anteil, der noch frei ist (0–1).
    pub remaining: f64,
    /// ISO-8601.
    pub resets_at: Option<&'a str>,
}

/// Die Antwort von `agy usage --json`.
pub fn query(exe: &Path) -> Result<Value, String> {
    let finished = cli::run(exe, &["usage", "--json"], QUERY_TIMEOUT)?;
    if !finished.succeeded {
        return Err(tail(&finished.output));
    }
    serde_json::from_str(finished.stdout.trim()).map_err(|_| UNREADABLE.to_owned())
}

/// `fetched_at` setzt der Aufrufer.
pub fn fetch() -> Result<UsageSnapshot, String> {
    parse(&query(&cli::require_exe()?)?)
}

/// Alle Fenster aller Gruppen; ein Eintrag ohne Kennung oder freien Anteil fällt weg.
pub fn buckets(answer: &Value) -> Vec<Bucket<'_>> {
    groups(answer)
        .iter()
        .flat_map(|group: &Value| {
            let name = group["name"].as_str().unwrap_or_default();
            group["buckets"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default()
                .iter()
                .filter_map(move |entry: &Value| {
                    Some(Bucket {
                        group: name,
                        id: entry["id"].as_str()?,
                        window: entry["window"].as_str().unwrap_or_default(),
                        remaining: entry["remaining_fraction"].as_f64()?,
                        resets_at: entry["reset_time"].as_str(),
                    })
                })
        })
        .collect()
}

fn groups(answer: &Value) -> &[Value] {
    answer
        .pointer("/command/data/groups")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

/// Bei mehreren Gruppen steht der Gruppenname vor `kind`, sonst wäre es nicht eindeutig.
pub fn parse(answer: &Value) -> Result<UsageSnapshot, String> {
    let buckets = buckets(answer);
    if buckets.is_empty() {
        return Err(UNREADABLE.to_owned());
    }
    let has_several_groups = groups(answer).len() > 1;
    let limits: Vec<UsageLimit> = buckets
        .iter()
        .map(|bucket: &Bucket<'_>| UsageLimit {
            kind: if has_several_groups {
                format!("{}: {}", bucket.group, bucket.id)
            } else {
                bucket.id.to_owned()
            },
            percent: clamped_percent(PERCENT_PER_SHARE - bucket.remaining * PERCENT_PER_SHARE),
            severity: SEVERITY_NORMAL.to_owned(),
            resets_at: bucket.resets_at.map(str::to_owned),
            window_minutes: window_minutes(bucket.window),
        })
        .collect();
    Ok(UsageSnapshot {
        plan: None,
        limits,
        day: None,
        week: None,
        fetched_at: 0.0,
    })
}

fn window_minutes(window: &str) -> Option<u32> {
    match window {
        "weekly" => Some(WEEK_MINUTES),
        "5h" | "five_hour" | "5-hour" => Some(FIVE_HOUR_MINUTES),
        _ => None,
    }
}
