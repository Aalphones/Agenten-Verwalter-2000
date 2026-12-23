//! Fertigmeldung einer Station (ADR 048, ADR 094, ADR 102): prüfen, Gate abwarten, abschließen.
//! Läuft das Gate bei der Antwort noch, ist die Meldung vorgemerkt; am Ende des Gates schließt der
//! Gate-Thread die Station ab oder schickt der Session die Ausgabe. Beide Wege enden in
//! `finish_station`.
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use super::background::{self, AfterRelease, RunState, StationClosings, StationGates};
use super::hooks::{self, HookTexts};
use super::model::ImplementationView;
use super::{
    CompleteOutcome, after_completion, announce, find_station, is_done, now_ms, plan_completion,
};
use crate::db::Database;
use crate::db::report::NewEntry;
use crate::db::station_completions::{self, CallOutcome, CallReason, QueuedStation};
use crate::diagnostics;
use crate::error::CommandError;
use crate::report;
use crate::sessions::registry::SessionRegistry;
use crate::station_hooks::{HookPoint, HookReport};

/// Bereich der Zeilen im Diagnose-Protokoll.
const LOG_AREA: &str = "session";

/// Eine geprüfte Fertigmeldung; als JSON auch die Vormerkung.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Completion {
    pub result: String,
    pub fix_needed: bool,
    pub bericht: Option<String>,
    pub notes: Vec<NewEntry>,
}

pub enum CompletionReply {
    Done(CompleteOutcome),
    /// Die Gate-Schritte laufen noch, seit so langer Zeit.
    Queued(Duration),
}

impl CompletionReply {
    /// Der Satz, den der Agent als Antwort der Fertigmeldung liest.
    pub fn text(&self) -> String {
        match self {
            CompletionReply::Done(outcome) => outcome.text(),
            CompletionReply::Queued(elapsed) => background::queued_text(*elapsed),
        }
    }
}

/// Eine Ablehnung mit dem Kurzwort für die Zählung.
struct Refusal {
    reason: CallReason,
    error: CommandError,
}

impl Refusal {
    fn new(reason: CallReason, message: String) -> Refusal {
        Refusal {
            reason,
            error: CommandError::Implementation(message),
        }
    }
}

impl From<CommandError> for Refusal {
    fn from(error: CommandError) -> Refusal {
        Refusal {
            reason: CallReason::Other,
            error,
        }
    }
}

/// Meldet die Station fertig, hängt bei `fix_needed` Fix-Runde und zweites Review an und plant
/// die Stationen, die danach starten dürfen; läuft das Gate noch, merkt sie die Meldung vor. Läuft
/// im MCP-Thread oder im Tauri-Befehl, ohne dass eine Sperre gehalten wird: die Registry nimmt
/// Datenbank-, Vorhaben- und Session-Sperren selbst, nacheinander.
pub fn complete_station(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
    completion: Completion,
) -> Result<CompletionReply, CommandError> {
    let reply = try_complete(app, implementation_id, station_id, completion);
    let (outcome, reason) = match &reply {
        Ok(CompletionReply::Done(_)) => (CallOutcome::Ok, None),
        Ok(CompletionReply::Queued(_)) => (CallOutcome::Queued, Some(CallReason::GateRunning)),
        Err(refusal) => (CallOutcome::Rejected, Some(refusal.reason)),
    };
    record_call(app, station_id, outcome, reason);
    reply.map_err(|refusal: Refusal| refusal.error)
}

fn try_complete(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
    completion: Completion,
) -> Result<CompletionReply, Refusal> {
    let deadline = background::deadline(Instant::now());
    let registry = app.state::<SessionRegistry>();
    let view = registry.implementation_view(implementation_id)?;
    check_open(&view, station_id)?;
    // Der Agent liest den Satz als Fehler seines Werkzeug-Aufrufs; gespeichert ist noch nichts.
    // Mit Notizen ist die Lücke geschlossen.
    if completion.notes.is_empty()
        && let Some(hint) = report::completion_gap(app, &view, station_id)
    {
        return Err(Refusal::new(CallReason::ReportGap, hint.to_owned()));
    }
    // Jedes Gate lehnt ab, solange es scheitert (anders als die einmalige Berichtslücke).
    match collect_gate(app, &view, station_id, &completion, deadline)? {
        RunState::Finished(Some(gate)) if gate.failed => {
            Err(Refusal::new(CallReason::GateFailed, gate.text))
        }
        RunState::Finished(_) => {
            finish_station(app, implementation_id, station_id, completion, deadline)
                .map(CompletionReply::Done)
        }
        RunState::Running { elapsed } => {
            announce_fresh(app, implementation_id);
            Ok(CompletionReply::Queued(elapsed))
        }
        RunState::Gone => Err(Refusal::new(
            CallReason::GateGone,
            background::GATE_GONE_TEXT.to_owned(),
        )),
    }
}

