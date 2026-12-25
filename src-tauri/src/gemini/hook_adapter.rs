//! Übersetzt die Hook-Aufrufe von agy in das Claude-Format (ADR 103).
use super::tools::replacements;
use crate::acp::updates::path;
use crate::standalone::hooks::{HookCall, HookVerdict, Hooks};
use crate::standalone::tools::POWERSHELL_TOOL;
use crate::translator::hooks;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Instant;

pub const SUBCOMMAND: &str = "gemini-hook";
const ASK_REASON: &str = "Ein Hook verlangt eine Rückfrage. Aus einem Hook heraus kann Gemini nicht fragen, deshalb ist der Befehl gesperrt.";

/// agy lässt fehlgeschlagene Hooks durch. Auch eigene Fehler als Sperre mit Exit 0 melden.
pub fn run(args: Vec<String>) -> i32 {
    let answer = answer(&args).unwrap_or_else(|reason| json!({"decision":"deny","reason":reason}));
    hooks::write_answer("Gemini", &answer)
}

fn answer(args: &[String]) -> Result<Value, String> {
    let [encoded, seconds, names] = args else {
        return Err("gemini-hook erwartet Befehl, Zeitlimit und Werkzeugnamen.".into());
    };
    let (command, timeout, input) = hooks::read_call("Gemini", encoded, seconds)?;
    let event = match input["hookEventName"].as_str() {
        Some(event @ ("PreToolUse" | "PostToolUse")) => event,
        _ => return Err("Unbekanntes Hook-Ereignis von Gemini.".into()),
    };
    let tool_call = &input["toolCall"];
    let (tool, tool_inputs) = translate(tool_call)?;
    let matches = |name| names.split(',').any(|n| n == name);
    let tool = if matches(tool) {
        tool
    } else if tool == "Edit" && matches("MultiEdit") {
        "MultiEdit"
    } else if tool != POWERSHELL_TOOL
        && names
            .split(',')
            .all(|n| matches!(n, "Edit" | "MultiEdit" | "Write"))
    {
        // Beide Dateiwerkzeuge teilen sich den Matcher. Dieser Hook gilt nur fürs andere.
        return Ok(json!({}));
    } else {
        return Err("Werkzeug passt nicht zum Gemini-Hook.".into());
    };
    let session_id = required(&input, "conversationId")?;
    let cwd = Path::new(required(&input, "cwd")?);
    // Alle Änderungen eines Aufrufs teilen sich das Zeitlimit: agy wartet nur einmal.
    let started = Instant::now();
    let mut messages = Vec::new();
    let mut reasons = Vec::new();
    for tool_input in &tool_inputs {
        let remaining = timeout.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            reasons.push("Zeitlimit des Hooks erreicht.".to_owned());
            break;
        }
        let call = HookCall {
            session_id,
            transcript_path: Path::new(input["transcriptPath"].as_str().unwrap_or_default()),
            cwd,
            permission_mode: "",
            tool_use_id: tool_call["id"].as_str().unwrap_or_default(),
            tool,
            input: tool_input,
        };
        let mut message = None;
        let verdict = Hooks::run_translator(&command, remaining, &call, event, &mut message)
            .map_err(|error| format!("Hook startet nicht ({error})."))?;
        if let Some(message) = message
            && !messages.contains(&message)
        {
            messages.push(message);
        }
        match verdict {
            HookVerdict::Deny(reason) => reasons.push(reason),
            HookVerdict::Ask => reasons.push(ASK_REASON.into()),
            HookVerdict::Allow | HookVerdict::None => {}
        }
        // Eine gesperrte Änderung sperrt den ganzen Aufruf.
        if event == "PreToolUse" && !reasons.is_empty() {
            break;
        }
    }
    if event == "PreToolUse" {
        if !reasons.is_empty() {
            return Err(reasons.join("\n"));
        }
    } else {
        // agy kann das Ergebnis nur ersetzen. Die ursprüngliche Ausgabe muss erhalten bleiben.
        messages.append(&mut reasons);
        if !messages.is_empty() {
            let result = input["result"].as_str().unwrap_or_default();
            let feedback = messages.join("\n");
            return Ok(json!({"overwriteResult":format!("{result}\n{feedback}")}));
        }
    }
    Ok(json!({}))
}

fn required<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input[key]
        .as_str()
        .ok_or_else(|| format!("Gemini-Hook ohne Textfeld {key}."))
}

/// Werkzeugname und Eingaben im Claude-Format, je Änderung eine.
fn translate(call: &Value) -> Result<(&'static str, Vec<Value>), String> {
    let args = &call["args"];
    let file = || required(args, "Path").map(|_| path(&args["Path"]));
    Ok(match required(call, "name")? {
        "run_command" => (
            POWERSHELL_TOOL,
            vec![json!({"command":required(args,"CommandLine")?})],
        ),
        "write_file" => (
            "Write",
            vec![json!({"file_path":file()?, "content":required(args,"Content")?})],
        ),
        "edit_file" => {
            let file = file()?;
            let inputs = replacements(args)
                .ok_or("Gemini-Hook: Feld Edits ist nicht lesbar.")?
                .iter()
                .map(|edit: &Value| {
                    Ok(json!({"file_path":file, "old_string":required(edit,"Target")?, "new_string":required(edit,"Replacement")?}))
                })
                .collect::<Result<Vec<Value>, String>>()?;
            ("Edit", inputs)
        }
        _ => return Err("Unbekanntes Werkzeug im Gemini-Hook.".into()),
    })
}
