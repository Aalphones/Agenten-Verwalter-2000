//! Verdichten: ein Verlauf, der das Fenster füllt, wird bis auf den laufenden Turn durch eine
//! Zusammenfassung des Modells ersetzt.
use std::sync::{Arc, atomic::AtomicBool};

use serde_json::{Value, json};

use super::content;
use super::llm::{self, ChatRequest, LlmError, Target};

const SUMMARY_SYSTEM_PROMPT: &str = "You compress a coding session so that work can continue. Write a summary with these headings: Task, Decisions, Files touched, Current state, Next steps, Open questions. At most 1 500 words.";
const SUMMARY_REQUEST: &str = "Summarize the conversation above.";
const SUMMARY_PREFIX: &str = "Summary of the earlier conversation (compacted):\n\n";
const SUMMARY_ACKNOWLEDGEMENT: &str = "Understood — continuing from the summary.";
/// So viel behält ein Werkzeug-Ergebnis, wenn es nichts zum Zusammenfassen gibt und nur Kürzen hilft.
const TOOL_RESULT_KEPT_CHARS: usize = 2_000;
const TOOL_RESULT_CUT_NOTE: &str = "\n… gekürzt beim Verdichten";
const TOOL_ROLE: &str = "tool";

/// `messages` ist der Verlauf ohne Systemprompt. Der laufende Turn — alles ab der letzten
/// Benutzer-Nachricht eines Menschen, samt Werkzeug-Aufrufen und -Ergebnissen — bleibt wörtlich
/// erhalten; alles davor fasst das Modell zusammen. Gibt es davor nichts, kürzt das Verdichten
/// stattdessen die Werkzeug-Ergebnisse des Turns. `focus` ist ein Schwerpunkt für die
/// Zusammenfassung.
pub(crate) fn compact(
    target: &Target,
    model: &str,
    messages: &[Value],
    cancel: &Arc<AtomicBool>,
    focus: Option<&str>,
) -> Result<Vec<Value>, LlmError> {
    let turn_start = messages.iter().rposition(content::starts_turn).unwrap_or(0);
    let (head, tail) = messages.split_at(turn_start);
    if head.is_empty() {
        return Ok(tail.iter().map(shortened_tool_result).collect());
    }
    let summary = summarize(target, model, head, cancel, focus)?;
    let mut compacted: Vec<Value> = vec![
        json!({ "role": "user", "content": format!("{SUMMARY_PREFIX}{summary}") }),
        json!({ "role": "assistant", "content": SUMMARY_ACKNOWLEDGEMENT }),
    ];
    compacted.extend(tail.iter().cloned());
    Ok(compacted)
}

fn summarize(
    target: &Target,
    model: &str,
    head: &[Value],
    cancel: &Arc<AtomicBool>,
    focus: Option<&str>,
) -> Result<String, LlmError> {
    let mut request_messages: Vec<Value> =
        vec![json!({ "role": "system", "content": SUMMARY_SYSTEM_PROMPT })];
    for message in head {
        let mut plain = content::without_images(message);
        content::remove_reasoning(&mut plain);
        content::push_merged(&mut request_messages, &plain);
    }
    let request_text = match focus.map(str::trim) {
        Some(focus) if !focus.is_empty() => format!("{SUMMARY_REQUEST} Focus on: {focus}"),
        _ => SUMMARY_REQUEST.to_owned(),
    };
    content::push_merged(
        &mut request_messages,
        &json!({ "role": "user", "content": request_text }),
    );
    let request = ChatRequest {
        target,
        model,
        messages: &request_messages,
        tools: &[],
        tool_choice: None,
        response_format: None,
    };
    let completion = llm::complete(&request, cancel)?;
    let summary = completion.text.trim();
    if summary.is_empty() {
        return Err(LlmError::Failed(
            "Das Modell lieferte keine Zusammenfassung".to_owned(),
        ));
    }
    Ok(summary.to_owned())
}

fn shortened_tool_result(message: &Value) -> Value {
    let is_tool_result = message.get("role").and_then(Value::as_str) == Some(TOOL_ROLE);
    let Some(text) = message.get("content").and_then(Value::as_str) else {
        return message.clone();
    };
    if !is_tool_result || text.chars().count() <= TOOL_RESULT_KEPT_CHARS {
        return message.clone();
    }
    let kept: String = text.chars().take(TOOL_RESULT_KEPT_CHARS).collect();
    let mut shortened = message.clone();
    shortened["content"] = Value::from(format!("{kept}{TOOL_RESULT_CUT_NOTE}"));
    shortened
}
