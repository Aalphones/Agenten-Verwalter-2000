//! Was ein Übersetzer auf der Platte und an seiner Standardeingabe tut: die Datei, in der er sich
//! die Session seines Agenten merkt, das Scratchpad und der Lese-Thread.
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::thread;

use serde_json::Value;

use crate::standalone::{SCRATCHPAD_VARIABLE, fallback_scratchpad, home_dir};

pub(super) const DATA_DIR: &str = ".verwalter";

/// Was der Lese-Thread der Standardeingabe meldet.
pub enum Stdin {
    Line(String),
    Closed,
}

/// `<Benutzerordner>\.verwalter\<agent_dir>\<id>.json`; ohne bekannten Benutzerordner `None`.
pub fn session_file(agent_dir: &str, session_id: &str) -> Option<PathBuf> {
    Some(
        home_dir()?
            .join(DATA_DIR)
            .join(agent_dir)
            .join(format!("{session_id}.json")),
    )
}

pub fn write_session_file(file: &Path, content: &Value) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|error: io::Error| {
            format!("Ordner {} nicht anlegbar: {error}", dir.display())
        })?;
    }
    fs::write(file, content.to_string())
        .map_err(|error: io::Error| format!("{} nicht schreibbar: {error}", file.display()))
}

/// Ein Inhalt, der kein JSON ist, ergibt `Value::Null`: dem Aufrufer fehlt dann sein Feld.
pub fn read_session_file(file: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(file)
        .map_err(|error: io::Error| format!("{} nicht lesbar: {error}", file.display()))?;
    Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
}

/// Der Ordner, den der Verwalter vorgibt, sonst der Ersatz unter `.verwalter\agent`. Steht in der
/// `init`-Zeile; der Agent selbst erfährt ihn aus dem Systemprompt-Zusatz.
pub fn scratchpad(session_id: &str) -> PathBuf {
    env::var_os(SCRATCHPAD_VARIABLE)
        .filter(|value: &OsString| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| fallback_scratchpad(session_id))
        .unwrap_or_default()
}

/// Liest bis Dateiende; danach kommt genau ein `Closed`. Leere Zeilen entfallen. `deliver` sagt
/// mit `false`, dass niemand mehr zuhört.
pub fn spawn_stdin_reader(
    agent_dir: &str,
    deliver: impl Fn(Stdin) -> bool + Send + 'static,
) -> io::Result<()> {
    thread::Builder::new()
        .name(format!("{agent_dir}-stdin"))
        .spawn(move || {
            for line in io::stdin().lock().lines() {
                let Ok(line) = line else {
                    break;
                };
                if !line.trim().is_empty() && !deliver(Stdin::Line(line)) {
                    return;
                }
            }
            deliver(Stdin::Closed);
        })?;
    Ok(())
}
