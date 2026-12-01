//! Zeigt, welche Zeilen der Codex-Übersetzer zu einem gescheiterten Turn schreibt (ADR 063, 079).
//! Aufruf: `cargo run --manifest-path src-tauri/Cargo.toml --example codex-limit-probe --
//! <JSON-Datei mit turn/completed> [<JSON-Datei mit account/rateLimits/updated>]`. Jede Datei hält
//! die ganze Benachrichtigung oder nur ihre `params`. Die Fehlerzeile steht ohne Session-ID und
//! Modell einer echten Session. Kein Zugriff auf Datenbank oder Netz.
use std::env;
use std::fs;
use std::process::ExitCode;

use serde_json::Value;
use verwalter_lib::codex::limits::{self, LimitWindows};
use verwalter_lib::standalone::output;

const USAGE: &str = "Aufruf: codex-limit-probe <turn-completed.json> [<rate-limits-updated.json>]";
const PLACEHOLDER: &str = "probe";
const NO_MESSAGE: &str = "(ohne Meldung)";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let (turn_path, windows_path) = match arguments.as_slice() {
        [turn_path] => (turn_path, None),
        [turn_path, windows_path] => (turn_path, Some(windows_path)),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match lines(turn_path, windows_path) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("FEHLER {error}");
            ExitCode::from(1)
        }
    }
}

fn lines(turn_path: &str, windows_path: Option<&String>) -> Result<Vec<Value>, String> {
    let mut windows = LimitWindows::default();
    if let Some(path) = windows_path {
        windows.update(&params(path)?);
    }
    let completed = params(turn_path)?;
    let turn = completed
        .get("turn")
        .ok_or_else(|| format!("{turn_path}: ohne turn"))?;
    if turn.get("status").and_then(Value::as_str) != Some("failed") {
        return Err(format!("{turn_path}: turn.status ist nicht failed"));
    }
    let message = turn
        .pointer("/error/message")
        .and_then(Value::as_str)
        .unwrap_or(NO_MESSAGE)
        .to_owned();
    let failure = limits::failure(turn, message, &windows);
    let mut error_line = output::result_error(PLACEHOLDER, &failure.text, PLACEHOLDER, 0);
    // Wie der Übersetzer ohne bekanntes Kontextfenster.
    if let Some(fields) = error_line.as_object_mut() {
        fields.remove("modelUsage");
    }
    Ok(failure.limit_line.into_iter().chain([error_line]).collect())
}

fn params(path: &str) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let mut value: Value =
        serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))?;
    match value.get_mut("params") {
        Some(params) => Ok(params.take()),
        None => Ok(value),
    }
}
