//! Claude Code mit einem Cloud-Modell (ADR 107). Der Verwalter startet sich selbst mit diesem
//! Unterbefehl; der Prozess öffnet eine Loopback-Adresse im Anthropic-Format, startet dahinter
//! `claude.exe` und reicht deren Ein- und Ausgabe unverändert durch. Versand, Buchung,
//! Kostengrenzen und Wiederholung sind dieselben wie in Autark.
mod reply;
mod request;
mod server;

use std::process::Command;
use std::sync::Arc;

use self::server::Upstream;
use crate::agents::claude::local;
use crate::agents::claude::locate::find_claude;
use crate::error::CommandError;
use crate::filesystem::workspace::DATA_DIR_NAME;
use crate::memory;
use crate::processes::hide_console;
use crate::standalone::args::{CLOUD_TARGET_OPTION, effort_from_cli};
use crate::standalone::llm::{CloudConnection, CloudReference, Target};
use crate::standalone::{EXIT_START_FAILED, home_dir};

/// Erstes Argument von `verwalter.exe`, das statt der App Claude Code vor einem Cloud-Modell startet.
pub const SUBCOMMAND: &str = "claude-cloud";

const EFFORT_OPTION: &str = "--effort";
/// Der höchste Wert, den Claude Code annimmt: Die Antwort beginnt erst nach dem letzten Versuch.
const RESPONSE_TIMEOUT_MS: &str = "2147483647";
/// Höchstwert von Claude Code. Ohne ihn bricht es nach fünf Minuten ohne Daten ab, und Daten gibt es
/// erst mit der fertigen Antwort.
const IDLE_TIMEOUT_MS: &str = "1800000";

/// Läuft, bis `claude.exe` endet; Rückgabe ist deren Exit-Code.
pub fn run(args: Vec<String>) -> i32 {
    start(args).unwrap_or_else(|error: String| {
        eprintln!("{error}");
        EXIT_START_FAILED
    })
}

fn start(mut args: Vec<String>) -> Result<i32, String> {
    let reference = take_reference(&mut args)?;
    let effort = args
        .iter()
        .position(|arg: &String| arg == EFFORT_OPTION)
        .and_then(|index: usize| args.get(index + 1))
        .and_then(|name: &String| effort_from_cli(name));
    let data_dir = home_dir()
        .ok_or_else(|| "Benutzerordner unbekannt".to_owned())?
        .join(DATA_DIR_NAME);
    let model = reference.model_id.clone();
    let (cloud, context_window, has_vision) = CloudConnection::open(&data_dir, reference, effort)?;
    let gateway = server::start(Upstream {
        target: Target::Cloud(Arc::new(cloud)),
        model: model.clone(),
        has_vision,
    })
    .map_err(|error| format!("Die Verbindung für Claude Code öffnet nicht: {error}"))?;

    let exe = find_claude().ok_or_else(|| CommandError::ClaudeNotFound.to_string())?;
    let mut command = Command::new(exe);
    // Die Websuche läuft auf den Servern von Anthropic. Die nächste Option beendet die Werteliste.
    command
        .args(["--disallowedTools", "WebSearch"])
        .args(&args)
        .env("API_TIMEOUT_MS", RESPONSE_TIMEOUT_MS)
        .env("CLAUDE_STREAM_IDLE_TIMEOUT_MS", IDLE_TIMEOUT_MS)
        .env("CLAUDE_CODE_MAX_RETRIES", "0")
        .env("CLAUDE_CODE_DISABLE_NONSTREAMING_FALLBACK", "1")
        // Das Nachladen von Werkzeugen kennt nur Anthropic.
        .env("ENABLE_TOOL_SEARCH", "false");
    local::claude_environment(
        &mut command,
        &gateway.base_url,
        &gateway.token,
        &model,
        context_window,
    );
    hide_console(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| format!("Claude-Kommandozeile startet nicht: {error}"))?;
    // Endet dieser Prozess, endet `claude.exe` mit ihm: allein fände sie kein Modell mehr.
    memory::job::adopt(&child);
    let status = child
        .wait()
        .map_err(|error| format!("Claude-Kommandozeile nicht erreichbar: {error}"))?;
    Ok(status.code().unwrap_or(1))
}

/// Nimmt `--cloud-target` samt Wert heraus: `claude.exe` kennt die Option nicht.
fn take_reference(args: &mut Vec<String>) -> Result<CloudReference, String> {
    let index = args
        .iter()
        .position(|arg: &String| arg == CLOUD_TARGET_OPTION)
        .filter(|index: &usize| index + 1 < args.len())
        .ok_or_else(|| format!("{CLOUD_TARGET_OPTION} fehlt"))?;
    let text = args.remove(index + 1);
    args.remove(index);
    serde_json::from_str(&text).map_err(|_| "Die Cloud-Referenz ist ungültig.".to_owned())
}
