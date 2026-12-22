//! Prüft das Diagnose-Protokoll ohne Fenster und ohne den echten Datenordner. Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example diagnostics-probe -- <leerer Ordner>`.
//! Druckt je Prüfung `OK` oder `FEHLT`; Exit 1, wenn eine fehlt.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use regex::Regex;
use verwalter_lib::db::Database;
use verwalter_lib::diagnostics;

const TOTAL: usize = 4;
const LINE_BYTES: usize = 1000;

fn main() -> ExitCode {
    let Some(folder) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("Aufruf: diagnostics-probe <leerer Ordner>");
        return ExitCode::from(2);
    };
    if fs::create_dir_all(&folder).is_err() {
        eprintln!("Ordner nicht anlegbar");
        return ExitCode::from(2);
    }
    let Ok(database) = Database::open(&folder.join("probe.db")) else {
        eprintln!("Datenbank nicht angelegt");
        return ExitCode::from(2);
    };
    diagnostics::init(&folder, true);
    let logs = diagnostics::logs_dir(&folder);
    let main_log = logs.join("verwalter.log");

    let mut results: Vec<(usize, &str, bool)> = Vec::new();

    diagnostics::log("start", "Probe mit\nZeilenumbruch");
    let format = Regex::new(
        r"^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.\d{3} \[start\] Probe mit Zeilenumbruch$",
    )
    .expect("feste Regel");
    let formatted = read(&main_log)
        .lines()
        .any(|line: &str| format.is_match(line));
    results.push((1, "Zeilenformat", formatted));

    let _ = database.with(|_connection| {
        std::thread::sleep(Duration::from_millis(600));
        Ok(())
    });
    let slow_db = read(&main_log)
        .lines()
        .any(|line: &str| line.contains("[db] gewartet") && line.contains("diagnostics-probe.rs"));
    results.push((3, "Datenbank-Sperre mit Fundstelle", slow_db));

    eprintln!("probe-fehlerausgabe");
    let redirected = read(&logs.join("stderr.log")).contains("probe-fehlerausgabe");
    results.push((4, "Fehlerausgabe in stderr.log", redirected));

    let rotation = check_rotation(&logs);
    results.push((2, "Rotation", rotation));

    results.sort_by_key(|(index, _, _)| *index);
    let mut failed = false;
    for (index, name, ok) in &results {
        println!(
            "[{index}/{TOTAL}] {name}: {}",
            if *ok { "OK" } else { "FEHLT" }
        );
        failed |= !ok;
    }
    if failed {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Über 5 MiB entsteht `verwalter.1.log`, über 15 MiB zusätzlich `.2.log` und nie eine vierte Datei.
fn check_rotation(logs: &Path) -> bool {
    let filler = "x".repeat(LINE_BYTES);
    write_mebibytes(&filler, 6);
    let after_first = logs.join("verwalter.log").exists() && logs.join("verwalter.1.log").exists();
    write_mebibytes(&filler, 10);
    let after_second =
        logs.join("verwalter.2.log").exists() && !logs.join("verwalter.3.log").exists();
    after_first && after_second
}

fn write_mebibytes(filler: &str, mebibytes: usize) {
    for _ in 0..(mebibytes * 1024 * 1024 / (LINE_BYTES + 40)) {
        diagnostics::log("db", filler);
    }
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}
