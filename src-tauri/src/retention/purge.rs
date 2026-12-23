//! Vollständiges Löschen eines Vorhabens: erst die Dateien, dann die Zeilen (ADR 078). Alles ist
//! unumkehrbar; jede Prüfung hier entscheidet im Zweifel gegen das Löschen.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use super::model::RetentionPreview;
use super::trim::is_link;
use super::{MS_PER_DAY, now_ms};
use crate::agents::claude::locate;
use crate::codex;
use crate::db::Database;
use crate::db::implementations as implementation_rows;
use crate::db::projects as project_rows;
use crate::db::runs as run_rows;
use crate::db::sessions::{self as session_rows, SessionPaths};
use crate::db::{consumption as consumption_rows, own_runs};
use crate::error::CommandError;
use crate::filesystem::workspace::{WORKSPACES_DIR, data_dir};
use crate::filesystem::{is_plain_id, remove_path};
use crate::mcp_access::{self, McpAccess};
use crate::notes;
use crate::report;
use crate::sessions::registry::SessionRegistry;
use crate::standalone;

/// Letzter Pfadteil des Scratchpads, das die Kommandozeile unter Temp anlegt:
/// `…\<Session-ID>\scratchpad`.
const CLI_SCRATCHPAD_NAME: &str = "scratchpad";

/// Was die Datenbank über die Dateien eines Vorhabens weiß. Muss gelesen sein, bevor die Zeilen
/// gelöscht werden — danach findet die Dateien niemand mehr.
#[derive(Debug, Clone)]
pub struct ProjectFiles {
    pub project_id: String,
    pub sessions: Vec<SessionPaths>,
    pub implementation_ids: Vec<String>,
}

impl ProjectFiles {
    pub fn gather(connection: &Connection, project_id: &str) -> Result<ProjectFiles, CommandError> {
        Ok(ProjectFiles {
            project_id: project_id.to_owned(),
            sessions: session_rows::load_session_paths(connection, project_id)?,
            implementation_ids: implementation_rows::ids_of_project(connection, project_id)?,
        })
    }

    /// Die Arbeitsordner der Sessions, jeder einmal (in der Regel teilen alle denselben).
    fn workspaces(&self, data_dir: &Path) -> Vec<PathBuf> {
        let mut workspaces: Vec<PathBuf> = Vec::new();
        for session in &self.sessions {
            let workspace = match &session.workspace_dir {
                Some(dir) => PathBuf::from(dir),
                // Sessions ohne gespeicherten Ordner (vor Meilenstein 3) liegen unter der vollen ID.
                None if is_plain_id(&session.id) => data_dir.join(WORKSPACES_DIR).join(&session.id),
                None => continue,
            };
            if !workspaces.contains(&workspace) {
                workspaces.push(workspace);
            }
        }
        workspaces
    }
}

/// Der Zeitpunkt, vor dem ein Vorhaben archiviert sein muss, um bei einer Frist von `days` Tagen
/// fällig zu sein.
pub fn cutoff_of(days: u32) -> f64 {
    now_ms() - f64::from(days) * MS_PER_DAY
}

/// Was der nächste Lauf bei einer Frist von `days` Tagen träfe; ändert nichts.
pub fn preview(database: &Database, days: u32) -> Result<RetentionPreview, CommandError> {
    let cutoff = cutoff_of(days);
    let (projects, sessions) =
        database.with(|connection| project_rows::count_archived_before(connection, cutoff))?;
    Ok(RetentionPreview { projects, sessions })
}

/// Löscht jedes Vorhaben, das länger als `days` Tage archiviert ist; Rückgabe ist die Zahl der
/// vollständig gelöschten. Je Vorhaben geht eine Zeile ins Protokoll.
pub fn purge_due(app: &AppHandle, database: &Database, days: u32) -> u32 {
    let cutoff = cutoff_of(days);
    let loaded = data_dir(app).and_then(|data_dir: PathBuf| {
        let due = database.with(|connection| project_rows::archived_before(connection, cutoff))?;
        Ok((data_dir, due))
    });
    let (data_dir, due) = match loaded {
        Ok(loaded) => loaded,
        Err(error) => {
            eprintln!("Aufbewahrung: Löschen nach Frist abgebrochen: {error}");
            return 0;
        }
    };
    let mut purged = 0;
    for (project_id, name) in due {
        match purge_project(app, database, &data_dir, &project_id, cutoff) {
            Ok(()) => {
                purged += 1;
                eprintln!("Aufbewahrung: Vorhaben {name} gelöscht");
            }
            Err(reason) => eprintln!("Aufbewahrung: Vorhaben {name} nicht gelöscht: {reason}"),
        }
    }
    purged
}

