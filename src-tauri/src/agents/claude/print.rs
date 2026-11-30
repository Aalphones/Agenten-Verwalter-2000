//! Kurzlebiger `claude.exe` im Druckmodus für eine einzige strukturierte Antwort, unabhängig von jeder Session.
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::agents::claude::local::{self, LocalBackend, LocalProgram};
use crate::agents::claude::locate::find_claude;
use crate::agents::codex::{self, find_codex};
use crate::agents::event::ModelId;
use crate::agents::standalone;
use crate::db::Database;
use crate::error::CommandError;
use crate::filesystem::workspace::data_dir;
use crate::processes::hide_console;
use crate::sessions::registry::{PrintTarget, SessionRegistry};
use crate::settings;
use crate::settings::model::OperatingMode;

/// Der Fehlertext eines Aufrufs, den sein Abbruch-Flag beendet hat.
pub const CANCELLED: &str = "abgebrochen";
/// So oft sieht das Warten auf die Antwort nach dem Abbruch-Flag.
const CANCEL_CHECK_STEP: Duration = Duration::from_millis(250);

pub struct PrintRequest<'a> {
    pub model: ModelId,
    pub system_prompt: &'a str,
    pub json_schema: &'a str,
    pub input: &'a str,
    /// `Some` in den Betriebsarten mit LM Studio.
    pub local: Option<&'a LocalBackend>,
    /// Argumente vor allen anderen — beim eigenen Agenten der Unterbefehl `agent`, in „Codex“ `codex`.
    pub leading_args: &'a [String],
    /// `Some` in der Betriebsart Codex.
    pub codex: Option<&'a CodexTarget>,
    /// Wird das Flag gesetzt, endet der Aufruf mit `CANCELLED`.
    pub cancel: Option<&'a AtomicBool>,
}

/// Wohin der Übersetzer der Betriebsart Codex den Einmal-Aufruf schickt.
pub struct CodexTarget {
    /// Die `codex.exe`, die der Übersetzer startet.
    pub exe: PathBuf,
    /// Leer: das Standardmodell von Codex.
    pub model: Option<String>,
}

/// Das Programm, das einen Einmal-Aufruf beantwortet, samt der Betriebsart der Session
/// (ADR 079): die Claude-Kommandozeile, in „Autark“ der eigene Agent (ADR 017), in „Codex“ der
/// Übersetzer (ADR 031).
pub struct PrintProgram {
    pub exe: PathBuf,
    pub leading_args: Vec<String>,
    pub backend: Option<LocalBackend>,
    pub codex: Option<CodexTarget>,
}

/// Fragt LM Studio (höchstens 3 s), wenn die Session ein lokales Modell nutzt — nie unter einer
/// Session- oder Vorhaben-Sperre aufrufen.
pub fn print_program(app: &AppHandle, session_id: &str) -> Result<PrintProgram, CommandError> {
    let PrintTarget {
        operating_mode,
        backend,
        codex_model,
    } = app.state::<SessionRegistry>().print_target_of(session_id)?;
    if operating_mode == OperatingMode::Codex {
        return Ok(PrintProgram {
            exe: codex::program()?,
            leading_args: codex::leading_args(),
            backend: None,
            codex: Some(CodexTarget {
                exe: find_codex().ok_or(CommandError::CodexNotFound)?,
                model: codex_model_or_default(app, codex_model)?,
            }),
        });
    }
    let is_standalone = backend
        .as_ref()
        .is_some_and(|local: &LocalBackend| local.program == LocalProgram::Standalone);
    let (exe, leading_args) = if is_standalone {
        (standalone::program()?, standalone::leading_args())
    } else {
        (
            find_claude().ok_or(CommandError::ClaudeNotFound)?,
            Vec::new(),
        )
    };
    Ok(PrintProgram {
        exe,
        leading_args,
        backend,
        codex: None,
    })
}

