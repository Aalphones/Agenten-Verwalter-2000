//! Eine Anfrage im Anthropic-Format (`/v1/messages`) wird zur Anfrage im OpenAI-Format.
use serde_json::{Value, json};

use crate::standalone::content::{self, IMAGE_OMITTED_TEXT};

const SCHEMA_NAME: &str = "answer";
const DOCUMENT_OMITTED_TEXT: &str =
    "[Dokument weggelassen: das Cloud-Modell bekommt nur Text und Bilder]";

pub(super) struct Translated {
    pub messages: Vec<Value>,
    pub tools: Vec<Value>,
    pub tool_choice: Option<Value>,
    pub response_format: Option<Value>,
    pub is_stream: bool,
    /// Ohne angeforderten Denktext erwartet der Aufrufer nur Text.
    pub wants_thinking: bool,
}

pub(super) fn translate(body: &Value, has_vision: bool) -> Translated {
    let mut messages: Vec<Value> = Vec::new();
    let system = plain_text(&body["system"]);
    if !system.is_empty() {
        messages.push(json!({ "role": "system", "content": system }));
    }
    for message in body["messages"].as_array().into_iter().flatten() {
        let content = &message["content"];
        match message["role"].as_str() {
            Some("assistant") => push_assistant(&mut messages, content),
            // Nicht jede Chat-Vorlage nimmt eine Systemnachricht mitten im Verlauf an.
            Some("system") => content::push_merged(
                &mut messages,
                &json!({
                    "role": "user",
                    "content": format!(
                        "<system-reminder>\n{}\n</system-reminder>",
                        plain_text(content)
                    ),
                }),
            ),
            _ => push_user(&mut messages, content, has_vision),
        }
    }
    let thinking = body["thinking"]["type"].as_str();
    Translated {
        messages,
        tools: tools(&body["tools"]),
        tool_choice: tool_choice(&body["tool_choice"]),
        response_format: response_format(&body["output_config"]["format"]),
        is_stream: body["stream"].as_bool() == Some(true),
        wants_thinking: thinking.is_some_and(|kind: &str| kind != "disabled"),
    }
}

fn push_user(messages: &mut Vec<Value>, content: &Value, has_vision: bool) {
    let Some(blocks) = content.as_array() else {
        content::push_merged(messages, &content::user_message(content, has_vision));
        return;
    };
    // Werkzeug-Nachrichten tragen im OpenAI-Format keine Bilder: sie folgen hinter allen
    // Ergebnissen der Runde.
    let mut rest: Vec<Value> = Vec::new();
    for block in blocks {
        match block["type"].as_str() {
            Some("tool_result") => {
                let result = &block["content"];
                let images = result
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|part: &&Value| part["type"].as_str() == Some("image"));
                let mut text = plain_text(result);
                for image in images {
                    if has_vision {
                        rest.push(image.clone());
                    } else {
                        text.push_str(IMAGE_OMITTED_TEXT);
                    }
                }
                messages.push(json!({
                    "role": "tool",
                    "tool_call_id": block["tool_use_id"],
                    "content": text,
                }));
            }
            Some("document") => rest.push(json!({ "type": "text", "text": document_text(block) })),
            _ => rest.push(block.clone()),
        }
    }
    if rest.is_empty() {
        return;
    }
    let mut message = content::user_message(&Value::Array(rest), has_vision);
    let has_images = message["content"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|part: &Value| part["type"].as_str() != Some("text"));
    if !has_images {
        message["content"] = Value::from(plain_text(&message["content"]));
    }
    content::push_merged(messages, &message);
}

fn push_assistant(messages: &mut Vec<Value>, content: &Value) {
    let text = plain_text(content);
    let blocks = content.as_array().map_or(&[][..], Vec::as_slice);
    let calls: Vec<Value> = blocks
        .iter()
        .filter(|block: &&Value| block["type"].as_str() == Some("tool_use"))
        .map(|block: &Value| {
            json!({
                "id": block["id"],
                "type": "function",
                "function": { "name": block["name"], "arguments": block["input"].to_string() },
            })
        })
        .collect();
    let reasoning: String = blocks
        .iter()
        .filter_map(|block: &Value| block["thinking"].as_str())
        .collect();
    let mut message = json!({ "role": "assistant", "content": text });
    if !calls.is_empty() {
        if text.is_empty() {
            message["content"] = Value::Null;
        }
        message["tool_calls"] = Value::Array(calls);
    }
    content::set_reasoning(&mut message, &reasoning);
    messages.push(message);
}

/// Der Text eines Inhalts, der aus einer Zeichenkette oder aus Blöcken besteht.
fn plain_text(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.to_owned();
    }
    let texts: Vec<&str> = content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block: &&Value| block["type"].as_str() == Some("text"))
        .filter_map(|block: &Value| block["text"].as_str())
        .collect();
    texts.join("\n\n")
}

fn document_text(block: &Value) -> String {
    let source = &block["source"];
    if source["type"].as_str() == Some("text") {
        return source["data"].as_str().unwrap_or_default().to_owned();
    }
    DOCUMENT_OMITTED_TEXT.to_owned()
}

/// Werkzeuge ohne Schema führt Anthropic auf dem Server aus (Websuche); hier gibt es sie nicht.
fn tools(tools: &Value) -> Vec<Value> {
    tools
        .as_array()
        .into_iter()
        .flatten()
        .filter(|tool: &&Value| tool["input_schema"].is_object())
        .map(|tool: &Value| {
            json!({
                "type": "function",
                "function": {
                    "name": tool["name"],
                    "description": tool["description"].as_str().unwrap_or_default(),
                    "parameters": tool["input_schema"],
                },
            })
        })
        .collect()
}

fn tool_choice(choice: &Value) -> Option<Value> {
    match choice["type"].as_str()? {
        "any" => Some(Value::from("required")),
        "none" => Some(Value::from("none")),
        "tool" => {
            Some(json!({ "type": "function", "function": { "name": choice["name"].as_str()? } }))
        }
        _ => None,
    }
}

fn response_format(format: &Value) -> Option<Value> {
    (format["type"].as_str() == Some("json_schema")).then(|| {
        json!({
            "type": "json_schema",
            "json_schema": { "name": SCHEMA_NAME, "strict": true, "schema": format["schema"] },
        })
    })
}