/// Lehnt ab, was sich nicht (mehr) fertig melden lässt.
fn check_open(view: &ImplementationView, station_id: &str) -> Result<(), Refusal> {
    plan_completion(view, station_id, false)
        .map(|_| ())
        .map_err(|message: String| Refusal::new(refusal_reason(view, station_id), message))
}

fn refusal_reason(view: &ImplementationView, station_id: &str) -> CallReason {
    if find_station(view, station_id).is_some_and(|(_, station)| is_done(station)) {
        CallReason::AlreadyDone
    } else {
        CallReason::Other
    }
}

/// Der gemeinsame Weg nach einem grünen Gate, für den direkten Aufruf und für eine vorgemerkte
/// Meldung: speichern (die Vormerkung endet im selben Zug), Notizen, Abschluss-Schritte bis
/// `deadline`, Bericht ordnen, Folgestationen planen.
fn finish_station(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
    completion: Completion,
    deadline: Instant,
) -> Result<CompleteOutcome, Refusal> {
    let registry = app.state::<SessionRegistry>();
    // Frisch gelesen: seit dem Aufruf kann die Umsetzung abgebrochen oder umgeplant sein.
    let view = registry.implementation_view(implementation_id)?;
    let (followups, hint) = plan_completion(&view, station_id, completion.fix_needed)
        .map_err(|message: String| Refusal::new(refusal_reason(&view, station_id), message))?;
    let result = completion.result.trim().to_owned();
    let bericht: Option<String> = completion
        .bericht
        .filter(|text: &String| !text.trim().is_empty());
    let stored_bericht: Option<&str> = bericht.as_deref().map(str::trim);
    registry.store_station_completion(station_id, &result, stored_bericht, &followups)?;
    let notes_hint = store_notes(app, implementation_id, station_id, completion.notes);
    let texts = ClosingTexts { result, bericht };
    let closing_hint = match collect_closing(app, &view, station_id, texts, deadline) {
        RunState::Finished(report) => report.map(|report: HookReport| report.text),
        RunState::Running { .. } => Some(background::CLOSING_RUNNING_HINT.to_owned()),
        RunState::Gone => Some(background::CLOSING_GONE_HINT.to_owned()),
    };
    report::on_station_completed(app, implementation_id, station_id);
    let mut outcome = after_completion(app, &registry, implementation_id)?;
    outcome.hint = join_hints(join_hints(hint, notes_hint), closing_hint);
    Ok(outcome)
}

/// Der Satz über die Notizen für die Antwort; `None` ohne Notizen.
fn store_notes(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
    notes: Vec<NewEntry>,
) -> Option<String> {
    if notes.is_empty() {
        return None;
    }
    let hint = match report::tools::store_completion_notes(app, implementation_id, notes) {
        Ok(numbers) => {
            let names: Vec<String> = numbers
                .iter()
                .map(|number: &u32| format!("n{number}"))
                .collect();
            format!("Notizen angehängt: {}.", names.join(", "))
        }
        Err(error) => {
            eprintln!("Notizen der Station {station_id} nicht gespeichert: {error}");
            format!("Notizen nicht gespeichert: {error}")
        }
    };
    Some(hint)
}

/// Antwort auf eine weitere Meldung, solange eine vorgemerkt ist; sie ändert nichts. `None` ohne
/// Vormerkung. Fehlt der Gate-Lauf dazu (Fehler beim Verarbeiten), startet er hier neu.
pub fn queued_answer(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
) -> Option<CompletionReply> {
    let is_queued = matches!(load_queued(app, station_id), Ok(Some(_)));
    if !is_queued || !resume_gate(app, implementation_id, station_id) {
        return None;
    }
    let elapsed = app
        .state::<StationGates>()
        .0
        .running_for(station_id)
        .unwrap_or_default();
    Some(CompletionReply::Queued(elapsed))
}