/// Die Sperre gegen das Wiederherstellen hält über alle Schritte: nach der erneuten Prüfung kann
/// das Vorhaben nicht mehr zurückgeholt werden.
fn purge_project(
    app: &AppHandle,
    database: &Database,
    data_dir: &Path,
    project_id: &str,
    cutoff: f64,
) -> Result<(), String> {
    let registry = app.state::<SessionRegistry>();
    let _gate = registry.lock_archive_gate();
    let is_due = database
        .with(|connection| project_rows::is_archived_before(connection, project_id, cutoff))
        .map_err(|error: CommandError| error.to_string())?;
    if !is_due {
        return Err("nicht mehr archiviert oder nicht fällig".to_owned());
    }
    let files = database
        .with(|connection| ProjectFiles::gather(connection, project_id))
        .map_err(|error: CommandError| error.to_string())?;
    check_workspaces(database, data_dir, &files)?;
    if !purge_files(app, data_dir, &files) {
        return Err(
            "der Workspace ließ sich nicht löschen, der nächste Lauf versucht es erneut".to_owned(),
        );
    }
    let is_deleted =
        delete_rows(database, project_id).map_err(|error: CommandError| error.to_string())?;
    if !is_deleted {
        return Err("nicht mehr archiviert".to_owned());
    }
    Ok(())
}

/// Die Schutzprüfungen vor jedem Löschen; `Err` nennt den Grund, dann wird nichts angefasst.
pub fn check_workspaces(
    database: &Database,
    data_dir: &Path,
    files: &ProjectFiles,
) -> Result<(), String> {
    for session in &files.sessions {
        let Some(dir) = &session.workspace_dir else {
            continue;
        };
        let is_shared = database
            .with(|connection| {
                session_rows::is_workspace_used_elsewhere(connection, &files.project_id, dir)
            })
            .map_err(|error: CommandError| error.to_string())?;
        if is_shared {
            return Err(format!("ein anderes Vorhaben nutzt den Workspace {dir}"));
        }
    }
    let root = data_dir.join(WORKSPACES_DIR);
    files
        .workspaces(data_dir)
        .iter()
        .try_for_each(|workspace: &PathBuf| check_workspace(&root, workspace))
}

/// Ein Workspace darf weg, wenn er selbst (keine Verknüpfung) direkt in `root` liegt und keinen
/// alten App-Worktree enthält. Fehlt er schon, gibt es nur den Ort zu prüfen.
fn check_workspace(root: &Path, workspace: &Path) -> Result<(), String> {
    let shown = workspace.display();
    let outside = || {
        format!(
            "Workspace liegt nicht direkt in {}: {shown}",
            root.display()
        )
    };
    let unreadable = |error: io::Error| format!("Workspace nicht prüfbar: {shown}: {error}");
    let metadata = match fs::symlink_metadata(workspace) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if workspace.parent() == Some(root) && workspace.file_name().is_some() {
                return Ok(());
            }
            return Err(outside());
        }
        Err(error) => return Err(unreadable(error)),
    };
    if is_link(&metadata) || !metadata.is_dir() {
        return Err(format!("Workspace ist kein gewöhnlicher Ordner: {shown}"));
    }
    let resolved = fs::canonicalize(workspace).map_err(unreadable)?;
    let resolved_root = fs::canonicalize(root).map_err(unreadable)?;
    if resolved.parent() != Some(resolved_root.as_path()) {
        return Err(outside());
    }
    // Ein Unterordner mit `.git` ist ein App-Worktree mit nicht gesichertem Code.
    for entry in fs::read_dir(workspace).map_err(unreadable)? {
        let entry = entry.map_err(unreadable)?;
        if entry.file_name().to_string_lossy().starts_with('.') || !entry.path().is_dir() {
            continue;
        }
        if entry.path().join(".git").try_exists().map_err(unreadable)? {
            return Err(format!(
                "im Workspace liegt ein Git-Arbeitsbaum: {}",
                entry.path().display()
            ));
        }
    }
    Ok(())
}

