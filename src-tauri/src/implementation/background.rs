//! Stations-Skripte der Fertigmeldung im Hintergrund (ADR 094). Skript-Schritte dürfen Minuten
//! laufen (etwa bis die Pipelines grün sind), der Aufruf des Agenten an den MCP-Zugang bricht aber
//! nach 60 s ab. Gate und Abschluss laufen deshalb je Station einmal in einem eigenen Thread; die
//! Meldung wartet bis `deadline(start)` und antwortet sonst mit „läuft noch“. Eine spätere Meldung
//! holt das Ergebnis ab. Die Threads speichern nie etwas an der Station.
use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::station_hooks::HookReport;

/// Claude Code bricht einen Aufruf an den MCP-Zugang nach 60 s ab (gemessen am 2026-12-09); die
/// Antwort muss davor stehen. Gilt für den ganzen Aufruf, Gate und Abschluss zusammen.
const CALL_BUDGET: Duration = Duration::from_secs(40);
/// Ein älteres Gate-Ergebnis wird verworfen und das Gate läuft neu: seitdem kann sich der Stand
/// geändert haben, den es geprüft hat.
pub const GATE_MAX_AGE: Duration = Duration::from_secs(10 * 60);
const THREAD_NAME: &str = "station-hook";

/// Bis wann ein Aufruf, der zu `start` begann, auf Skripte wartet.
pub fn deadline(start: Instant) -> Instant {
    start + CALL_BUDGET
}

/// Gate-Läufe je Station; `None`, wenn die Station keine Skripte auslöst.
#[derive(Default)]
pub struct StationGates(pub HookRuns<Option<HookReport>>);

/// Abschluss-Läufe je fertig gemeldeter Station, bis ihr Ergebnis abgeholt ist.
#[derive(Default)]
pub struct StationClosings(pub HookRuns<Option<HookReport>>);

pub enum RunState<T> {
    /// Ergebnis abgeholt; der nächste Aufruf startet neu.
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

pub struct HookRuns<T> {
    shared: Arc<Shared<T>>,
}

struct Shared<T> {
    slots: Mutex<HashMap<String, Slot<T>>>,
    changed: Condvar,
}

impl<T> Default for HookRuns<T> {
    fn default() -> Self {
        HookRuns {
            shared: Arc::new(Shared {
                slots: Mutex::new(HashMap::new()),
                changed: Condvar::new(),
            }),
        }
    }
}

impl<T: Send + 'static> HookRuns<T> {
    /// Holt ein Ergebnis der Station ab, das nicht älter als `max_age` ist, oder wartet bis
    /// `deadline` auf den laufenden Lauf; gibt es keinen, startet `run` im Hintergrund. Je Station
    /// läuft höchstens ein Lauf.
    pub fn collect_or_start(
        &self,
        key: &str,
        deadline: Instant,
        max_age: Duration,
        run: impl FnOnce() -> T + Send + 'static,
    ) -> RunState<T> {
        let mut slots = self.shared.lock();
        if !has_usable_slot(&slots, key, max_age) {
            slots.insert(
                key.to_owned(),
                Slot::Running {
                    started: Instant::now(),
                },
            );
            if let Err(error) = self.spawn(key, run) {
                slots.remove(key);
                eprintln!("Stations-Skripte für {key} starten nicht: {error}");
                return RunState::Gone;
            }
        }
        self.wait_for(slots, key, deadline)
    }

    /// Wie `collect_or_start`, startet aber nichts; `None`, wenn es für `key` keinen Lauf gibt.
    pub fn collect(&self, key: &str, deadline: Instant) -> Option<RunState<T>> {
        let slots = self.shared.lock();
        if !slots.contains_key(key) {
            return None;
        }
        Some(self.wait_for(slots, key, deadline))
    }

