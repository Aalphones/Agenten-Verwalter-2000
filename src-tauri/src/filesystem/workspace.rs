//! Arbeitsordner der Sessions: die Sicherheitsgrenze, in der ein Agent arbeitet.
//!
//! Der Arbeitsordner einer Session ändert sich nie: Claude legt den Verlauf unter dem
//! Arbeitsordner ab, und `--resume` fände ihn nach einem Wechsel nicht mehr.
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::Command;

use tauri::Manager;

use crate::error::CommandError;
#[cfg(windows)]
use crate::processes::hide_console;

pub const DATA_DIR_NAME: &str = ".verwalter";
pub const WORKSPACES_DIR: &str = "workspaces";
const CLAUDE_DIR_NAME: &str = ".claude";
/// Liegt bewusst außerhalb von `.claude\projects`, damit Claude Codes Aufräumen alter
/// Projektordner das gemeinsame Memory nicht trifft.
const MACHINE_MEMORY_DIR_NAME: &str = "maschinen-memory";
const SHORT_ID_CHARS: usize = 8;

pub fn home_dir(app: &tauri::AppHandle) -> Result<PathBuf, CommandError> {
    app.path()
        .home_dir()
        .map_err(|error| CommandError::Io(error.to_string()))
}

/// `<Benutzerordner>\.verwalter` — hier liegen Datenbank und Session-Arbeitsordner. Legt nichts an.
pub fn data_dir(app: &tauri::AppHandle) -> Result<PathBuf, CommandError> {
    Ok(home_dir(app)?.join(DATA_DIR_NAME))
}

/// Legt den Arbeitsordner einer neuen Session an: `workspaces\<erste 8 Zeichen der ID>`, und
/// wenn den schon eine andere Session belegt, `workspaces\<volle ID>`.
pub fn new_session_workspace(
    app: &tauri::AppHandle,
    session_id: &str,
) -> Result<PathBuf, CommandError> {
    let root = data_dir(app)?.join(WORKSPACES_DIR);
    let short_id: String = session_id.chars().take(SHORT_ID_CHARS).collect();
    let mut workspace = root.join(short_id);
    if workspace.exists() {
        workspace = root.join(session_id);
    }
    fs::create_dir_all(&workspace)?;
    report_machine_memory_link(app, &workspace);
    Ok(workspace)
}

/// Der gespeicherte Arbeitsordner einer Session, bei Bedarf wieder angelegt.
pub fn stored_session_workspace(
    app: &tauri::AppHandle,
    session_id: &str,
    workspace_dir: Option<&str>,
) -> Result<PathBuf, CommandError> {
    let Some(dir) = workspace_dir else {
        return legacy_session_workspace(app, session_id);
    };
    let workspace = PathBuf::from(dir);
    fs::create_dir_all(&workspace)?;
    report_machine_memory_link(app, &workspace);
    Ok(workspace)
}

/// Verknüpft den Arbeitsordner mit dem Maschinen-Memory. Ein Fehler hält den Sessionstart nicht
/// auf: die Session läuft dann nur mit leerem Memory weiter.
fn report_machine_memory_link(app: &tauri::AppHandle, workspace: &Path) {
    let home = match home_dir(app) {
        Ok(home) => home,
        Err(error) => {
            eprintln!("Maschinen-Memory nicht verknüpft: Benutzerordner unbekannt: {error}");
            return;
        }
    };
    if let Err(error) = link_machine_memory(&home, workspace) {
        let link = machine_memory_link_path(&home, workspace);
        eprintln!(
            "Maschinen-Memory nicht verknüpft: {}: {error}",
            link.display()
        );
    }
}

/// Der Ordner, den Claude Code für den Arbeitsordner als Memory liest:
/// `<home>\.claude\projects\<slug>\memory`, `<slug>` = Pfad mit allem außer ASCII-Buchstaben
/// und -Ziffern durch `-` ersetzt.
fn machine_memory_link_path(home: &Path, workspace: &Path) -> PathBuf {
    let slug: String = workspace
        .to_string_lossy()
        .chars()
        .map(|character: char| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect();
    home.join(CLAUDE_DIR_NAME)
        .join("projects")
        .join(slug)
        .join("memory")
}

/// Legt unter dem Memory-Ordner des Arbeitsordners eine Junction (Windows) bzw. einen Symlink
/// auf das Maschinen-Memory an, damit alle Sessions dieses Rechners dieselben Memories laden.
/// Ein schon vorhandener Pfad (Ordner, Junction, Symlink) bleibt unberührt.
pub fn link_machine_memory(home: &Path, workspace: &Path) -> std::io::Result<()> {
    let target = home.join(CLAUDE_DIR_NAME).join(MACHINE_MEMORY_DIR_NAME);
    fs::create_dir_all(&target)?;
    let link = machine_memory_link_path(home, workspace);
    if fs::symlink_metadata(&link).is_ok() {
        return Ok(());
    }
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }
    create_directory_link(&link, &target)
}

#[cfg(windows)]
fn create_directory_link(link: &Path, target: &Path) -> std::io::Result<()> {
    let mut command = Command::new("cmd");
    command
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(link)
        .arg(target);
    hide_console(&mut command);
    let output = command.output()?;
    if output.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&output.stdout);
    let details = String::from_utf8_lossy(&output.stderr);
    Err(std::io::Error::other(format!(
        "mklink /J endete mit {}: {} {}",
        output.status,
        message.trim(),
        details.trim()
    )))
}

#[cfg(not(windows))]
fn create_directory_link(link: &Path, target: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

/// Ordner der Sessions von vor Meilenstein 3: `workspaces\<volle ID>`, bei Bedarf angelegt.
fn legacy_session_workspace(
    app: &tauri::AppHandle,
    session_id: &str,
) -> Result<PathBuf, CommandError> {
    let workspace = data_dir(app)?.join(WORKSPACES_DIR).join(session_id);
    fs::create_dir_all(&workspace)?;
    Ok(workspace)
}
