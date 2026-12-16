//! Commits einer Session finden und speichern (ADR 014).
//!
//! Die Zeitfenster liegen in `pending_commit_scans`, bis eine Suche ohne Startfehler von Git
//! durchlief; gescheiterte Suchen laufen nach 30 s und 300 s erneut und beim nächsten App-Start
//! (ADR 097).
use std::collections::BTreeMap;
use std::slice;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use super::{CHANGES_CHANGED_EVENT, Session, now_ms};
use crate::changes::attribution::Ownership;
use crate::changes::model::ChangesChangedEvent;
use crate::changes::{ChangesInput, scan};
use crate::db::pending_commit_scans::{self, PendingCommitScan};
use crate::db::{session_commits, session_files};
use crate::git;
use crate::worktrees;

const THREAD_NAME: &str = "commit-scan";
/// Pausen vor dem zweiten und dritten Durchlauf, wenn Git im vorigen nicht starten konnte.
const RETRY_DELAYS: [Duration; 2] = [Duration::from_secs(30), Duration::from_secs(300)];
/// Gespeicherte Zeitfenster, die älter sind, verfallen beim App-Start.
pub(super) const MAX_PENDING_AGE_MS: f64 = 7.0 * 24.0 * 60.0 * 60.0 * 1000.0;

/// Sessions mit laufender Suche; `true` = während des Laufs kamen Fenster dazu. `BTreeMap`, weil
/// `HashMap::new` in einem `static` nicht erlaubt ist. Blatt-Sperre: unter ihr wird nichts anderes
/// gesperrt.
static RUNNING: Mutex<BTreeMap<String, bool>> = Mutex::new(BTreeMap::new());

/// Speichert die Zeitfenster und startet die Suche der Session.
pub(super) fn schedule(app: AppHandle, session: Arc<Session>, windows: Vec<(f64, f64)>) {
    let stored = session.database.with(|connection| {
        pending_commit_scans::insert_all(connection, &session.id, &windows, now_ms())
    });
    if let Err(error) = stored {
        session.log_line(format!(
            "Zeitfenster der Commit-Suche nicht gespeichert: {error}"
        ));
        spawn_once(app, session, windows);
        return;
    }
    start(app, session);
}

/// Ohne gespeicherte Fenster: einmal suchen wie vor ADR 097.
fn spawn_once(app: AppHandle, session: Arc<Session>, windows: Vec<(f64, f64)>) {
    // Startet der Thread nicht, fehlen diese Commits in den Changes — kein Fehler für den Nutzer.
    let _ = thread::Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || {
            let commits = find_commits(&session, &windows);
            if !commits.is_empty() {
                save_commits(&app, &session, &commits);
            }
        });
}

/// Sucht in einem eigenen Thread über alle gespeicherten Fenster der Session. Läuft für die Session
/// schon eine Suche, folgt ihr genau ein weiterer Durchlauf.
pub(super) fn start(app: AppHandle, session: Arc<Session>) {
    {
        let mut running = lock_running();
        if let Some(has_more) = running.get_mut(&session.id) {
            *has_more = true;
            return;
        }
        running.insert(session.id.clone(), false);
    }
    let worker = Arc::clone(&session);
    let spawned = thread::Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || run(&app, &worker));
    if let Err(error) = spawned {
        lock_running().remove(&session.id);
        session.log_line(format!("Commit-Suche nicht gestartet: {error}"));
    }
}

/// Durchläufe, bis einer ohne Startfehler gelingt oder die Wiederholungen verbraucht sind — und
/// erneut, solange während eines Laufs Fenster dazukommen.
fn run(app: &AppHandle, session: &Session) {
    let mut retries: usize = 0;
    loop {
        let is_complete = scan_pending(app, session);
        if !is_complete && retries < RETRY_DELAYS.len() {
            thread::sleep(RETRY_DELAYS[retries]);
            retries += 1;
            continue;
        }
        // Ist `is_complete` hier `false`, ist aufgegeben: die Fenster bleiben gespeichert; der
        // nächste Anstoß oder App-Start holt sie nach.
        let mut running = lock_running();
        if running.get(&session.id) == Some(&true) {
            running.insert(session.id.clone(), false);
            retries = 0;
            continue;
        }
        running.remove(&session.id);
        return;
    }
}

