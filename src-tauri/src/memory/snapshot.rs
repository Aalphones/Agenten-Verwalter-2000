//! Messwert der Speicheranzeige aus den Rohwerten des Betriebssystems.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::model::{MemoryLevel, MemorySnapshot};
use super::{CAUTION_PERCENT, CRITICAL_PERCENT};

const SECONDS_PER_MINUTE: u64 = 60;
const DEFAULT_IDLE_SECONDS: u64 = 1800;

/// Rohwerte einer Messung; Prozent, Stufe und Ruhefrist leitet [`build`] daraus ab.
pub struct Reading {
    pub commit_bytes: u64,
    pub limit_bytes: u64,
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_measured: bool,
    pub counts_reserved: bool,
}

/// `None` ohne Grenze: ein Anteil daran ist dann nicht bestimmbar.
pub fn build(reading: Reading) -> Option<MemorySnapshot> {
    let Reading {
        commit_bytes,
        limit_bytes,
        ram_used_bytes,
        ram_total_bytes,
        swap_used_bytes,
        swap_measured,
        counts_reserved,
    } = reading;
    if limit_bytes == 0 {
        return None;
    }
    let percent =
        ((commit_bytes.saturating_mul(100) + limit_bytes / 2) / limit_bytes).min(100) as u8;
    let level = if percent >= CRITICAL_PERCENT {
        MemoryLevel::Critical
    } else if percent >= CAUTION_PERCENT {
        MemoryLevel::Caution
    } else {
        MemoryLevel::Ok
    };
    let idle_seconds = std::env::var("VERWALTER_IDLE_SECONDS")
        .ok()
        .and_then(|value: String| value.parse::<u64>().ok())
        .filter(|value: &u64| *value > 0)
        .unwrap_or(DEFAULT_IDLE_SECONDS);
    let idle_minutes = if level == MemoryLevel::Caution || level == MemoryLevel::Critical {
        (idle_seconds / 2 / SECONDS_PER_MINUTE).max(1)
    } else {
        (idle_seconds / SECONDS_PER_MINUTE).max(1)
    };

    Some(MemorySnapshot {
        commit_bytes,
        limit_bytes,
        ram_used_bytes,
        ram_total_bytes,
        swap_used_bytes,
        swap_measured,
        counts_reserved,
        percent,
        level,
        idle_minutes: u32::try_from(idle_minutes).unwrap_or(u32::MAX),
        measured_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |elapsed: Duration| elapsed.as_secs_f64() * 1000.0),
    })
}
