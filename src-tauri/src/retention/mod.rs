//! Aufbewahrung archivierter Vorhaben (ADR 078): Ausdünnen beim Archivieren und im täglichen Lauf.
pub mod model;
pub mod trim;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

use crate::db::Database;
use crate::db::projects as project_rows;
use crate::db::sessions::{self as session_rows, SessionRow};
use crate::error::CommandError;
use crate::filesystem::workspace::{WORKSPACES_DIR, data_dir};
use crate::sessions::registry::{CLEANUP_MARGIN, KILL_GRACE, SessionRegistry};
use crate::settings;

/// Abstand zwischen App-Start und erstem Lauf: Zeit, eine falsche Einstellung zu korrigieren.
const FIRST_RUN_DELAY: Duration = Duration::from_secs(10 * 60);
const RUN_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// Startet den täglichen Lauf. Er beginnt nie sofort.
pub fn start(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name("retention".to_owned())
        .spawn(move || {
            thread::sleep(FIRST_RUN_DELAY);
            loop {
                run_once(&app);
                thread::sleep(RUN_INTERVAL);
            }
        });
    if let Err(error) = spawned {
        eprintln!("Aufbewahrung nicht gestartet: {error}");
    }
}

/// Ein Lauf: holt bei eingeschaltetem Ausdünnen jedes noch nicht ausgedünnte archivierte Vorhaben
/// nach. Fehler gehen ins Protokoll.
pub fn run_once(app: &AppHandle) {
    if let Err(error) = trim_untrimmed(app) {
        eprintln!("Aufbewahrung abgebrochen: {error}");
    }
}

/// Dünnt das gerade archivierte Vorhaben aus, sobald seine Agenten sicher beendet sind: Windows
/// verweigert das Löschen von Dateien, die ein laufender Prozess offen hält. Startet der Thread
/// nicht, holt es der tägliche Lauf nach.
pub fn trim_after_archive(app: AppHandle, project_id: String, workspace: PathBuf) {
    let spawned = thread::Builder::new()
        .name("retention-trim".to_owned())
        .spawn(move || {
            thread::sleep(KILL_GRACE + CLEANUP_MARGIN);
            if let Err(error) = trim_project(&app, &project_id, &workspace) {
                eprintln!("Vorhaben {project_id} nicht ausgedünnt: {error}");
            }
        });
    if let Err(error) = spawned {
        eprintln!("Ausdünnen nicht gestartet: {error}");
    }
}

fn trim_untrimmed(app: &AppHandle) -> Result<(), CommandError> {
    let database = app.state::<Arc<Database>>();
    if !settings::load(&database)?.archive_trim {
        return Ok(());
    }
    let project_ids = database.with(|connection| project_rows::untrimmed_archived(connection))?;
    for project_id in project_ids {
        let outcome =
            workspace_of(app, &database, &project_id).and_then(|workspace: Option<PathBuf>| {
                match workspace {
                    Some(workspace) => trim_project(app, &project_id, &workspace),
                    None => Ok(()),
                }
            });
        if let Err(error) = outcome {
            eprintln!("Vorhaben {project_id} nicht ausgedünnt: {error}");
        }
    }
    Ok(())
}

/// Alle Sessions eines Vorhabens teilen den Workspace; die erste nennt ihn. Ohne Session gibt es
/// keinen. Legt nichts an.
fn workspace_of(
    app: &AppHandle,
    database: &Database,
    project_id: &str,
) -> Result<Option<PathBuf>, CommandError> {
    let sessions: Vec<SessionRow> =
        database.with(|connection| session_rows::load_for_project(connection, project_id))?;
    let Some(first) = sessions.first() else {
        return Ok(None);
    };
    match &first.workspace_dir {
        Some(dir) => Ok(Some(PathBuf::from(dir))),
        // Sessions ohne gespeicherten Ordner (vor Meilenstein 3) liegen unter der vollen ID.
        None => Ok(Some(data_dir(app)?.join(WORKSPACES_DIR).join(&first.id))),
    }
}

/// Die Sperre gegen das Wiederherstellen hält über Prüfung, Löschen und Merken: ein inzwischen
/// zurückgeholtes Vorhaben wird nicht angefasst und bekommt kein `trimmed_at`.
fn trim_project(app: &AppHandle, project_id: &str, workspace: &Path) -> Result<(), CommandError> {
    let registry = app.state::<SessionRegistry>();
    let _gate = registry.lock_archive_gate();
    let database = app.state::<Arc<Database>>();
    if !database.with(|connection| project_rows::is_archived(connection, project_id))? {
        return Ok(());
    }
    trim::trim_scratchpad(workspace);
    database.with(|connection| project_rows::set_trimmed(connection, project_id, now_ms()))
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed: Duration| elapsed.as_secs_f64() * 1000.0)
}