/// Ein Durchlauf über alle gespeicherten Fenster der Session; `true`, wenn Git dabei immer starten
/// konnte oder nichts zu tun war.
fn scan_pending(app: &AppHandle, session: &Session) -> bool {
    let loaded = session
        .database
        .with(|connection| pending_commit_scans::load_for(connection, &session.id));
    let pending = match loaded {
        Ok(pending) => pending,
        Err(error) => {
            session.log_line(format!("Ausstehende Commit-Suchen nicht gelesen: {error}"));
            return true;
        }
    };
    if pending.is_empty() {
        return true;
    }
    let windows: Vec<(f64, f64)> = pending
        .iter()
        .map(|scan: &PendingCommitScan| (scan.started_at, scan.ended_at))
        .collect();
    let before = git::start_failures();
    let commits = find_commits(session, &windows);
    if !commits.is_empty() {
        save_commits(app, session, &commits);
    }
    // Auch ein Startfehler eines anderen Threads zählt: lieber einmal zu oft suchen als eine
    // Zuordnung verlieren.
    if git::start_failures() != before {
        return false;
    }
    // Fenster, die während des Durchlaufs dazukamen, haben neue IDs und bleiben für den
    // Folgedurchlauf.
    let ids: Vec<i64> = pending
        .iter()
        .map(|scan: &PendingCommitScan| scan.id)
        .collect();
    let deleted = session
        .database
        .with(|connection| pending_commit_scans::delete(connection, &ids));
    if let Err(error) = deleted {
        session.log_line(format!("Erledigte Commit-Suchen nicht gelöscht: {error}"));
    }
    true
}

fn lock_running() -> MutexGuard<'static, BTreeMap<String, bool>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Die eigenen Commits der Session in den Zeitfenstern, über alle ihre Ordner.
fn find_commits(session: &Session, windows: &[(f64, f64)]) -> Vec<String> {
    let repositories = session.repositories();
    let (ticket_roots, ticket_folders, created_at) = {
        let state = session.lock();
        (
            state.ticket_roots.clone(),
            state.ticket_worktrees.clone(),
            state.created_at,
        )
    };
    // Die Basis der inneren Repositories liegt vor dem Anlegen der Session; eigene Commits
    // liegen immer danach.
    // Auch Arbeitsbäume mit beliebigem Namen und beliebiger Lage: ihre Commits gehören dazu.
    let touched = session
        .database
        .with(|connection| session_files::load_for(connection, slice::from_ref(&session.id)))
        .unwrap_or_default();
    let discovered = worktrees::discover(&repositories, &touched);
    let input = ChangesInput {
        workspace: session.workspace.clone(),
        repositories,
        ticket_roots,
        ticket_folders,
        discovered,
        since_ms: created_at,
        own: Ownership::default(),
    };
    let dirs = scan::session_dirs(&input);
    scan::own_commits(&dirs, windows)
}

/// Speichert die Commits; ist einer davon neu, lädt die Oberfläche Changes und Git-Zustand neu
/// (ADR 097).
fn save_commits(app: &AppHandle, session: &Session, commits: &[String]) {
    let saved = session
        .database
        .with(|connection| session_commits::insert_all(connection, &session.id, commits));
    match saved {
        Ok(0) => {}
        Ok(_) => {
            let event = ChangesChangedEvent {
                project_id: session.project_id().to_owned(),
                session_id: session.id.clone(),
            };
            if let Err(error) = app.emit(CHANGES_CHANGED_EVENT, event) {
                session.log_line(format!("Changes-Ereignis nicht gesendet: {error}"));
            }
        }
        Err(error) => session.log_line(format!("Commits der Session nicht gespeichert: {error}")),
    }
}
