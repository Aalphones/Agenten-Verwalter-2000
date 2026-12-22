//! Speicherbremse und Obergrenze für den automatischen Start einer Station (ADR 100). Nach dem
//! Countdown entscheidet `start_or_hold`: starten oder halten. Ein Halt steht wie der Countdown nur
//! im Speicher (`Countdowns`); je gehaltener Station prüft ein Faden, wann sie starten darf.
//!
//! Sperren: `DECISION` wird vor jedem Zugriff auf `Countdowns` genommen, nie danach, und nie unter
//! einer anderen Sperre.
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use super::model::{ImplementationView, PhaseView, StationState, StationView};
use super::start::start_now;
use super::{announce, find_station};
use crate::diagnostics;
use crate::error::CommandError;
use crate::memory;
use crate::sessions::registry::SessionRegistry;

/// So oft fragt ein gehaltener Start nach.
const HOLD_POLL: Duration = Duration::from_secs(15);
/// Aus einem Halt wegen Speicher startet höchstens eine Station je Abstand, damit die Messung den
/// vorigen Start schon sieht.
const RELEASE_SPACING: Duration = Duration::from_secs(30);

/// Warum ein automatischer Start wartet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoldReason {
    /// Die Speicherzusage liegt über der Schwelle der Speicherbremse.
    Memory,
    /// Schon so viele Stationen arbeiten, wie die Obergrenze erlaubt.
    Slot,
}

/// Gemeinsame Sperre für Prüfung und Start, damit zwei Zeitgeber, die zugleich ablaufen, die
/// Obergrenze nicht beide unterlaufen. Hält den Zeitpunkt des letzten Starts aus einem Halt.
static DECISION: Mutex<Option<Instant>> = Mutex::new(None);

/// Was die Prüfung ergab; `Hold` mit der Zeile fürs Protokoll.
enum Decision {
    Start,
    Hold(HoldReason, String),
}

/// Nach dem Countdown: startet die Station oder hält sie. `true` = gestartet, `false` = gehalten.
pub fn start_or_hold(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
) -> Result<bool, CommandError> {
    let registry = app.state::<SessionRegistry>();
    let decision = lock_decision();
    let (reason, detail) = match decide(app, false) {
        Decision::Start => {
            start_now(app, implementation_id, station_id)?;
            return Ok(true);
        }
        Decision::Hold(reason, detail) => (reason, detail),
    };
    let token: u64 = registry.begin_hold(station_id, reason);
    let thread_app: AppHandle = app.clone();
    let thread_implementation: String = implementation_id.to_owned();
    let thread_station: String = station_id.to_owned();
    let spawned = thread::Builder::new()
        .name("implementation-hold".to_owned())
        .spawn(move || {
            wait_while_held(
                &thread_app,
                &thread_implementation,
                &thread_station,
                token,
                reason,
            );
        });
    if let Err(error) = spawned {
        let _ = registry.take_hold(station_id, token);
        return Err(CommandError::Implementation(format!(
            "Wartender Start nicht eingerichtet: {error}"
        )));
    }
    drop(decision);
    diagnostics::log(
        "bremse",
        &format!("Station {station_id} gehalten: {detail}"),
    );
    Ok(false)
}

/// Läuft im Faden `implementation-hold`, ohne gehaltene Sperre außer beim Neuentscheiden.
fn wait_while_held(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
    token: u64,
    first_reason: HoldReason,
) {
    let registry = app.state::<SessionRegistry>();
    let held_since: Instant = Instant::now();
    let mut reason: HoldReason = first_reason;
    loop {
        thread::sleep(HOLD_POLL);
        if registry.holds_hold(station_id, token).is_none() {
            return;
        }
        let view = match registry.implementation_view(implementation_id) {
            Ok(view) => view,
            Err(error) => {
                eprintln!("Gehaltene Station ohne Umsetzung: {error}");
                let _ = registry.take_hold(station_id, token);
                return;
            }
        };
        if view.cancelled_at.is_some()
            || view.pending_cancel.is_some()
            || !view.auto_start
            || find_station(&view, station_id).is_none()
        {
            let _ = registry.take_hold(station_id, token);
            announce_fresh(app, implementation_id);
            return;
        }
        if view.stop_after_current {
            // „Anhalten nach dieser Session“ greift wie nach dem Countdown: nichts startet.
            if registry.take_hold(station_id, token)
                && let Err(error) = registry.store_implementation_flags(
                    implementation_id,
                    false,
                    false,
                    view.finished_at,
                )
            {
                eprintln!("Halt der Umsetzung nicht gespeichert: {error}");
            }
            announce_fresh(app, implementation_id);
            return;
        }
        let mut last_release = lock_decision();
        match decide(app, true) {
            Decision::Start => {
                let is_spaced: bool = reason != HoldReason::Memory
                    || last_release.is_none_or(|at: Instant| at.elapsed() >= RELEASE_SPACING);
                if !is_spaced {
                    continue;
                }
                if !registry.take_hold(station_id, token) {
                    return;
                }
                *last_release = Some(Instant::now());
                diagnostics::log(
                    "bremse",
                    &format!(
                        "Station {station_id} gestartet nach {} s",
                        held_since.elapsed().as_secs()
                    ),
                );
                if let Err(error) = start_now(app, implementation_id, station_id) {
                    eprintln!("Gehaltene Station nicht gestartet: {error}");
                }
                drop(last_release);
                announce_fresh(app, implementation_id);
                return;
            }
            Decision::Hold(next, detail) if next != reason => {
                if !registry.set_hold_reason(station_id, token, next) {
                    return;
                }
                reason = next;
                drop(last_release);
                diagnostics::log(
                    "bremse",
                    &format!("Station {station_id} gehalten: {detail}"),
                );
                announce_fresh(app, implementation_id);
            }
            Decision::Hold(..) => {}
        }
    }
}

/// Speicher vor Obergrenze. `already_held`: der Start wartet schon, die Speicherbremse löst erst
/// unter der tieferen Schwelle.
fn decide(app: &AppHandle, already_held: bool) -> Decision {
    if let Some(percent) = memory::brake::holds(app, already_held) {
        return Decision::Hold(HoldReason::Memory, format!("Speicher {percent} %"));
    }
    let registry = app.state::<SessionRegistry>();
    let limit: u32 = registry.max_running_stations();
    if limit == 0 {
        return Decision::Start;
    }
    // Nicht lesbar: die Obergrenze hält nicht, sonst stünde jeder Start still.
    let Ok(views) = registry.implementation_views() else {
        return Decision::Start;
    };
    let running: u32 = running_stations(&views);
    if running >= limit {
        return Decision::Hold(
            HoldReason::Slot,
            format!("{running} von {limit} Stationen laufen"),
        );
    }
    Decision::Start
}

/// Arbeitende Stationen über alle Umsetzungen; fragende und wartende belegen keinen Platz.
fn running_stations(views: &[ImplementationView]) -> u32 {
    let count: usize = views
        .iter()
        .flat_map(|view: &ImplementationView| view.phases.iter())
        .flat_map(|phase: &PhaseView| phase.stations.iter())
        .filter(|station: &&StationView| {
            matches!(
                station.state,
                StationState::Starting | StationState::Running | StationState::WaitsForScript
            )
        })
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn announce_fresh(app: &AppHandle, implementation_id: &str) {
    if let Ok(fresh) = app
        .state::<SessionRegistry>()
        .implementation_view(implementation_id)
    {
        announce(app, &fresh);
    }
}

fn lock_decision() -> MutexGuard<'static, Option<Instant>> {
    DECISION.lock().unwrap_or_else(PoisonError::into_inner)
}