/// Nach dem App-Start: lässt das Gate jeder vorgemerkten Station neu laufen.
pub fn resume_queued(app: &AppHandle) {
    let queued = app
        .state::<Arc<Database>>()
        .with(|connection| station_completions::queued_stations(connection));
    match queued {
        Ok(stations) => {
            for QueuedStation {
                station_id,
                implementation_id,
            } in stations
            {
                resume_gate(app, &implementation_id, &station_id);
            }
        }
        Err(error) => diagnostics::log(
            LOG_AREA,
            &format!("Vorgemerkte Fertigmeldungen nicht gelesen: {error}"),
        ),
    }
}

/// Sorgt dafür, dass zur Vormerkung ein Gate läuft. `false`, wenn die Station nicht mehr offen ist
/// (die Vormerkung verfällt) oder ihr Vorhaben archiviert (sie bleibt bis zum nächsten App-Start).
fn resume_gate(app: &AppHandle, implementation_id: &str, station_id: &str) -> bool {
    let registry = app.state::<SessionRegistry>();
    let view = match registry.implementation_view(implementation_id) {
        Ok(view) => view,
        Err(error) => {
            diagnostics::log(
                LOG_AREA,
                &format!("Gate der Station {station_id} nicht neu gestartet: {error}"),
            );
            return false;
        }
    };
    if let Err(refusal) = check_open(&view, station_id) {
        drop_queued(app, implementation_id, station_id, refusal.reason);
        return false;
    }
    // Ohne geladene Session liefe kein Gate-Schritt, und die Station gälte ungeprüft als grün.
    if !has_loaded_session(&registry, &view, station_id) {
        return false;
    }
    app.state::<StationGates>().0.start_parked(
        station_id,
        gate_run(app, &view, station_id),
        gate_end(app, implementation_id, station_id),
    );
    true
}

fn has_loaded_session(
    registry: &SessionRegistry,
    view: &ImplementationView,
    station_id: &str,
) -> bool {
    session_of(view, station_id)
        .is_some_and(|session_id: String| registry.project_of(&session_id).is_ok())
}

fn session_of(view: &ImplementationView, station_id: &str) -> Option<String> {
    find_station(view, station_id).and_then(|(_, station)| station.session_id.clone())
}

/// Wertet das Ende des Gates für eine vorgemerkte Meldung aus; läuft im Gate-Thread. Zurück kommt
/// die Nachricht an die Session, wenn die Station offen bleibt.
fn conclude_queued(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
    gate: Option<Option<HookReport>>,
) -> Option<String> {
    let fail = |reason: CallReason, message: String| {
        drop_queued(app, implementation_id, station_id, reason);
        Some(message)
    };
    let completion = match load_queued(app, station_id) {
        Ok(Some(completion)) => completion,
        Ok(None) => return None,
        Err(error) => {
            return fail(
                CallReason::Other,
                format!(
                    "Deine vorgemerkte Fertigmeldung ist nicht lesbar ({error}), die Station ist \
                     nicht abgeschlossen. Melde erneut fertig."
                ),
            );
        }
    };
    match gate {
        None => return fail(CallReason::GateGone, background::GATE_GONE_TEXT.to_owned()),
        Some(Some(report)) if report.failed => {
            return fail(
                CallReason::GateFailed,
                background::gate_red_text(&report.text),
            );
        }
        Some(_) => {}
    }
    let deadline = background::deadline(Instant::now());
    match finish_station(app, implementation_id, station_id, completion, deadline) {
        Ok(outcome) => {
            record_call(app, station_id, CallOutcome::QueuedOk, None);
            note_in_chat(app, implementation_id, station_id, &outcome);
            None
        }
        Err(refusal) => {
            diagnostics::log(
                LOG_AREA,
                &format!(
                    "Vorgemerkte Fertigmeldung der Station {station_id}: {}",
                    refusal.error
                ),
            );
            let view = app
                .state::<SessionRegistry>()
                .implementation_view(implementation_id);
            match view {
                // Gespeichert ist sie, erst danach ging etwas schief.
                Ok(view) if refusal_reason(&view, station_id) == CallReason::AlreadyDone => {
                    record_call(app, station_id, CallOutcome::QueuedOk, None);
                    None
                }
                // In einer abgebrochenen Umsetzung gibt es nichts mehr zu melden.
                Ok(view) if view.cancelled_at.is_some() => {
                    drop_queued(app, implementation_id, station_id, refusal.reason);
                    None
                }
                _ => fail(
                    refusal.reason,
                    format!(
                        "Das Gate ist grün, die Station ließ sich aber nicht abschließen: {}. \
                         Melde erneut fertig.",
                        refusal.error
                    ),
                ),
            }
        }
    }
}

