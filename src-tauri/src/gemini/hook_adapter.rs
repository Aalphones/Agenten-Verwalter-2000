//! Übersetzt die Hook-Aufrufe von agy in das Claude-Format (ADR 103).
use crate::acp::updates::path;
use crate::standalone::hooks::{HookCall, HookVerdict, Hooks};
use crate::standalone::tools::POWERSHELL_TOOL;
use crate::translator::hooks;
use serde_json::{Value, json};
use std::path::Path;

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
    let (tool, tool_input) = translate(tool_call)?;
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
    let call = HookCall {
        session_id: required(&input, "conversationId")?,
        transcript_path: Path::new(input["transcriptPath"].as_str().unwrap_or_default()),
        cwd: Path::new(required(&input, "cwd")?),
        permission_mode: "",
        tool_use_id: tool_call["id"].as_str().unwrap_or_default(),
        tool,
        input: &tool_input,
    };
    let mut message = None;
    let verdict = Hooks::run_translator(&command, timeout, &call, event, &mut message)
        .map_err(|error| format!("Hook startet nicht ({error})."))?;
    let reason = match verdict {
        HookVerdict::Deny(reason) => Some(reason),
        HookVerdict::Ask => Some(ASK_REASON.into()),
        HookVerdict::Allow | HookVerdict::None => None,
    };
    if event == "PreToolUse" {
        if let Some(reason) = reason {
            return Err(reason);
        }
    } else {
        // agy kann das Ergebnis nur ersetzen. Die ursprüngliche Ausgabe muss erhalten bleiben.
        let feedback = message
            .into_iter()
            .chain(reason)
            .collect::<Vec<_>>()
            .join("\n");
        if !feedback.is_empty() {
            let result = input["result"].as_str().unwrap_or_default();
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

fn translate(call: &Value) -> Result<(&'static str, Value), String> {
    let args = &call["args"];
    let file = || required(args, "Path").map(|_| path(&args["Path"]));
    Ok(match required(call, "name")? {
        "run_command" => (
            POWERSHELL_TOOL,
            json!({"command":required(args,"CommandLine")?}),
        ),
        "write_file" => (
            "Write",
            json!({"file_path":file()?, "content":required(args,"Content")?}),
        ),
        "edit_file" => (
            "Edit",
            json!({"file_path":file()?, "old_string":required(args,"Target")?, "new_string":required(args,"Replacement")?}),
        ),
        _ => return Err("Unbekanntes Werkzeug im Gemini-Hook.".into()),
    })
}
