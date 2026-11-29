//! Prüft die Aufbewahrung ohne App (ADR 078). Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example retention-probe -- <Unterbefehl>`.
//!
//! `trim <Ordner>` dünnt `<Ordner>\.scratchpad` aus wie die App beim Archivieren und druckt
//! `gelöscht <n> Dateien · <bytes> Bytes`. Das löscht wirklich: nur gegen einen Probe-Ordner.
//! Ein Ordner direkt unter `.verwalter\workspaces` (ein echter Workspace) wird abgelehnt.
//!
//! `purge <Datenbank-Kopie> <Tage> [--dry]` druckt je Vorhaben, das länger als `<Tage>` archiviert
//! ist, Name, Sessions, die vorhandenen Pfade, die das Löschen träfe, und das Ergebnis der
//! Schutzprüfungen. Ohne `--dry` löscht es die Zeilen in der Kopie. Dateien löscht es nie: die
//! Datei-Schritte der App ruft es nicht auf.
//!
//! `compact <Datenbank-Kopie>` verdichtet die Kopie wie der App-Start (nach deren Einstellungen).
//!
//! `purge` und `compact` lehnen eine Datei direkt in einem Ordner `.verwalter` ab (die echte
//! Datenbank).
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use verwalter_lib::db::Database;
use verwalter_lib::db::projects as project_rows;
use verwalter_lib::filesystem::workspace::{DATA_DIR_NAME, WORKSPACES_DIR};
use verwalter_lib::retention::compact_if_worthwhile;
use verwalter_lib::retention::model::TrimStats;
use verwalter_lib::retention::purge::{self, ProjectFiles};
use verwalter_lib::retention::trim::trim_scratchpad;

const USAGE: &str = "Aufruf: retention-probe trim <Ordner> | purge <Datenbank-Kopie> <Tage> [--dry] \
                     | compact <Datenbank-Kopie>";
const DRY_FLAG: &str = "--dry";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = args.iter().map(String::as_str).collect();
    let outcome = match arguments.as_slice() {
        ["trim", folder] => trim(folder),
        ["purge", database, days] => run_purge(database, days, false),
        ["purge", database, days, DRY_FLAG] => run_purge(database, days, true),
        ["compact", database] => compact(database),
        _ => Err(USAGE.to_owned()),
    };
    match outcome {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn trim(folder: &str) -> Result<String, String> {
    let resolved = fs::canonicalize(folder).map_err(|error| format!("{folder}: {error}"))?;
    if is_real_workspace(&resolved) {
        return Err("Abgelehnt: das ist ein echter Workspace.".to_owned());
    }
    let TrimStats { files, bytes } = trim_scratchpad(&resolved);
    Ok(format!("gelöscht {files} Dateien · {bytes} Bytes"))
}

fn run_purge(database_path: &str, days: &str, is_dry: bool) -> Result<String, String> {
    let days: u32 = days.parse().map_err(|_| USAGE.to_owned())?;
    let database = open_copy(database_path)?;
    let data_dir = data_dir()?;
    let cutoff = purge::cutoff_of(days);
    let due = database
        .with(|connection| project_rows::archived_before(connection, cutoff))
        .map_err(|error| error.to_string())?;
    let mut sessions = 0;
    let mut accepted = 0;
    for (project_id, name) in &due {
        let files = database
            .with(|connection| ProjectFiles::gather(connection, project_id))
            .map_err(|error| error.to_string())?;
        println!("{name} · {project_id} · {} Sessions", files.sessions.len());
        sessions += files.sessions.len();
        for session in &files.sessions {
            println!("  Session {}", session.id);
        }
        for path in purge::planned_paths(&data_dir, &files) {
            println!("  Pfad {}", path.display());
        }
        if let Err(reason) = purge::check_workspaces(&database, &data_dir, &files) {
            println!("  übersprungen: {reason}");
            continue;
        }
        if is_dry {
            println!("  würde gelöscht");
        } else if purge::delete_rows(&database, project_id).map_err(|error| error.to_string())? {
            println!("  Zeilen gelöscht");
        } else {
            println!("  übersprungen: nicht mehr archiviert");
            continue;
        }
        accepted += 1;
    }
    let verb = if is_dry { "löschbar" } else { "gelöscht" };
    Ok(format!(
        "fällig {} Vorhaben · {sessions} Sessions · {verb} {accepted} · übersprungen {}",
        due.len(),
        due.len() - accepted
    ))
}

fn compact(database_path: &str) -> Result<String, String> {
    let database = open_copy(database_path)?;
    let size = || fs::metadata(database_path).map_or(0, |metadata| metadata.len());
    let before = size();
    compact_if_worthwhile(&database);
    Ok(format!("vorher {before} Bytes · nachher {} Bytes", size()))
}

/// Öffnet nur eine vorhandene Datei (`Database::open` legte sonst eine an) und nie die echte.
fn open_copy(path: &str) -> Result<Database, String> {
    let resolved = fs::canonicalize(path).map_err(|error| format!("{path}: {error}"))?;
    if is_named(resolved.parent(), DATA_DIR_NAME) {
        return Err("Abgelehnt: das ist die echte Datenbank.".to_owned());
    }
    Database::open(Path::new(path)).map_err(|error| error.to_string())
}

/// Der echte Datenordner: die Prüfungen und Pfade beziehen sich auf ihn, gelesen wird nur.
fn data_dir() -> Result<PathBuf, String> {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(|home| PathBuf::from(home).join(DATA_DIR_NAME))
        .ok_or_else(|| "Benutzerordner unbekannt".to_owned())
}

fn is_named(folder: Option<&Path>, expected: &str) -> bool {
    folder
        .and_then(Path::file_name)
        .is_some_and(|name| name.eq_ignore_ascii_case(expected))
}

fn is_real_workspace(folder: &Path) -> bool {
    let mut parents = folder.ancestors().skip(1);
    is_named(parents.next(), WORKSPACES_DIR) && is_named(parents.next(), DATA_DIR_NAME)
}