/// Löscht alle Dateien des Vorhabens; die Prüfungen aus `check_workspaces` müssen bestanden sein.
/// Jeder Schritt steht für sich. `false`: ein Workspace ist noch da.
pub fn purge_files(app: &AppHandle, data_dir: &Path, files: &ProjectFiles) -> bool {
    let workspaces = files.workspaces(data_dir);
    for workspace in &workspaces {
        remove_path(workspace);
    }
    for path in outside_paths(data_dir, files) {
        remove_path(&path);
    }
    let access = app.try_state::<Arc<McpAccess>>();
    for session in files
        .sessions
        .iter()
        .filter(|session| is_plain_id(&session.id))
    {
        if let Some(access) = &access {
            access.forget(&session.id);
        }
        locate::remove_transcript(&session.id);
    }
    workspaces.iter().all(|workspace: &PathBuf| {
        matches!(
            fs::symlink_metadata(workspace),
            Err(error) if error.kind() == io::ErrorKind::NotFound
        )
    })
}

/// Was außerhalb der Workspaces zum Vorhaben gehört, ohne die Transkripte der Kommandozeile
/// (`locate`); auch Pfade, die es nicht gibt.
fn outside_paths(data_dir: &Path, files: &ProjectFiles) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    if let Ok(note) = notes::path_of(data_dir, &files.project_id) {
        paths.push(note);
    }
    paths.extend(
        files
            .implementation_ids
            .iter()
            .filter(|id: &&String| is_plain_id(id))
            .map(|id: &String| report::report_dir_in(data_dir, id)),
    );
    for session in files
        .sessions
        .iter()
        .filter(|session| is_plain_id(&session.id))
    {
        paths.push(mcp_access::session_config_path(data_dir, &session.id));
        paths.extend(codex::thread_file(&session.id));
        paths.extend(crate::gemini::session_file(&session.id));
        paths.extend(standalone::transcript_path(&session.id));
        paths.extend(
            session
                .cli_scratchpad_dir
                .as_deref()
                .and_then(|dir: &str| cli_session_folder(&session.id, Path::new(dir))),
        );
    }
    paths
}

/// Der Temp-Ordner der Session, wenn `scratchpad` wirklich `…\<Session-ID>\scratchpad` ist; sonst
/// `None`, und es wird nichts gelöscht.
fn cli_session_folder(session_id: &str, scratchpad: &Path) -> Option<PathBuf> {
    if !scratchpad.is_absolute() || scratchpad.file_name()? != CLI_SCRATCHPAD_NAME {
        return None;
    }
    let folder = scratchpad.parent()?;
    (folder.file_name()? == session_id).then(|| folder.to_path_buf())
}

/// Alles Vorhandene, das `purge_files` für dieses Vorhaben löschen würde, in dessen Reihenfolge
/// (für das Prüfprogramm).
pub fn planned_paths(data_dir: &Path, files: &ProjectFiles) -> Vec<PathBuf> {
    let mut paths = files.workspaces(data_dir);
    paths.extend(outside_paths(data_dir, files));
    for session in &files.sessions {
        paths.extend(locate::transcript_paths(&session.id));
    }
    paths.retain(|path: &PathBuf| fs::symlink_metadata(path).is_ok());
    paths
}

/// Löscht die Zeilen des Vorhabens in einer Transaktion. `false`: es ist nicht (mehr) archiviert,
/// dann ändert sich nichts.
pub fn delete_rows(database: &Database, project_id: &str) -> Result<bool, CommandError> {
    database.with(|connection| {
        let transaction = connection.transaction()?;
        for session in session_rows::load_for_project(&transaction, project_id)? {
            own_runs::delete_for_session(&transaction, &session.id)?;
            consumption_rows::delete_for_session(&transaction, &session.id)?;
        }
        own_runs::delete_for_project(&transaction, project_id)?;
        session_rows::delete_for_project(&transaction, project_id)?;
        run_rows::delete_for_project(&transaction, project_id)?;
        if !project_rows::delete_archived(&transaction, project_id)? {
            // Ohne `commit` verwirft die Transaktion auch die beiden Löschungen davor.
            return Ok(false);
        }
        transaction.commit()?;
        Ok(true)
    })
}