/// Der Agent hat seine Antwort schon beendet: das Ergebnis samt Hinweisen der Abschluss-Schritte
/// steht deshalb als Zeile im Chat, ohne ihn zu wecken.
fn note_in_chat(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
    outcome: &CompleteOutcome,
) {
    let registry = app.state::<SessionRegistry>();
    let noted = registry
        .implementation_view(implementation_id)
        .map(|view: ImplementationView| session_of(&view, station_id))
        .and_then(|session_id: Option<String>| match session_id {
            Some(session_id) => {
                registry.note_info(app, &session_id, format!("Gate grün. {}", outcome.text()))
            }
            None => Ok(()),
        });
    if let Err(error) = noted {
        eprintln!("Abschluss der Station {station_id} nicht im Chat vermerkt: {error}");
    }
}

/// Schickt der Session der Station eine Nachricht; ein ruhender Agent startet dafür.
fn send_to_session(app: &AppHandle, implementation_id: &str, station_id: &str, text: &str) {
    let registry = app.state::<SessionRegistry>();
    let sent = registry
        .implementation_view(implementation_id)
        .map(|view: ImplementationView| session_of(&view, station_id))
        .and_then(|session_id: Option<String>| match session_id {
            Some(session_id) => registry.send(app, &session_id, text, &[], &[]),
            None => Ok(()),
        });
    if let Err(error) = sent {
        diagnostics::log(
            LOG_AREA,
            &format!("Ergebnis des Gates nicht an Station {station_id} geschickt: {error}"),
        );
    }
}

fn load_queued(app: &AppHandle, station_id: &str) -> Result<Option<Completion>, CommandError> {
    app.state::<Arc<Database>>()
        .with(|connection| station_completions::queued_payload(connection, station_id))?
        .map(|payload: String| {
            serde_json::from_str(&payload)
                .map_err(|error: serde_json::Error| CommandError::Database(error.to_string()))
        })
        .transpose()
}

/// Beendet eine Vormerkung, ohne dass die Station fertig ist.
fn drop_queued(app: &AppHandle, implementation_id: &str, station_id: &str, reason: CallReason) {
    let deleted = app
        .state::<Arc<Database>>()
        .with(|connection| station_completions::delete_queued(connection, station_id));
    if let Err(error) = deleted {
        diagnostics::log(
            LOG_AREA,
            &format!("Vormerkung der Station {station_id} nicht gelöscht: {error}"),
        );
    }
    record_call(app, station_id, CallOutcome::QueuedFailed, Some(reason));
    announce_fresh(app, implementation_id);
}

/// Zählt einen Aufruf der Fertigmeldung oder das Ende einer Vormerkung; ein Schreibfehler hält
/// nichts auf.
pub fn record_call(
    app: &AppHandle,
    station_id: &str,
    outcome: CallOutcome,
    reason: Option<CallReason>,
) {
    let stored = app.state::<Arc<Database>>().with(|connection| {
        station_completions::insert_call(connection, station_id, now_ms() as i64, outcome, reason)
    });
    if let Err(error) = stored {
        eprintln!("Fertigmeldung der Station {station_id} nicht gezählt: {error}");
    }
}

fn announce_fresh(app: &AppHandle, implementation_id: &str) {
    if let Ok(view) = app
        .state::<SessionRegistry>()
        .implementation_view(implementation_id)
    {
        announce(app, &view);
    }
}

/// Ergebnis der Abschluss-Schritte, die bei der Fertigmeldung noch liefen; `None`, wenn es für die
/// Station keine solchen gibt oder sie wieder offen ist (ADR 094).
pub fn pending_closing(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
) -> Option<String> {
    let view = app
        .state::<SessionRegistry>()
        .implementation_view(implementation_id)
        .ok()?;
    let (_, station) = find_station(&view, station_id)?;
    // Eine wieder aktive Station meldet neu fertig; ein altes Ergebnis darf das nicht abfangen.
    station.completed_at?;
    let closings = app.state::<StationClosings>();
    closings
        .0
        .collect(station_id, background::deadline(Instant::now()))
        .map(background::closing_text)
}

