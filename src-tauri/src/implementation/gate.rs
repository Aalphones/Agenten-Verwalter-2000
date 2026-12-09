//! Gate der Fertigmeldung im Hintergrund (ADR 094). Gate-Schritte dürfen Minuten laufen (etwa bis
//! die Pipelines grün sind), der Aufruf des Agenten an den MCP-Zugang bricht aber nach 60 s ab.
//! Die Meldung startet das Gate deshalb einmal je Station in einem eigenen Thread, wartet höchstens
//! `WAIT` und lehnt sonst mit „läuft noch“ ab; eine spätere Meldung holt das Ergebnis ab. Der
//! Thread speichert nie etwas: fertig meldet nur ein Aufruf, dessen Antwort der Agent auch liest.
use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::station_hooks::HookReport;

/// Claude Code bricht einen Aufruf an den MCP-Zugang nach 60 s ab (gemessen am 2026-12-09); die
/// Antwort muss davor stehen, auch wenn vor dem Gate noch Prüfungen liefen.
pub const WAIT: Duration = Duration::from_secs(40);
/// Ein älteres Ergebnis wird verworfen und das Gate läuft neu: seitdem kann sich der Stand
/// geändert haben, den es geprüft hat.
const RESULT_MAX_AGE: Duration = Duration::from_secs(10 * 60);
const THREAD_NAME: &str = "station-gate";

/// Das Gate der Stationen: `None`, wenn die Station keine Skripte auslöst.
pub type StationGates = GateRuns<Option<HookReport>>;

pub enum GateState<T> {
    /// Ergebnis abgeholt; der nächste Aufruf startet das Gate neu.
    Finished(T),
    Running {
        elapsed: Duration,
    },
    /// Der Lauf endete ohne Ergebnis (Panik) oder ein anderer Aufruf hat es abgeholt.
    Gone,
}

enum Slot<T> {
    Running { started: Instant },
    Finished { result: T, finished: Instant },
}

pub struct GateRuns<T> {
    shared: Arc<Shared<T>>,
}

struct Shared<T> {
    slots: Mutex<HashMap<String, Slot<T>>>,
    changed: Condvar,
}

impl<T> Default for GateRuns<T> {
    fn default() -> Self {
        GateRuns {
            shared: Arc::new(Shared {
                slots: Mutex::new(HashMap::new()),
                changed: Condvar::new(),
            }),
        }
    }
}

