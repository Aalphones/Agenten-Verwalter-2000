//! Aufbewahrung archivierter Vorhaben (ADR 078): Ausdünnen beim Archivieren, im täglichen Lauf
//! dazu das Löschen nach der Frist, beim App-Start das Verdichten der Datenbank.
pub mod model;
pub mod purge;
pub mod trim;

use std::env;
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
use crate::worktrees::{self, SessionRepository};
use purge::ProjectFiles;

/// Abstand zwischen App-Start und erstem Lauf: Zeit, eine falsche Einstellung zu korrigieren.
const FIRST_RUN_DELAY: Duration = Duration::from_secs(10 * 60);
const RUN_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const MS_PER_DAY: f64 = 24.0 * 60.0 * 60.0 * 1000.0;
/// Nur im Debug-Bau: verschiebt „jetzt“ um so viele ganze Tage in die Zukunft (Probe der Frist).
const NOW_OFFSET_VARIABLE: &str = "VERWALTER_RETENTION_NOW_OFFSET_DAYS";
/// Verdichtet wird erst, wenn mindestens ein Fünftel der Datei und diese Menge frei sind.
const COMPACT_FREE_SHARE_DIVISOR: i64 = 5;
const COMPACT_MIN_FREE_BYTES: i64 = 50 * 1024 * 1024;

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
/// nach und löscht bei eingeschaltetem Löschen die über der Frist. Fehler gehen ins Protokoll;
/// ein Schritt, der scheitert, hält den anderen nicht auf.
pub fn run_once(app: &AppHandle) {
    if let Err(error) = trim_untrimmed(app) {
        eprintln!("Ausdünnen abgebrochen: {error}");
    }
    let database = app.state::<Arc<Database>>();
    match settings::load(&database) {
        Ok(settings) if settings.archive_purge => {
            purge::purge_due(app, &database, settings.archive_purge_days);
        }
        Ok(_) => {}
        // Ohne lesbare Einstellung wird nichts gelöscht.
        Err(error) => eprintln!("Löschen nach Frist abgebrochen: {error}"),
    }
}

/// Räumt nach dem Löschen der letzten Session eines Vorhabens von Hand auf: erst die sauberen
/// App-Worktrees, dann alle Dateien des Vorhabens, mit denselben Schutzprüfungen wie beim Löschen
/// nach der Frist und unabhängig von beiden Schaltern. Wartet wie `trim_after_archive`, bis der
/// Agent beendet ist. Startet der Thread nicht, bleiben die Dateien liegen.
pub fn purge_after_delete(
    app: AppHandle,
    files: ProjectFiles,
    workspace: PathBuf,
    repositories: Vec<SessionRepository>,
) {
    let spawned = thread::Builder::new()
        .name("retention-delete".to_owned())
        .spawn(move || {
            thread::sleep(KILL_GRACE + CLEANUP_MARGIN);
            // Nacheinander: ein sauberer Worktree muss weg sein, bevor die Prüfung ihn sieht.
            if !repositories.is_empty() {
                worktrees::remove_clean(&workspace, &repositories);
            }
            let database = app.state::<Arc<Database>>();
            let checked = data_dir(&app)
                .map_err(|error: CommandError| error.to_string())
                .and_then(|data_dir: PathBuf| {
                    purge::check_workspaces(&database, &data_dir, &files)?;
                    Ok(data_dir)
                });
            match checked {
                Ok(data_dir) => {
                    purge::purge_files(&app, &data_dir, &files);
                }
                Err(reason) => eprintln!(
                    "Dateien des gelöschten Vorhabens {} bleiben: {reason}",
                    files.project_id
                ),
            }
        });
    if let Err(error) = spawned {
        eprintln!("Dateien des gelöschten Vorhabens nicht aufgeräumt: {error}");
    }
}

/// Verkleinert die Datenbankdatei, wenn „Löschen nach Frist“ an ist und sich das lohnt. Dauert bei
/// einigen hundert MB rund zehn Sekunden und gehört deshalb nur an den App-Start. Ein Fehler geht
/// ins Protokoll.
pub fn compact_if_worthwhile(database: &Database) {
    if let Err(error) = compact(database) {
        eprintln!("Datenbank nicht verdichtet: {error}");
    }
}

fn compact(database: &Database) -> Result<(), CommandError> {
    if !settings::load(database)?.archive_purge {
        return Ok(());
    }
    database.with(|connection| {
        let pragma = |name: &str| -> rusqlite::Result<i64> {
            connection.pragma_query_value(None, name, |row| row.get(0))
        };
        let free_pages = pragma("freelist_count")?;
        let is_worthwhile = free_pages * COMPACT_FREE_SHARE_DIVISOR >= pragma("page_count")?
            && free_pages * pragma("page_size")? >= COMPACT_MIN_FREE_BYTES;
        if is_worthwhile {
            // Im WAL-Modus schrumpft die Datei erst mit dem Checkpoint; `TRUNCATE` leert dabei
            // auch das auf Datenbankgröße gewachsene WAL.
            connection.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
            eprintln!("Aufbewahrung: Datenbank verdichtet");
        }
        Ok(())
    })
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
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed: Duration| elapsed.as_secs_f64() * 1000.0);
    now + f64::from(now_offset_days()) * MS_PER_DAY
}

/// 0 im Release-Bau, ohne die Variable und bei einem Wert, der keine ganze Zahl ab 0 ist.
fn now_offset_days() -> u32 {
    if !cfg!(debug_assertions) {
        return 0;
    }
    env::var(NOW_OFFSET_VARIABLE)
        .ok()
        .and_then(|value: String| value.trim().parse().ok())
        .unwrap_or(0)
}
