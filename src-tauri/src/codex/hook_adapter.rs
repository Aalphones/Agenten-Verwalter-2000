//! Übersetzt Shell- und Datei-Hooks zwischen Codex und Claude (ADR 079).
//! Ein optionales Argument nennt die Claude-Werkzeuge, für die der Datei-Hook gilt.
use crate::translator::hooks;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::standalone::hooks::{HookCall, HookVerdict, Hooks};
use crate::standalone::tools::{BASH_TOOL, POWERSHELL_TOOL};

/// Erstes Argument von `verwalter.exe`, das statt der App den Hook ausführt.
pub const SUBCOMMAND: &str = "codex-hook";
/// Codex nennt jeden Shell-Befehl `Bash`; die Hooks sollen die Shell sehen, in der er läuft.
const SHELL_TOOL: &str = if cfg!(windows) {
    POWERSHELL_TOOL
} else {
    BASH_TOOL
};
const ASK_REASON: &str = "Ein Hook verlangt eine Rückfrage. Aus einem Hook heraus kann Codex nicht \
                          fragen, deshalb ist der Befehl gesperrt.";
/// Zeichen, die PowerShell wie ein einfaches Anführungszeichen liest.
const POWERSHELL_QUOTES: [char; 5] = ['\'', '\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'];
const EXIT_ADAPTER_FAILED: i32 = 1;

/// Die Zeile, die Codex für einen Claude-Hook ausführt. Der Hook-Befehl reist als Base64, weil
/// PowerShell 5.1 Anführungszeichen in Argumenten an Programme verfälscht.
pub fn command_line(exe: &Path, command: &str, timeout: Duration, names: &str) -> String {
    let exe = exe.to_string_lossy();
    let encoded = hooks::encode(command);
    let seconds = timeout.as_secs();
    let names = if names.is_empty() {
        String::new()
    } else {
        format!(" '{names}'")
    };
    if cfg!(windows) {
        // `| Write-Output` ist nötig: auf ein Programm ohne Konsole (Release-Bau) wartet
        // PowerShell sonst nicht und verliert dessen Antwort — der Befehl liefe durch.
        let exe = powershell_quoted(&exe);
        format!("& '{exe}' {SUBCOMMAND} '{encoded}' {seconds}{names} | Write-Output")
    } else {
        let exe = exe.replace('\'', r"'\''");
        format!("'{exe}' {SUBCOMMAND} '{encoded}' {seconds}{names}")
    }
}

fn powershell_quoted(text: &str) -> String {
    text.chars()
        .flat_map(|character: char| {
            let repeats = if POWERSHELL_QUOTES.contains(&character) {
                2
            } else {
                1
            };
            std::iter::repeat_n(character, repeats)
        })
        .collect()
}

/// Gesperrt wird immer über JSON mit Exit 0: Exit 2 kommt durch PowerShell als 1 an, und das wertet
/// Codex als gescheiterten Hook, nach dem der Befehl läuft.
pub fn run(args: Vec<String>) -> i32 {
    let answer = match hook_answer(&args) {
        Err(error) if args.len() == 3 => Ok(Some(deny(&error))),
        result => result,
    };
    match answer {
        Ok(Some(answer)) => hooks::write_answer("Codex", &answer),
        Ok(None) => 0,
        Err(error) => {
            eprintln!("{error}");
            EXIT_ADAPTER_FAILED
        }
    }
}

/// Führt den Claude-Hook aus; `Some` mit dem Grund, wenn Codex den Befehl sperren soll.
fn hook_answer(args: &[String]) -> Result<Option<Value>, String> {
    let [encoded, seconds, names @ ..] = args else {
        return Err(format!(
            "{SUBCOMMAND} erwartet den Befehl in Base64 und das Zeitlimit in Sekunden"
        ));
    };
    let (command, timeout, input) = hooks::read_call("Codex", encoded, seconds)?;
    let field =
        |name: &str| -> &str { input.get(name).and_then(Value::as_str).unwrap_or_default() };
    let cwd = PathBuf::from(field("cwd"));
    let call = HookCall {
        session_id: field("session_id"),
        transcript_path: Path::new(field("transcript_path")),
        cwd: &cwd,
        permission_mode: field("permission_mode"),
        tool_use_id: field("tool_use_id"),
        tool: SHELL_TOOL,
        input: input.get("tool_input").unwrap_or(&Value::Null),
    };
    if let [names] = names {
        let event = field("hook_event_name");
        let post = event == "PostToolUse";
        let changes = input
            .pointer("/tool_input/command")
            .and_then(Value::as_str)
            .filter(|_| field("tool_name") == "apply_patch")
            .and_then(|patch| super::patch::changes(patch, &cwd));
        let Some(changes) = changes else {
            return Ok((!post).then(|| deny("Dateipfade im Patch sind nicht lesbar.")));
        };
        let started = Instant::now();
        let mut messages = Vec::new();
        let mut reasons = Vec::new();
        for change in changes {
            let matches = |tool: &str| names.split(',').any(|name| name == tool);
            let tool = if matches(change.tool) {
                change.tool
            } else if change.tool == "Edit" && matches("MultiEdit") {
                "MultiEdit"
            } else {
                continue;
            };
            let mut message = None;
            let remaining = timeout.saturating_sub(started.elapsed());
            let result = if remaining.is_zero() {
                HookVerdict::Deny("Zeitlimit des Hooks erreicht.".into())
            } else {
                Hooks::run_edit(
                    &command,
                    remaining,
                    &HookCall {
                        tool,
                        input: &change.input,
                        ..call
                    },
                    event,
                    &mut message,
                )
            };
            if let Some(message) = message
                && !messages.contains(&message)
            {
                messages.push(message);
            }
            let reason = match result {
                HookVerdict::Deny(reason) => reason,
                HookVerdict::Ask => ASK_REASON.into(),
                _ => continue,
            };
            let reason = format!(
                "{}: {reason}",
                change.input["file_path"].as_str().unwrap_or_default()
            );
            if !post {
                return Ok(Some(deny(&reason)));
            }
            reasons.push(reason);
        }
        let mut answer = json!({});
        if !messages.is_empty() {
            answer["systemMessage"] = json!(messages.join("\n"));
        }
        if !reasons.is_empty() {
            answer["decision"] = json!("block");
            answer["reason"] = json!(reasons.join("\n"));
        }
        return Ok(Some(answer));
    }
    let hook = Hooks::single(command, timeout);
    match hook.pre_tool_use(&call, &AtomicBool::new(false)) {
        HookVerdict::Deny(reason) => Ok(Some(deny(&reason))),
        HookVerdict::Ask => Ok(Some(deny(ASK_REASON))),
        HookVerdict::Allow | HookVerdict::None => Ok(None),
    }
}

fn deny(reason: &str) -> Value {
    json!({"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":reason}})
}
