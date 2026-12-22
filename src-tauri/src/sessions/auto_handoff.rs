//! Automatisch weiter: startet nach einer Antwort mit Einstiegszeile die Folgesession selbst (ADR 040).

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager};

use crate::diagnostics;
use crate::memory::brake;
use crate::sessions::model::{HandoffHalt, HandoffLine, HandoffStartedEvent, SessionSummary};
use crate::sessions::registry::{Session, SessionRegistry};

pub const AUTO_HANDOFF_DELAY: Duration = Duration::from_secs(10);
pub const AUTO_HANDOFF_CHAIN_LIMIT: u32 = 6;
pub const HANDOFF_STARTED_EVENT: &str = "session://handoff-started";
/// So oft fragt ein von der Speicherbremse gehaltener Start nach (ADR 100).
const HOLD_POLL: Duration = Duration::from_secs(15);

/// Was im Vorhaben nach einer Session kommt.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct FollowUp {
    /// Eine andere Session mit höherer Nummer hat schon begonnen (Status nicht „Neu“).
    pub later_started: bool,
    /// Eine andere Session steht im Status „Neu“.
    pub pending_new: bool,
}

/// Ein begonnener Countdown, wie ihn der Zeitgeber beim Ablauf einlöst.
#[derive(Debug, Clone)]
pub(crate) struct ScheduledHandoff {
    pub token: u64,
    pub line: HandoffLine,
    /// `auto_chain` der Session, deren Antwort die Zeile trägt.
    pub chain: u32,
}

/// Prüft nach einer abgeschlossenen Antwort oder beim Einschalten, ob ein Countdown beginnt, und
/// startet dann den Zeitgeber. Nie unter einer Sperre aufrufen: nimmt Vorhaben- und Session-Sperren
/// selbst, nacheinander.
pub fn consider(app: &AppHandle, session: &Arc<Session>) {
    // Eine Station meldet sich selbst fertig; ihre Folgesession startet die Umsetzung.
    if session.is_station() {
        return;
    }
    let registry = app.state::<SessionRegistry>();
    if !registry.project_auto_handoff(session.project_id()) {
        return;
    }
    let follow_up: FollowUp = registry.follow_up(session);
    let Some(scheduled) = registry.schedule_auto_handoff(app, session, follow_up) else {
        return;
    };
    let token: u64 = scheduled.token;
    let thread_app: AppHandle = app.clone();
    let thread_session: Arc<Session> = Arc::clone(session);
    let spawned = thread::Builder::new()
        .name("auto-handoff".to_owned())
        .spawn(move || {
            thread::sleep(AUTO_HANDOFF_DELAY);
            fire(&thread_app, &thread_session, scheduled);
        });
    if let Err(error) = spawned
        && registry.take_auto_handoff(app, session, token)
    {
        registry.fail_auto_handoff(app, session, format!("Zeitgeber nicht gestartet: {error}"));
    }
}

/// Läuft im Thread des Zeitgebers, ohne gehaltene Sperre. Die Marke entscheidet, ob der Countdown
/// noch gilt — beim Ablauf ist er nach der Uhr immer vorbei.
fn fire(app: &AppHandle, session: &Arc<Session>, scheduled: ScheduledHandoff) {
    let registry = app.state::<SessionRegistry>();
    // Ausschalten hat den Countdown schon entfernt.
    if !registry.project_auto_handoff(session.project_id()) {
        return;
    }
    let follow_up: FollowUp = registry.follow_up(session);
    if follow_up.later_started {
        let _ = registry.take_auto_handoff(app, session, scheduled.token);
        return;
    }
    if follow_up.pending_new {
        registry.halt_auto_handoff(app, session, scheduled.token, HandoffHalt::PendingSession);
        return;
    }
    if let Some(percent) = brake::holds(app, false) {
        if !registry.hold_auto_handoff(app, session, scheduled.token) {
            return;
        }
        diagnostics::log(
            "bremse",
            &format!(
                "Folgesession von {} gehalten: Speicher {percent} %",
                session.id
            ),
        );
        if !wait_while_held(app, session, scheduled.token) {
            return;
        }
    }
    if !registry.take_auto_handoff(app, session, scheduled.token) {
        return;
    }
    let created: SessionSummary = match registry.create_in_project(session.project_id()) {
        Ok(created) => created,
        Err(error) => {
            registry.fail_auto_handoff(app, session, format!("Session nicht angelegt: {error}"));
            return;
        }
    };
    if let Some(model) = scheduled.line.model
        && model != created.model
        && let Err(error) = registry.set_model(app, &created.id, model)
    {
        registry.fail_auto_handoff(app, session, format!("Modell nicht umgestellt: {error}"));
        return;
    }
    if let Err(error) = registry.send(app, &created.id, &scheduled.line.text, &[], &[]) {
        registry.fail_auto_handoff(app, session, format!("Nicht gesendet: {error}"));
        return;
    }
    registry.set_auto_chain(&created.id, scheduled.chain + 1);
    let event = HandoffStartedEvent {
        from_session_id: session.id.clone(),
        to_session_id: created.id.clone(),
    };
    if let Err(error) = app.emit(HANDOFF_STARTED_EVENT, event) {
        session.log_line(format!("Automatischer Start nicht gemeldet: {error}"));
    }
}

/// Wartet, solange die Speicherbremse den Start hält. `true`: weiter mit dem Start; `false`: der
/// Halt ist eingelöst oder entwertet, nichts startet.
fn wait_while_held(app: &AppHandle, session: &Arc<Session>, token: u64) -> bool {
    let registry = app.state::<SessionRegistry>();
    let held_since: Instant = Instant::now();
    loop {
        thread::sleep(HOLD_POLL);
        if !registry.holds_auto_handoff(session, token) {
            return false;
        }
        if !registry.project_auto_handoff(session.project_id()) {
            let _ = registry.take_auto_handoff(app, session, token);
            return false;
        }
        let follow_up: FollowUp = registry.follow_up(session);
        if follow_up.later_started {
            let _ = registry.take_auto_handoff(app, session, token);
            return false;
        }
        if follow_up.pending_new {
            registry.halt_auto_handoff(app, session, token, HandoffHalt::PendingSession);
            return false;
        }
        if brake::holds(app, true).is_none() {
            diagnostics::log(
                "bremse",
                &format!(
                    "Folgesession von {} gestartet nach {} s",
                    session.id,
                    held_since.elapsed().as_secs()
                ),
            );
            return true;
        }
    }
}