/// Das Codex-Modell der Session, ohne eines das Standardmodell aus den Einstellungen. `None`: das
/// Standardmodell von Codex.
fn codex_model_or_default(
    app: &AppHandle,
    session_model: Option<String>,
) -> Result<Option<String>, CommandError> {
    if let Some(model) = session_model.filter(|id: &String| !id.is_empty()) {
        return Ok(Some(model));
    }
    let database = app.state::<Arc<Database>>();
    Ok(settings::load(&database)?
        .default_codex_model
        .filter(|id: &String| !id.is_empty()))
}

/// Ein Einmal-Aufruf von Haiku bzw. des lokalen Modells.
pub fn ask_haiku<T: DeserializeOwned>(
    app: &AppHandle,
    program: &PrintProgram,
    request: &HaikuRequest<'_>,
) -> Result<T, String> {
    ask_model(app, program, ModelId::Haiku, request)
}

/// Ein Einmal-Aufruf des gewählten Modells; in den Betriebsarten mit LM Studio antwortet das
/// lokale Modell, gleich welches `model` hier steht.
pub fn ask_model<T: DeserializeOwned>(
    app: &AppHandle,
    program: &PrintProgram,
    model: ModelId,
    request: &HaikuRequest<'_>,
) -> Result<T, String> {
    let cwd = data_dir(app).map_err(|error: CommandError| error.to_string())?;
    let print_request = PrintRequest {
        model,
        system_prompt: request.system_prompt,
        json_schema: request.json_schema,
        input: request.input,
        local: program.backend.as_ref(),
        leading_args: &program.leading_args,
        codex: program.codex.as_ref(),
        cancel: request.cancel,
    };
    let answer = run_print(&program.exe, &cwd, &print_request, request.timeout)?;
    serde_json::from_value::<T>(answer)
        .map_err(|error| format!("Antwort von Claude nicht lesbar: {error}"))
}

pub struct HaikuRequest<'a> {
    pub system_prompt: &'a str,
    pub json_schema: &'a str,
    pub input: &'a str,
    pub timeout: Duration,
    /// Wie `PrintRequest.cancel`.
    pub cancel: Option<&'a AtomicBool>,
}

/// Startet `claude.exe`, schickt `input` über die Standardeingabe und liefert `structured_output`.
/// Der Prozess wird in jedem Fall beendet, auch nach Zeitlimit, Abbruch oder Fehler.
pub fn run_print(
    exe: &Path,
    cwd: &Path,
    request: &PrintRequest<'_>,
    timeout: Duration,
) -> Result<Value, String> {
    let mut child = print_command(exe, cwd, request)
        .spawn()
        .map_err(|error| format!("Claude-Kommandozeile startet nicht: {error}"))?;
    let output = exchange(&mut child, request.input, timeout, request.cancel);
    // Ohne `wait` bliebe ein Prozess-Handle offen; Lese- und Schreib-Thread enden nach `kill` mit
    // dem Schließen der Pipes.
    let _ = child.kill();
    let _ = child.wait();
    structured_output(&output?)
}

/// Ohne Werkzeuge, MCP-Server, Hooks und Transkript; `--bare` scheidet aus, weil es sich nur mit
/// API-Schlüssel anmeldet, nicht mit dem Abo (docs/knowledge/claude-stream-json.md).
fn print_command(exe: &Path, cwd: &Path, request: &PrintRequest<'_>) -> Command {
    let mut command = Command::new(exe);
    command
        .args(request.leading_args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .arg("-p");
    match request.codex {
        Some(target) => {
            command.env(crate::codex::EXE_VARIABLE, &target.exe);
            // Der Übersetzer verlangt die Option; leer heißt: Standardmodell von Codex.
            command
                .arg("--model")
                .arg(target.model.as_deref().unwrap_or_default());
        }
        None => {
            command.arg("--model").arg(match request.local {
                Some(backend) => backend.model.as_str(),
                None => request.model.cli_id(),
            });
        }
    }
    command
        // `--tools` nimmt mehrere Werte: der leere schaltet alle ab, `--safe-mode` beendet die Liste.
        .arg("--tools")
        .arg("")
        .arg("--safe-mode")
        .arg("--strict-mcp-config")
        .arg("--no-session-persistence")
        .arg("--system-prompt")
        .arg(request.system_prompt)
        .arg("--json-schema")
        .arg(request.json_schema)
        .arg("--output-format")
        .arg("json");
    if let Some(backend) = request.local {
        local::apply(&mut command, backend);
    }
    hide_console(&mut command);
    command
}

/// Die ganze Standardausgabe als Text. Schreiben und Lesen laufen in eigenen Threads, damit das
/// Zeitlimit auch dann greift, wenn die Kommandozeile die Eingabe nicht abnimmt.
pub(super) fn exchange(
    child: &mut Child,
    input: &str,
    timeout: Duration,
    cancel: Option<&AtomicBool>,
) -> Result<String, String> {
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err("Ein-/Ausgabe von Claude nicht verfügbar".to_owned());
    };
    let receiver = start_reader(stdout)?;
    start_writer(stdin, input.to_owned())?;
    wait_for_answer(&receiver, timeout, cancel)
}