/// Texte für die Abschluss-Schritte, die der Hintergrund-Thread besitzen muss.
struct ClosingTexts {
    result: String,
    bericht: Option<String>,
}

/// Abschluss-Schritte nach dem Speichern im Hintergrund (ADR 094): warten bis `deadline`.
fn collect_closing(
    app: &AppHandle,
    view: &ImplementationView,
    station_id: &str,
    texts: ClosingTexts,
    deadline: Instant,
) -> RunState<Option<HookReport>> {
    let closings = app.state::<StationClosings>();
    let app = app.clone();
    let view = view.clone();
    let id = station_id.to_owned();
    // Alter null: ein liegengebliebenes Ergebnis einer früheren Meldung zählt nie.
    closings
        .0
        .collect_or_start(station_id, deadline, Duration::ZERO, move || {
            let registry = app.state::<SessionRegistry>();
            let texts = HookTexts {
                result: Some(&texts.result),
                bericht: texts.bericht.as_deref(),
            };
            run_station_hook(&registry, &view, &id, HookPoint::Abschluss, texts)
        })
}

/// Gate-Schritte der Station im Hintergrund (ADR 094): ein Ergebnis abholen oder bis `deadline`
/// warten; laufen sie dann noch, wird `completion` vorgemerkt (ADR 102).
fn collect_gate(
    app: &AppHandle,
    view: &ImplementationView,
    station_id: &str,
    completion: &Completion,
    deadline: Instant,
) -> Result<RunState<Option<HookReport>>, CommandError> {
    let gates = app.state::<StationGates>();
    gates.0.collect_or_park(
        station_id,
        deadline,
        background::GATE_MAX_AGE,
        gate_run(app, view, station_id),
        gate_end(app, &view.id, station_id),
        || {
            let payload = serde_json::to_string(completion)
                .map_err(|error: serde_json::Error| CommandError::Database(error.to_string()))?;
            app.state::<Arc<Database>>().with(|connection| {
                station_completions::queue(connection, station_id, &payload, now_ms() as i64)
            })
        },
    )
}

fn gate_run(
    app: &AppHandle,
    view: &ImplementationView,
    station_id: &str,
) -> impl FnOnce() -> Option<HookReport> + Send + 'static + use<> {
    let app = app.clone();
    let view = view.clone();
    let id = station_id.to_owned();
    move || {
        let registry = app.state::<SessionRegistry>();
        run_station_hook(&registry, &view, &id, HookPoint::Gate, HookTexts::default())
    }
}

fn gate_end(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
) -> impl FnOnce(Option<Option<HookReport>>) -> Option<AfterRelease> + Send + 'static + use<> {
    let app = app.clone();
    let implementation_id = implementation_id.to_owned();
    let id = station_id.to_owned();
    move |gate: Option<Option<HookReport>>| {
        let message = conclude_queued(&app, &implementation_id, &id, gate)?;
        let after: AfterRelease =
            Box::new(move || send_to_session(&app, &implementation_id, &id, &message));
        Some(after)
    }
}

/// Stations-Skripte nur für Stationen des Agenten mit Session; die des Benutzers (Merge) lösen
/// keine aus.
fn run_station_hook(
    registry: &SessionRegistry,
    view: &ImplementationView,
    station_id: &str,
    point: HookPoint,
    texts: HookTexts<'_>,
) -> Option<HookReport> {
    let (phase, station) = find_station(view, station_id)?;
    if station.by_user {
        return None;
    }
    let session_id = station.session_id.as_deref()?;
    hooks::run_for_station(registry, point, view, phase, station, session_id, texts)
}

/// Hinweis des Plans und Ausgabe-Block der Abschluss-Schritte, durch eine Leerzeile getrennt.
fn join_hints(hint: Option<String>, closing: Option<String>) -> Option<String> {
    let parts: Vec<String> = [hint, closing]
        .into_iter()
        .flatten()
        .filter(|text: &String| !text.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("\n\n"))
}
