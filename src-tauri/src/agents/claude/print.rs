//! Kurzlebiger `claude.exe` im Druckmodus für eine einzige strukturierte Antwort, unabhängig von jeder Session.
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::agents::claude::local::{self, LocalBackend, LocalProgram};
use crate::agents::claude::locate::find_claude;
use crate::agents::event::ModelId;
use crate::agents::standalone;
use crate::agents::translator::{self, TranslatorTarget};
use crate::db::own_runs::OwnRunRecord;
use crate::db::{Database, own_runs};
use crate::error::CommandError;
use crate::filesystem::workspace::data_dir;
use crate::processes::hide_console;
use crate::sessions::registry::{PrintTarget, SessionRegistry};
use crate::settings;
use crate::settings::model::{OperatingMode, Settings, TranslatorAgent};

/// Der Fehlertext eines Aufrufs, den sein Abbruch-Flag beendet hat.
pub const CANCELLED: &str = "abgebrochen";
pub const OWN_RUN_COMMIT_MESSAGE: &str = "commit_message";
pub const OWN_RUN_MINI_RETRO: &str = "mini_retro";
pub const OWN_RUN_REPORT_TIDY: &str = "report_tidy";
pub const OWN_RUN_REPORT_SUMMARY: &str = "report_summary";
pub const OWN_RUN_SIDE_QUESTION: &str = "side_question";
pub const OWN_RUN_TITLE: &str = "title";
pub const OWN_RUN_TLDR_PROJECT: &str = "tldr_project";
pub const OWN_RUN_TLDR_SESSION: &str = "tldr_session";
pub const OWN_RUN_TOOL_RETRO: &str = "tool_retro";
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
    /// `Some`, wenn ein Übersetzer antwortet.
    pub translator: Option<&'a TranslatorTarget>,
    /// Wird das Flag gesetzt, endet der Aufruf mit `CANCELLED`.
    pub cancel: Option<&'a AtomicBool>,
}

