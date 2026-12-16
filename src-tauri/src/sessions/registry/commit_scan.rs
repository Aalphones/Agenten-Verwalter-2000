//! Commits einer Session finden und speichern (ADR 014).
use std::slice;
use std::sync::Arc;
use std::thread;

use tauri::{AppHandle, Emitter};

use super::{CHANGES_CHANGED_EVENT, Session};
use crate::changes::attribution::Ownership;
use crate::changes::model::ChangesChangedEvent;
use crate::changes::{ChangesInput, scan};
use crate::db::{session_commits, session_files};
use crate::worktrees;

/// Sucht in einem eigenen Thread die Commits der Zeitfenster, speichert sie und meldet neu
/// zugeordnete an die Oberfläche.
pub(super) fn schedule(app: AppHandle, session: Arc<Session>, windows: Vec<(f64, f64)>) {
    // Startet der Thread nicht, fehlen diese Commits in den Changes — kein Fehler für den Nutzer.
    let _ = thread::Builder::new()
        .name("commit-scan".to_owned())
        .spawn(move || {
            let commits = find_commits(&session, &windows);
            if !commits.is_empty() {
                save_commits(&app, &session, &commits);
            }
        });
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
