//! Speicherbremse (ADR 100): ob automatische Starts wegen knapper Speicherzusage warten.
use tauri::{AppHandle, Manager};

use super::model::MemorySnapshot;
use super::{CAUTION_PERCENT, CRITICAL_PERCENT, MemoryService};
use crate::sessions::registry::SessionRegistry;
use crate::settings::model::AutoStartBrake;

/// Ein gehaltener Start läuft erst so viele Punkte unter der Schwelle an; sonst pendelt er an der
/// Grenze.
pub const RELEASE_MARGIN: u8 = 2;

/// `Some(Prozent)`, solange die Bremse automatische Starts hält. `already_held`: der Aufrufer
/// wartet schon; dann gilt die um `RELEASE_MARGIN` tiefere Schwelle. Ohne Messwert hält sie nicht.
pub fn holds(app: &AppHandle, already_held: bool) -> Option<u8> {
    let threshold: u8 = match app.state::<SessionRegistry>().auto_start_brake() {
        AutoStartBrake::Off => return None,
        AutoStartBrake::Caution => CAUTION_PERCENT,
        AutoStartBrake::Critical => CRITICAL_PERCENT,
    };
    let threshold: u8 = if already_held {
        threshold.saturating_sub(RELEASE_MARGIN)
    } else {
        threshold
    };
    let percent: u8 = app
        .try_state::<MemoryService>()?
        .load()
        .map(|snapshot: MemorySnapshot| snapshot.percent)?;
    (percent >= threshold).then_some(percent)
}
