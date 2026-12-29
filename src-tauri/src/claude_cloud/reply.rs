//! Die Antwort des Cloud-Modells im Anthropic-Format, als eine Nachricht oder als Ereignisfolge.
use serde_json::{Value, json};
use uuid::Uuid;

use crate::standalone::llm::{Completion, ToolCall};

/// Claude Code schickt Denkblöcke nur mit Signatur zurück; niemand prüft sie.
const THINKING_SIGNATURE: &str = "verwalter";

pub(super) fn message(completion: &Completion, model: &str, with_thinking: bool) -> Value {
    let mut content: Vec<Value> = Vec::new();
    if with_thinking && !completion.reasoning.is_empty() {
        content.push(json!({
            "type": "thinking",
            "thinking": completion.reasoning,
            "signature": THINKING_SIGNATURE,
        }));
    }
    if !completion.text.is_empty() || completion.tool_calls.is_empty() {
        content.push(json!({ "type": "text", "text": completion.text }));
    }
    content.extend(completion.tool_calls.iter().map(tool_use));
    json!({
        "id": format!("msg_{}", Uuid::new_v4().simple()),
        "type": "message",
        "role": "assistant",
        "model": model,
        "content": content,
        "stop_reason": stop_reason(completion),
        "stop_sequence": null,
        "usage": usage(completion),
    })
}

fn tool_use(call: &ToolCall) -> Value {
    let arguments = call.arguments.trim();
    let input = match serde_json::from_str::<Value>(arguments) {
        Ok(input) if input.is_object() => input,
        _ if arguments.is_empty() => json!({}),
        // Claude Code weist das unbekannte Feld ab, und das Modell sieht seinen eigenen Fehler.
        _ => json!({ "invalid_json_arguments": arguments }),
    };
    json!({ "type": "tool_use", "id": call.id, "name": call.name, "input": input })
}

fn stop_reason(completion: &Completion) -> &'static str {
    match completion.finish_reason.as_deref() {
        Some("length") => "max_tokens",
        _ if !completion.tool_calls.is_empty() => "tool_use",
        _ => "end_turn",
    }
}

/// Anthropic zählt gelesene und geschriebene Cache-Tokens neben der Eingabe, OpenAI darin.
fn usage(completion: &Completion) -> Value {
    let cache_read = completion.cache_read_tokens.unwrap_or_default();
    let cache_write = completion.cache_write_tokens.unwrap_or_default();
    json!({
        "input_tokens": completion
            .prompt_tokens
            .unwrap_or_default()
            .saturating_sub(cache_read)
            .saturating_sub(cache_write),
        "cache_read_input_tokens": cache_read,
        "cache_creation_input_tokens": cache_write,
        "output_tokens": completion.completion_tokens.unwrap_or_default(),
    })
}

pub(super) fn events(message: &Value) -> Vec<u8> {
    let mut stream = String::new();
    let mut start = message.clone();
    start["content"] = json!([]);
    start["stop_reason"] = Value::Null;
    start["usage"]["output_tokens"] = Value::from(0);
    push_event(
        &mut stream,
        &json!({ "type": "message_start", "message": start }),
    );
    for (index, block) in message["content"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let (empty, deltas) = split_block(block);
        push_event(
            &mut stream,
            &json!({ "type": "content_block_start", "index": index, "content_block": empty }),
        );
        for delta in deltas {
            push_event(
                &mut stream,
                &json!({ "type": "content_block_delta", "index": index, "delta": delta }),
            );
        }
        push_event(
            &mut stream,
            &json!({ "type": "content_block_stop", "index": index }),
        );
    }
    push_event(
        &mut stream,
        &json!({
            "type": "message_delta",
            "delta": { "stop_reason": message["stop_reason"], "stop_sequence": null },
            "usage": message["usage"],
        }),
    );
    push_event(&mut stream, &json!({ "type": "message_stop" }));
    stream.into_bytes()
}

/// Der leere Block, mit dem Anthropic beginnt, und die Stücke, die ihn füllen.
fn split_block(block: &Value) -> (Value, Vec<Value>) {
    let mut empty = block.clone();
    let deltas = match block["type"].as_str() {
        Some("thinking") => {
            empty["thinking"] = Value::from("");
            empty["signature"] = Value::from("");
            vec![
                json!({ "type": "thinking_delta", "thinking": block["thinking"] }),
                json!({ "type": "signature_delta", "signature": block["signature"] }),
            ]
        }
        Some("tool_use") => {
            empty["input"] = json!({});
            vec![json!({ "type": "input_json_delta", "partial_json": block["input"].to_string() })]
        }
        _ => {
            empty["text"] = Value::from("");
            vec![json!({ "type": "text_delta", "text": block["text"] })]
        }
    };
    (empty, deltas)
}

fn push_event(stream: &mut String, event: &Value) {
    let name = event["type"].as_str().unwrap_or_default();
    stream.push_str(&format!("event: {name}\ndata: {event}\n\n"));
}
