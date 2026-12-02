//! Nebenfrage: ein Einmal-Aufruf auf einem Fork der Session (ADR 044). Der Hauptprozess bleibt
//! unberührt, der Fork hinterlässt kein Transkript.
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use crate::agents::claude::print::exchange;
use crate::agents::claude::print::{OWN_RUN_SIDE_QUESTION, OwnRun, PrintUsage, record_own_run};
use crate::agents::claude::process::{SpawnOptions, common_args};
use crate::db::Database;
use crate::processes::hide_console;

/// Werkzeuge sind so gesperrt, ohne die Werkzeugliste zu ändern — eine andere Liste entwertete den
/// Prompt-Cache, und jede Nebenfrage läse den ganzen Verlauf zum vollen Preis.
const PERMISSION_MODE: &str = "dontAsk";

pub struct SideRequest {
    /// Dieselben Optionen wie der Hauptprozess der Session: Systemprompt, Werkzeugliste und Modell
    /// müssen übereinstimmen, damit der Fork aus dem Cache der Session liest.
    pub options: SpawnOptions,
    pub prompt: String,
    pub timeout: Duration,
    pub database: Arc<Database>,
    pub project_id: String,
}

pub struct SideAnswer {
    pub text: String,
    /// Alle Eingabe-Token, auch die aus dem Cache.
    pub input_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub output_tokens: u64,
    pub usd: Option<f64>,
    pub turns: u64,
}

/// Startet die Kommandozeile, schickt die Frage über die Standardeingabe und liefert die Antwort.
/// Der Prozess wird in jedem Fall beendet, auch nach Zeitlimit oder Fehler.
pub fn run_side(request: &SideRequest) -> Result<SideAnswer, String> {
    let output = match side_command(&request.options).spawn() {
        Ok(mut child) => {
            let output = exchange(&mut child, &request.prompt, request.timeout, None);
            let _ = child.kill();
            let _ = child.wait();
            output
        }
        Err(error) => Err(format!("Claude-Kommandozeile startet nicht: {error}")),
    };
    let fallback_model = request.options.local.as_ref().map_or_else(
        || request.options.model.cli_id().to_owned(),
        |backend| backend.model.clone(),
    );
    let usage = output
        .as_ref()
        .ok()
        .and_then(|output: &String| side_usage(output, &fallback_model));
    let outcome = output.and_then(|output: String| side_answer(&output, &fallback_model));
    let run = OwnRun {
        purpose: OWN_RUN_SIDE_QUESTION,
        session_id: Some(request.options.session_id.clone()),
        project_id: Some(request.project_id.clone()),
        implementation_id: None,
        phase_key: None,
    };
    record_own_run(
        &request.database,
        &run,
        usage.as_ref(),
        &fallback_model,
        outcome.is_ok(),
        request.options.local.is_some(),
    )
    .map_err(|error| format!("Lauf nicht gespeichert: {error}"))?;
    outcome
}

fn side_command(options: &SpawnOptions) -> Command {
    let mut command = Command::new(&options.exe);
    command
        .args(&options.leading_args)
        .current_dir(&options.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .arg("-p");
    common_args(&mut command, options, PERMISSION_MODE);
    command
        .arg("--resume")
        .arg(&options.session_id)
        .arg("--fork-session")
        // Sonst bliebe je Frage ein Transkript liegen und füllte die Liste von `claude --resume`.
        .arg("--no-session-persistence")
        .arg("--output-format")
        .arg("json");
    hide_console(&mut command);
    command
}

fn side_usage(output: &str, fallback_model: &str) -> Option<PrintUsage> {
    let answer: Value = serde_json::from_str(output).ok()?;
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

fn side_answer(output: &str, fallback_model: &str) -> Result<SideAnswer, String> {
    if output.trim().is_empty() {
        return Err("Claude beendete sich ohne Antwort".to_owned());
    }
    let answer: Value = serde_json::from_str(output)
        .map_err(|error| format!("Antwort von Claude nicht lesbar: {error}"))?;
    let text = answer
        .get("result")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    if answer.get("is_error").and_then(Value::as_bool) == Some(true) {
        if text.trim().is_empty() {
            return Err("Claude meldet einen Fehler".to_owned());
        }
        return Err(text);
    }
    let usage = side_usage(output, fallback_model).unwrap_or(PrintUsage {
        model: fallback_model.to_owned(),
        input: 0,
        cache_write: 0,
        cache_read: 0,
        output: 0,
        usd: None,
        duration_ms: None,
    });
    Ok(SideAnswer {
        text,
        input_tokens: usage.input + usage.cache_write + usage.cache_read,
        cache_read_tokens: usage.cache_read,
        cache_write_tokens: usage.cache_write,
        output_tokens: usage.output,
        usd: usage.usd,
        turns: answer.get("num_turns").and_then(Value::as_u64).unwrap_or(0),
    })
}