impl<T: Send + 'static> GateRuns<T> {
    /// Holt ein frisches Ergebnis der Station ab oder wartet höchstens `wait` auf den laufenden
    /// Lauf; gibt es keinen, startet `run` im Hintergrund. Je Station läuft höchstens ein Lauf.
    pub fn collect_or_start(
        &self,
        station_id: &str,
        wait: Duration,
        run: impl FnOnce() -> T + Send + 'static,
    ) -> GateState<T> {
        let deadline = Instant::now() + wait;
        let mut slots = self.shared.lock();
        if !has_usable_slot(&slots, station_id) {
            slots.insert(
                station_id.to_owned(),
                Slot::Running {
                    started: Instant::now(),
                },
            );
            if let Err(error) = self.spawn(station_id, run) {
                slots.remove(station_id);
                eprintln!("Gate der Station {station_id} startet nicht: {error}");
                return GateState::Gone;
            }
        }
        loop {
            let started = match slots.get(station_id) {
                None => return GateState::Gone,
                Some(Slot::Finished { .. }) => {
                    return match slots.remove(station_id) {
                        Some(Slot::Finished { result, .. }) => GateState::Finished(result),
                        _ => GateState::Gone,
                    };
                }
                Some(Slot::Running { started }) => *started,
            };
            let now = Instant::now();
            if now >= deadline {
                return GateState::Running {
                    elapsed: now.duration_since(started),
                };
            }
            slots = self
                .shared
                .changed
                .wait_timeout(slots, deadline - now)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    fn spawn(
        &self,
        station_id: &str,
        run: impl FnOnce() -> T + Send + 'static,
    ) -> std::io::Result<()> {
        let shared = Arc::clone(&self.shared);
        let station_id = station_id.to_owned();
        thread::Builder::new()
            .name(THREAD_NAME.to_owned())
            .spawn(move || {
                let outcome = panic::catch_unwind(AssertUnwindSafe(run));
                let mut slots = shared.lock();
                match outcome {
                    Ok(result) => {
                        slots.insert(
                            station_id,
                            Slot::Finished {
                                result,
                                finished: Instant::now(),
                            },
                        );
                    }
                    // Ohne Eintrag startet die nächste Meldung das Gate neu, statt ewig zu warten.
                    Err(_) => {
                        slots.remove(&station_id);
                    }
                }
                shared.changed.notify_all();
            })
            .map(|_| ())
    }
}

impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Slot<T>>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Ein laufender Lauf oder ein frisches Ergebnis; ein veraltetes zählt nicht.
fn has_usable_slot<T>(slots: &HashMap<String, Slot<T>>, station_id: &str) -> bool {
    match slots.get(station_id) {
        None => false,
        Some(Slot::Running { .. }) => true,
        Some(Slot::Finished { finished, .. }) => finished.elapsed() <= RESULT_MAX_AGE,
    }
}

/// Antwort an den Agenten, solange das Gate noch läuft.
pub fn running_text(elapsed: Duration) -> String {
    format!(
        "Die Gate-Schritte der Stations-Skripte laufen seit {} s und sind noch nicht fertig; \
         gespeichert ist nichts. Melde in einer Minute mit demselben Aufruf erneut fertig, dann \
         wird ihr Ergebnis abgeholt.",
        elapsed.as_secs()
    )
}

pub const GONE_TEXT: &str = "Die Gate-Schritte der Stations-Skripte endeten ohne Ergebnis; gespeichert ist nichts. Melde \
     erneut fertig.";

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const STATION: &str = "station-1";
    const SHORT_WAIT: Duration = Duration::from_millis(50);
    const SLOW_RUN: Duration = Duration::from_millis(400);

    fn counted_run(
        runs: &Arc<AtomicUsize>,
        duration: Duration,
        value: u32,
    ) -> impl FnOnce() -> u32 + Send + 'static {
        let runs = Arc::clone(runs);
        move || {
            runs.fetch_add(1, Ordering::SeqCst);
            thread::sleep(duration);
            value
        }
    }

    #[test]
    fn slow_gate_answers_within_the_wait_and_hands_over_its_result_later() {
        let gates: GateRuns<u32> = GateRuns::default();
        let runs = Arc::new(AtomicUsize::new(0));

        let asked = Instant::now();
        let first = gates.collect_or_start(STATION, SHORT_WAIT, counted_run(&runs, SLOW_RUN, 7));
        assert!(
            asked.elapsed() < SLOW_RUN,
            "die Meldung wartet nicht auf das ganze Gate"
        );
        assert!(matches!(first, GateState::Running { .. }));

        let second = gates.collect_or_start(STATION, SHORT_WAIT, counted_run(&runs, SLOW_RUN, 8));
        assert!(matches!(second, GateState::Running { .. }));

        thread::sleep(SLOW_RUN);
        let third = gates.collect_or_start(STATION, SHORT_WAIT, counted_run(&runs, SLOW_RUN, 9));
        assert!(matches!(third, GateState::Finished(7)));
        assert_eq!(runs.load(Ordering::SeqCst), 1, "je Station nur ein Lauf");
    }

    #[test]
    fn fast_gate_is_answered_in_the_same_call() {
        let gates: GateRuns<u32> = GateRuns::default();
        let runs = Arc::new(AtomicUsize::new(0));
        let outcome =
            gates.collect_or_start(STATION, SLOW_RUN, counted_run(&runs, Duration::ZERO, 3));
        assert!(matches!(outcome, GateState::Finished(3)));
    }

    #[test]
    fn collected_result_is_not_handed_out_twice() {
        let gates: GateRuns<u32> = GateRuns::default();
        let runs = Arc::new(AtomicUsize::new(0));
        let first =
            gates.collect_or_start(STATION, SLOW_RUN, counted_run(&runs, Duration::ZERO, 1));
        let second =
            gates.collect_or_start(STATION, SLOW_RUN, counted_run(&runs, Duration::ZERO, 2));
        assert!(matches!(first, GateState::Finished(1)));
        assert!(matches!(second, GateState::Finished(2)));
        assert_eq!(runs.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn panicking_gate_frees_the_station_for_a_new_run() {
        let gates: GateRuns<u32> = GateRuns::default();
        let crashed = gates.collect_or_start(STATION, SLOW_RUN, || -> u32 {
            panic!("Gate-Schritt abgestürzt")
        });
        assert!(matches!(crashed, GateState::Gone));
        let runs = Arc::new(AtomicUsize::new(0));
        let retried =
            gates.collect_or_start(STATION, SLOW_RUN, counted_run(&runs, Duration::ZERO, 5));
        assert!(matches!(retried, GateState::Finished(5)));
    }
}
