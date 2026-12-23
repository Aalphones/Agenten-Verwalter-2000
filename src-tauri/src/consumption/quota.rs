//! Fünfstündige Kontingentfenster und ihr Verbrauchsbezug.
use std::collections::BTreeMap;

use super::model::{QuotaSample, QuotaWindow};
use super::summary::SummaryRow;

const FIVE_HOURS_MS: f64 = 5.0 * 60.0 * 60.0 * 1000.0;
const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

/// Fenster-Ende auf die Minute: die Quellen melden dasselbe Ende auf die Sekunde verschieden.
pub fn window_key(resets_at: i64) -> i64 {
    (resets_at + 30).div_euclid(60) * 60
}

pub fn quota_windows(samples: &[QuotaSample], rows: &[SummaryRow]) -> Vec<QuotaWindow> {
    let mut grouped: BTreeMap<i64, Vec<&QuotaSample>> = BTreeMap::new();
    for sample in samples {
        if let Some(reset) = sample.resets_at {
            grouped.entry(window_key(reset)).or_default().push(sample);
        }
    }
    let mut windows = Vec::new();
    for (resets_at, values) in grouped {
        let reset_ms = resets_at as f64 * 1000.0;
        let Some(last) = values.iter().max_by(|a, b| a.at.total_cmp(&b.at)) else {
            continue;
        };
        let peak_share = values
            .iter()
            .filter_map(|s| s.five_hour)
            .fold(0.0_f64, f64::max);
        let limited = values.iter().any(|s| s.limited);
        let start = reset_ms - FIVE_HOURS_MS;
        let end = last.at.min(reset_ms);
        let mut usd = 0.0;
        let mut sessions = 0_u32;
        for row in rows {
            let Ok(buckets) = serde_json::from_str::<BTreeMap<String, f64>>(&row.usd_buckets)
            else {
                continue;
            };
            let row_usd: f64 = buckets
                .iter()
                .filter_map(|(at, amount)| {
                    at.parse::<f64>()
                        .ok()
                        .filter(|at| *at >= start && *at <= end)
                        .map(|_| *amount)
                })
                .sum();
            if row_usd > 0.0 {
                usd += row_usd;
                sessions = sessions.saturating_add(1);
            }
        }
        let usd_per_percent = (peak_share >= 0.2).then_some(usd / (peak_share * 100.0));
        windows.push(QuotaWindow {
            resets_at,
            peak_share,
            limited,
            usd,
            usd_per_percent,
            sessions,
            foreign_suspect: false,
        });
    }
    for index in 0..windows.len() {
        let at = windows[index].resets_at as f64 * 1000.0;
        let earlier: Vec<f64> = windows[..index]
            .iter()
            .filter(|w| (w.resets_at as f64 * 1000.0) >= at - 30.0 * DAY_MS)
            .filter_map(|w| w.usd_per_percent)
            .collect();
        if let (Some(value), Some(median)) = (windows[index].usd_per_percent, median(earlier)) {
            windows[index].foreign_suspect = value < median / 2.0;
        }
    }
    windows
}

pub fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    Some(if values.len().is_multiple_of(2) {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    })
}

pub fn render_quota(windows: &[QuotaWindow], days: u32, max_chars: usize) -> String {
    let mut out = format!(
        "## Kontingent der letzten {days} Tage\n\n| Reset | Spitze | Limit | Betrag | je Prozent | Fremdverbrauch? |\n|---|---:|---|---:|---:|---|\n"
    );
    for window in windows {
        let reset = chrono::DateTime::from_timestamp(window.resets_at, 0)
            .map(|d| d.format("%Y-%m-%d %H:%M UTC").to_string())
            .unwrap_or_else(|| window.resets_at.to_string());
        out.push_str(&format!(
            "| {reset} | {:.0}% | {} | {:.2} $ | {} | {} |\n",
            window.peak_share * 100.0,
            if window.limited { "ja" } else { "nein" },
            window.usd,
            window
                .usd_per_percent
                .map_or("—".to_owned(), |v| format!("{v:.2} $")),
            if window.foreign_suspect {
                "möglich"
            } else {
                "nein"
            }
        ));
        if out.chars().count() > max_chars {
            break;
        }
    }
    let mut weeks: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for window in windows {
        if let Some(value) = window.usd_per_percent
            && let Some(date) = chrono::DateTime::from_timestamp(window.resets_at, 0)
        {
            weeks
                .entry(date.format("%G-W%V").to_string())
                .or_default()
                .push(value);
        }
    }
    let weekly: Vec<(String, f64)> = weeks
        .into_iter()
        .filter_map(|(week, values)| median(values).map(|value| (week, value)))
        .collect();
    out.push_str("\n## Wochenmedian je Prozent Kontingent\n\n");
    for (index, (week, value)) in weekly.iter().enumerate() {
        let trend = index
            .checked_sub(1)
            .map(|previous| format!(" ({:+.2} $ zur Vorwoche)", value - weekly[previous].1))
            .unwrap_or_default();
        out.push_str(&format!("- {week}: {value:.2} ${trend}\n"));
    }
    out.push_str("\nVerbrauch anderer Geräte und von claude.ai fehlt in dieser Rechnung.\n");
    truncate(&out, max_chars)
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}
