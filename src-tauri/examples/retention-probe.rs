//! Prüft die Aufbewahrung ohne App und ohne Datenbank (ADR 078). Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example retention-probe -- trim <Ordner>`.
//! `trim` dünnt `<Ordner>\.scratchpad` aus wie die App beim Archivieren und druckt
//! `gelöscht <n> Dateien · <bytes> Bytes`. Das löscht wirklich: nur gegen einen Probe-Ordner.
//! Ein Ordner direkt unter `.verwalter\workspaces` (ein echter Workspace) wird abgelehnt.
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use verwalter_lib::filesystem::workspace::{DATA_DIR_NAME, WORKSPACES_DIR};
use verwalter_lib::retention::model::TrimStats;
use verwalter_lib::retention::trim::trim_scratchpad;

const USAGE: &str = "Aufruf: retention-probe trim <Ordner>";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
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

fn run(args: &[String]) -> Result<String, String> {
    let [command, folder] = args else {
        return Err(USAGE.to_owned());
    };
    if command != "trim" {
        return Err(USAGE.to_owned());
    }
    let resolved = fs::canonicalize(folder).map_err(|error| format!("{folder}: {error}"))?;
    if is_real_workspace(&resolved) {
        return Err("Abgelehnt: das ist ein echter Workspace.".to_owned());
    }
    let TrimStats { files, bytes } = trim_scratchpad(&resolved);
    Ok(format!("gelöscht {files} Dateien · {bytes} Bytes"))
}

fn is_real_workspace(folder: &Path) -> bool {
    let is_named = |ancestor: Option<&Path>, expected: &str| {
        ancestor
            .and_then(Path::file_name)
            .is_some_and(|name| name.eq_ignore_ascii_case(expected))
    };
    let mut parents = folder.ancestors().skip(1);
    is_named(parents.next(), WORKSPACES_DIR) && is_named(parents.next(), DATA_DIR_NAME)
}