pub struct OwnRun {
    pub purpose: &'static str,
    pub session_id: Option<String>,
    pub project_id: Option<String>,
    pub implementation_id: Option<String>,
    pub phase_key: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PrintUsage {
    pub model: String,
    pub input: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub output: u64,
    pub usd: Option<f64>,
    pub duration_ms: Option<u64>,
}

pub struct PrintAnswer {
    pub structured: Value,
    pub usage: Option<PrintUsage>,
    pub error: Option<String>,
}

/// Das Programm, das einen Einmal-Aufruf beantwortet, samt der Betriebsart der Session
/// (ADR 079): die Claude-Kommandozeile, in „Autark“ der eigene Agent (ADR 017), in „Codex“ nur
/// ohne gefundene `claude.exe` der Übersetzer (ADR 031).
pub struct PrintProgram {
    pub exe: PathBuf,
    pub leading_args: Vec<String>,
    pub backend: Option<LocalBackend>,
    pub translator: Option<TranslatorTarget>,
}

/// Fragt LM Studio (höchstens 3 s), wenn die Session ein lokales Modell nutzt — nie unter einer
/// Session- oder Vorhaben-Sperre aufrufen.
///
/// Gemini schickt Hilfsläufe immer über Claude. Codex nutzt ebenfalls Claude, damit die Hilfsläufe
/// das Codex-Kontingent der Session schonen. Nur ohne gefundene `claude.exe` läuft der Hilfslauf
/// über Codex (ADR 031, ADR 079). Ist Claude gefunden, aber nicht angemeldet, gibt es keinen
/// Rückfall auf Codex — der Fehlersatz der Kommandozeile erscheint wie bei jeder Claude-Session.
pub fn print_program(app: &AppHandle, session_id: &str) -> Result<PrintProgram, CommandError> {
    let PrintTarget {
        operating_mode,
        backend,
        agent_model,
    } = app.state::<SessionRegistry>().print_target_of(session_id)?;
    if let Some(agent) = operating_mode.translator() {
        if let Some(exe) = find_claude() {
            return Ok(PrintProgram {
                exe,
                leading_args: Vec::new(),
                backend: None,
                translator: None,
            });
        }
        if agent == TranslatorAgent::Gemini {
            return Err(CommandError::ClaudeNotFound);
        }
        let model: Option<String> = agent_model_or_default(app, operating_mode, agent_model)?;
        return Ok(PrintProgram {
            exe: translator::program()?,
            leading_args: translator::leading_args(agent),
            backend: None,
            translator: Some(TranslatorTarget::locate(agent, model)?),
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
        translator: None,
    })
}

/// Das Agenten-Modell der Session, ohne eines das aus den Einstellungen, sofern es dort für
/// dieselbe Betriebsart gilt. `None`: das Standardmodell des Agenten.
fn agent_model_or_default(
    app: &AppHandle,
    operating_mode: OperatingMode,
    session_model: Option<String>,
) -> Result<Option<String>, CommandError> {
    if let Some(model) = session_model.filter(|id: &String| !id.is_empty()) {
        return Ok(Some(model));
    }
    let database = app.state::<Arc<Database>>();
    let defaults: Settings = settings::load(&database)?;
    if defaults.default_operating_mode != operating_mode {
        return Ok(None);
    }
    Ok(defaults.default_agent_model)
}

/// Ein Einmal-Aufruf von Haiku bzw. des lokalen Modells.
pub fn ask_haiku<T: DeserializeOwned>(
    app: &AppHandle,
    program: &PrintProgram,
    request: &HaikuRequest<'_>,
    run: &OwnRun,
) -> Result<T, String> {
    ask_model(app, program, ModelId::Haiku, request, run)
}

/// Ein Einmal-Aufruf des gewählten Modells; in den Betriebsarten mit LM Studio antwortet das
/// lokale Modell, gleich welches `model` hier steht.
pub fn ask_model<T: DeserializeOwned>(
    app: &AppHandle,
    program: &PrintProgram,
    model: ModelId,
    request: &HaikuRequest<'_>,
    run: &OwnRun,
) -> Result<T, String> {
    let cwd = data_dir(app).map_err(|error: CommandError| error.to_string())?;
    let print_request = PrintRequest {
        model,
        system_prompt: request.system_prompt,
        json_schema: request.json_schema,
        input: request.input,
        local: program.backend.as_ref(),
        leading_args: &program.leading_args,
        translator: program.translator.as_ref(),
        cancel: request.cancel,
    };
    let print_result = run_print(&program.exe, &cwd, &print_request, request.timeout);
    let (usage, outcome) = match print_result {
        Ok(answer) => {
            let PrintAnswer {
                structured,
                usage,
                error,
            } = answer;
            let outcome = match error {
                Some(error) => Err(error),
                None => serde_json::from_value::<T>(structured)
                    .map_err(|error| format!("Antwort von Claude nicht lesbar: {error}")),
            };
            (usage, outcome)
        }
        Err(error) => (None, Err(error)),
    };
    let fallback_model = program
        .backend
        .as_ref()
        .map(|backend: &LocalBackend| backend.model.clone())
        .or_else(|| {
            program
                .translator
                .as_ref()
                .and_then(|target: &TranslatorTarget| target.model.clone())
        })
        .unwrap_or_else(|| print_request.model.cli_id().to_owned());
    let selected_model = usage
        .as_ref()
        .map_or(fallback_model.as_str(), |usage| usage.model.as_str());
    let database = app.state::<Arc<Database>>();
    record_own_run(
        &database,
        run,
        usage.as_ref(),
        selected_model,
        outcome.is_ok(),
        program.backend.is_some() || program.translator.is_some(),
    )
    .map_err(|error: CommandError| format!("Lauf nicht gespeichert: {error}"))?;
    outcome
}

pub struct HaikuRequest<'a> {
    pub system_prompt: &'a str,
    pub json_schema: &'a str,
    pub input: &'a str,
    pub timeout: Duration,
    /// Wie `PrintRequest.cancel`.
    pub cancel: Option<&'a AtomicBool>,
}

/// Speichert die Nutzung eines einmaligen Aufrufs, auch wenn dieser fehlgeschlagen ist.
pub fn record_own_run(
    database: &Database,
    run: &OwnRun,
    usage: Option<&PrintUsage>,
    fallback_model: &str,
    ok: bool,
    local_or_translator: bool,
) -> Result<(), CommandError> {
    let tokens = |read: fn(&PrintUsage) -> u64| {
        usage.map_or(0, |usage: &PrintUsage| {
            i64::try_from(read(usage)).unwrap_or(i64::MAX)
        })
    };
    let model = usage.map_or(fallback_model, |usage: &PrintUsage| usage.model.as_str());
    let usd = if local_or_translator {
        None
    } else {
        usage.and_then(|usage: &PrintUsage| usage.usd)
    };
    let duration_ms = usage
        .and_then(|usage: &PrintUsage| usage.duration_ms)
        .map(|duration: u64| i64::try_from(duration).unwrap_or(i64::MAX));
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
        * 1000.0;
    database.with(|connection| {
        own_runs::insert(
            connection,
            &OwnRunRecord {
                at,
                purpose: run.purpose,
                model,
                session_id: run.session_id.as_deref(),
                project_id: run.project_id.as_deref(),
                implementation_id: run.implementation_id.as_deref(),
                phase_key: run.phase_key.as_deref(),
                input_tokens: tokens(|usage: &PrintUsage| usage.input),
                cache_write_tokens: tokens(|usage: &PrintUsage| usage.cache_write),
                cache_read_tokens: tokens(|usage: &PrintUsage| usage.cache_read),
                output_tokens: tokens(|usage: &PrintUsage| usage.output),
                usd,
                duration_ms,
                ok,
            },
        )
    })
}

/// Startet einen Einmal-Aufruf und liefert strukturierte Antwort, Nutzung und Fehlerstatus.
/// Der Prozess wird in jedem Fall beendet, auch nach Zeitlimit, Abbruch oder Fehler.
pub fn run_print(
    exe: &Path,
    cwd: &Path,
    request: &PrintRequest<'_>,
    timeout: Duration,
) -> Result<PrintAnswer, String> {
    let mut child = print_command(exe, cwd, request)
        .spawn()
        .map_err(|error| format!("Claude-Kommandozeile startet nicht: {error}"))?;
    let output = exchange(&mut child, request.input, timeout, request.cancel);
    // Ohne `wait` bliebe ein Prozess-Handle offen; Lese- und Schreib-Thread enden nach `kill` mit
    // dem Schließen der Pipes.
    let _ = child.kill();
    let _ = child.wait();
    let output = output?;
    let answer: Value = serde_json::from_str(&output)
        .map_err(|error| format!("Antwort von Claude nicht lesbar: {error}"))?;
    let fallback_model = request
        .local
        .map_or_else(|| request.model.cli_id(), |backend| backend.model.as_str());
    let fallback_model = request
        .translator
        .and_then(|target| target.model.as_deref())
        .unwrap_or(fallback_model);
    let usage = print_usage(&answer, fallback_model);
    let (structured, error) = match structured_output(&output) {
        Ok(structured) => (structured, None),
        Err(error) => (Value::Null, Some(error)),
    };
    Ok(PrintAnswer {
        structured,
        usage,
        error,
    })
}

fn print_usage(answer: &Value, fallback_model: &str) -> Option<PrintUsage> {
    let usage = answer.get("usage")?.as_object()?;
    let count = |key: &str| -> u64 { usage.get(key).and_then(Value::as_u64).unwrap_or_default() };
    let model = answer
        .get("modelUsage")
        .and_then(Value::as_object)
        .and_then(|models| models.keys().next())
        .cloned()
        .unwrap_or_else(|| fallback_model.to_owned());
    Some(PrintUsage {
        model,
        input: count("input_tokens"),
        cache_write: count("cache_creation_input_tokens"),
        cache_read: count("cache_read_input_tokens"),
        output: count("output_tokens"),
        usd: answer.get("total_cost_usd").and_then(Value::as_f64),
        duration_ms: answer.get("duration_ms").and_then(Value::as_u64),
    })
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
    match request.translator {
        Some(target) => {
            match target.agent {
                TranslatorAgent::Codex => {
                    command.env(crate::codex::EXE_VARIABLE, &target.exe);
                }
                TranslatorAgent::Gemini => unreachable!("Gemini-Hilfsläufe gehen immer an Claude"),
            }
            // Der Übersetzer verlangt die Option, auch wenn sie leer ist.
            command.arg("--model").arg(target.model_arg());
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