    fn wait_for(
        &self,
        mut slots: MutexGuard<'_, HashMap<String, Slot<T>>>,
        key: &str,
        deadline: Instant,
    ) -> RunState<T> {
        loop {
            let started = match slots.get(key) {
                None => return RunState::Gone,
                Some(Slot::Finished { .. }) => {
                    return match slots.remove(key) {
                        Some(Slot::Finished { result, .. }) => RunState::Finished(result),
                        _ => RunState::Gone,
                    };
                }
                Some(Slot::Running { started }) => *started,
            };
            let now = Instant::now();
            if now >= deadline {
                return RunState::Running {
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

    fn spawn(&self, key: &str, run: impl FnOnce() -> T + Send + 'static) -> std::io::Result<()> {
        let shared = Arc::clone(&self.shared);
        let key = key.to_owned();
        thread::Builder::new()
            .name(THREAD_NAME.to_owned())
            .spawn(move || {
                let outcome = panic::catch_unwind(AssertUnwindSafe(run));
                let mut slots = shared.lock();
                match outcome {
                    Ok(result) => {
                        slots.insert(
                            key,
                            Slot::Finished {
                                result,
                                finished: Instant::now(),
                            },
                        );
                    }
                    // Ohne Eintrag startet der nächste Aufruf neu, statt ewig zu warten.
                    Err(_) => {
                        slots.remove(&key);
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
fn has_usable_slot<T>(slots: &HashMap<String, Slot<T>>, key: &str, max_age: Duration) -> bool {
    match slots.get(key) {
        None => false,
        Some(Slot::Running { .. }) => true,
        Some(Slot::Finished { finished, .. }) => finished.elapsed() <= max_age,
    }
}

/// Antwort an den Agenten, solange das Gate noch läuft.
pub fn gate_running_text(elapsed: Duration) -> String {
    format!(
        "Die Gate-Schritte der Stations-Skripte laufen seit {} s und sind noch nicht fertig; \
         gespeichert ist nichts. Melde in einer Minute mit demselben Aufruf erneut fertig, dann \
         wird ihr Ergebnis abgeholt.",
        elapsed.as_secs()
    )
}

pub const GATE_GONE_TEXT: &str = "Die Gate-Schritte der Stations-Skripte endeten ohne Ergebnis; \
                                  gespeichert ist nichts. Melde erneut fertig.";

/// Hinweis der Fertigmeldung, wenn die Abschluss-Schritte bei der Antwort noch laufen.
pub const CLOSING_RUNNING_HINT: &str = "Die Abschluss-Schritte der Stations-Skripte laufen noch im Hintergrund. Ihr Ergebnis \
     liefert ein weiterer Aufruf von implementation_complete_station (die Station bleibt fertig).";

pub const CLOSING_GONE_HINT: &str =
    "Die Abschluss-Schritte der Stations-Skripte endeten ohne Ergebnis; die Station bleibt fertig.";

/// Antwort auf einen Aufruf nach der Fertigmeldung, der das Ergebnis der Abschluss-Schritte abholt.
pub fn closing_text(state: RunState<Option<HookReport>>) -> String {
    let prefix = "Die Station ist schon fertig gemeldet.";
    match state {
        RunState::Finished(Some(report)) if !report.text.is_empty() => {
            format!(
                "{prefix} Ergebnis der Abschluss-Schritte:\n\n{}",
                report.text
            )
        }
        RunState::Finished(_) => format!("{prefix} Die Abschluss-Schritte sind fertig."),
        RunState::Running { elapsed } => format!(
            "{prefix} Die Abschluss-Schritte laufen seit {} s; frag in einer Minute erneut nach.",
            elapsed.as_secs()
        ),
        RunState::Gone => format!("{prefix} Die Abschluss-Schritte endeten ohne Ergebnis."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const STATION: &str = "station-1";
    const SHORT_WAIT: Duration = Duration::from_millis(50);
    const SLOW_RUN: Duration = Duration::from_millis(400);
    const ANY_AGE: Duration = Duration::from_secs(60);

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

    fn soon(wait: Duration) -> Instant {
        Instant::now() + wait
    }

    #[test]
    fn slow_run_answers_by_the_deadline_and_hands_over_its_result_later() {
        let runs_of: HookRuns<u32> = HookRuns::default();
        let runs = Arc::new(AtomicUsize::new(0));

        let asked = Instant::now();
        let first = runs_of.collect_or_start(
            STATION,
            soon(SHORT_WAIT),
            ANY_AGE,
            counted_run(&runs, SLOW_RUN, 7),
        );
        assert!(
            asked.elapsed() < SLOW_RUN,
            "die Meldung wartet nicht auf den ganzen Lauf"
        );
        assert!(matches!(first, RunState::Running { .. }));

        let second = runs_of.collect_or_start(
            STATION,
            soon(SHORT_WAIT),
            ANY_AGE,
            counted_run(&runs, SLOW_RUN, 8),
        );
        assert!(matches!(second, RunState::Running { .. }));

        thread::sleep(SLOW_RUN);
        let third = runs_of.collect_or_start(
            STATION,
            soon(SHORT_WAIT),
            ANY_AGE,
            counted_run(&runs, SLOW_RUN, 9),
        );
        assert!(matches!(third, RunState::Finished(7)));
        assert_eq!(runs.load(Ordering::SeqCst), 1, "je Station nur ein Lauf");
    }

    #[test]
    fn fast_run_is_answered_in_the_same_call() {
        let runs_of: HookRuns<u32> = HookRuns::default();
        let runs = Arc::new(AtomicUsize::new(0));
        let outcome = runs_of.collect_or_start(
            STATION,
            soon(SLOW_RUN),
            ANY_AGE,
            counted_run(&runs, Duration::ZERO, 3),
        );
        assert!(matches!(outcome, RunState::Finished(3)));
    }

    #[test]
    fn collected_result_is_not_handed_out_twice() {
        let runs_of: HookRuns<u32> = HookRuns::default();
        let runs = Arc::new(AtomicUsize::new(0));
        let first = runs_of.collect_or_start(
            STATION,
            soon(SLOW_RUN),
            ANY_AGE,
            counted_run(&runs, Duration::ZERO, 1),
        );
        let second = runs_of.collect_or_start(
            STATION,
            soon(SLOW_RUN),
            ANY_AGE,
            counted_run(&runs, Duration::ZERO, 2),
        );
        assert!(matches!(first, RunState::Finished(1)));
        assert!(matches!(second, RunState::Finished(2)));
        assert_eq!(runs.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn panicking_run_frees_the_station_for_a_new_run() {
        let runs_of: HookRuns<u32> = HookRuns::default();
        let crashed = runs_of.collect_or_start(STATION, soon(SLOW_RUN), ANY_AGE, || -> u32 {
            panic!("Skript-Schritt abgestürzt")
        });
        assert!(matches!(crashed, RunState::Gone));
        let runs = Arc::new(AtomicUsize::new(0));
        let retried = runs_of.collect_or_start(
            STATION,
            soon(SLOW_RUN),
            ANY_AGE,
            counted_run(&runs, Duration::ZERO, 5),
        );
        assert!(matches!(retried, RunState::Finished(5)));
    }

    #[test]
    fn collect_hands_over_a_run_left_running_without_starting_one() {
        let runs_of: HookRuns<u32> = HookRuns::default();
        assert!(runs_of.collect(STATION, soon(SHORT_WAIT)).is_none());

        let runs = Arc::new(AtomicUsize::new(0));
        let started = runs_of.collect_or_start(
            STATION,
            soon(SHORT_WAIT),
            ANY_AGE,
            counted_run(&runs, SLOW_RUN, 4),
        );
        assert!(matches!(started, RunState::Running { .. }));
        let later = runs_of.collect(STATION, soon(SLOW_RUN * 2));
        assert!(matches!(later, Some(RunState::Finished(4))));
        assert!(runs_of.collect(STATION, soon(SHORT_WAIT)).is_none());
        assert_eq!(runs.load(Ordering::SeqCst), 1);
    }
}