/// Wartet in kurzen Schritten, damit ein Abbruch nicht bis zum Zeitlimit liegen bleibt; den Prozess
/// beendet der Aufrufer.
fn wait_for_answer(
    receiver: &Receiver<Result<String, String>>,
    timeout: Duration,
    cancel: Option<&AtomicBool>,
) -> Result<String, String> {
    let started = Instant::now();
    loop {
        if cancel.is_some_and(|flag: &AtomicBool| flag.load(Ordering::Relaxed)) {
            return Err(CANCELLED.to_owned());
        }
        let left = timeout.saturating_sub(started.elapsed());
        match receiver.recv_timeout(left.min(CANCEL_CHECK_STEP)) {
            Ok(output) => return output,
            Err(RecvTimeoutError::Timeout) if started.elapsed() < timeout => {}
            Err(RecvTimeoutError::Timeout) => {
                return Err(format!(
                    "Claude antwortete nicht innerhalb von {} s",
                    timeout.as_secs()
                ));
            }
            Err(RecvTimeoutError::Disconnected) => {
                return Err("Claude beendete sich ohne Antwort".to_owned());
            }
        }
    }
}

fn start_reader(mut stdout: ChildStdout) -> Result<Receiver<Result<String, String>>, String> {
    let (sender, receiver) = mpsc::channel::<Result<String, String>>();
    thread::Builder::new()
        .name("claude-print-read".to_owned())
        .spawn(move || {
            let mut output = String::new();
            let read = stdout
                .read_to_string(&mut output)
                .map(|_| output)
                .map_err(|error| format!("Antwort von Claude nicht lesbar: {error}"));
            // Nach einem Zeitlimit gibt es keinen Empfänger mehr; die Antwort verfällt dann.
            let _ = sender.send(read);
        })
        .map_err(|error| format!("Lese-Thread startet nicht: {error}"))?;
    Ok(receiver)
}

/// Schließt die Eingabe nach dem Schreiben: erst dann beginnt die Kommandozeile im Modus `-p`.
/// Ein Schreibfehler zeigt sich als fehlende oder unlesbare Antwort.
fn start_writer(mut stdin: ChildStdin, input: String) -> Result<(), String> {
    thread::Builder::new()
        .name("claude-print-write".to_owned())
        .spawn(move || {
            let _ = stdin
                .write_all(input.as_bytes())
                .and_then(|()| stdin.flush());
        })
        .map_err(|error| format!("Schreib-Thread startet nicht: {error}"))?;
    Ok(())
}

fn structured_output(output: &str) -> Result<Value, String> {
    if output.trim().is_empty() {
        return Err("Claude beendete sich ohne Antwort".to_owned());
    }
    let answer: Value = serde_json::from_str(output)
        .map_err(|error| format!("Antwort von Claude nicht lesbar: {error}"))?;
    if answer.get("is_error").and_then(Value::as_bool) == Some(true) {
        let message = answer
            .get("result")
            .and_then(Value::as_str)
            .filter(|text: &&str| !text.trim().is_empty())
            .unwrap_or("Claude meldet einen Fehler");
        return Err(message.to_owned());
    }
    match answer.get("structured_output") {
        Some(structured) if structured.is_object() => Ok(structured.clone()),
        _ => Err("Claude lieferte keine strukturierte Antwort".to_owned()),
    }
}
