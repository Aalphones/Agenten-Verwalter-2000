//! Die Zeilen, die der Verwalter an die Standardeingabe eines Übersetzers schreibt: Nachrichten,
//! Steueranfragen und Antworten auf Rückfragen (Kontrakt aus ADR 017).
use serde_json::Value;

use crate::agents::event::{Effort, Mode};
use crate::standalone::args;

const BYTE_ORDER_MARK: char = '\u{feff}';

pub enum Line {
    /// `message.content` einer `user`-Zeile.
    User(Value),
    Control {
        id: String,
        control: Control,
    },
    /// Antwort auf eine Rückfrage; `response` ist bei einem Fehler `Value::Null`.
    Answer {
        id: String,
        response: Value,
    },
}

/// Eine Steueranfrage. `None` in einem Wert: er fehlt oder ist unbekannt.
pub enum Control {
    Interrupt,
    SetMode(Option<Mode>),
    SetModel(Option<String>),
    SetEffort(Option<Effort>),
    ContextUsage,
    McpStatus,
    McpReconnect,
    /// Der Name des Servers.
    McpAuthenticate(Option<String>),
    McpToggle,
    /// Trägt den `subtype` der Anfrage.
    Unknown(String),
}

/// `None` bei Zeilen, die niemand beantworten kann; der Grund steht dann auf stderr.
pub fn parse(line: &str) -> Option<Line> {
    // Manche Aufrufer (.NET-`Process`) schreiben ein Byte-Order-Mark vor die erste Zeile.
    let line = line.trim_start_matches(BYTE_ORDER_MARK);
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        eprintln!("Zeile ist kein JSON, überlesen");
        return None;
    };
    match value.get("type").and_then(Value::as_str) {
        Some("user") => match value.pointer("/message/content") {
            Some(content) => Some(Line::User(content.clone())),
            None => {
                eprintln!("user-Zeile ohne message.content, überlesen");
                None
            }
        },
        Some("control_request") => Some(control_request(&value)),
        Some("control_response") => answer(&value),
        other => {
            eprintln!("Unbekannte Zeile, überlesen: {other:?}");
            None
        }
    }
}

fn control_request(value: &Value) -> Line {
    let request = value.get("request").unwrap_or(&Value::Null);
    let text = |key: &str| request.get(key).and_then(Value::as_str);
    let control = match text("subtype").unwrap_or_default() {
        "interrupt" => Control::Interrupt,
        "set_permission_mode" => Control::SetMode(text("mode").and_then(args::mode_from_cli)),
        "set_model" => Control::SetModel(text("model").map(str::to_owned)),
        "set_effort" => Control::SetEffort(text("effort").and_then(args::effort_from_cli)),
        "get_context_usage" => Control::ContextUsage,
        "mcp_status" => Control::McpStatus,
        "mcp_reconnect" => Control::McpReconnect,
        "mcp_authenticate" => Control::McpAuthenticate(text("serverName").map(str::to_owned)),
        "mcp_toggle" => Control::McpToggle,
        other => Control::Unknown(other.to_owned()),
    };
    Line::Control {
        id: request_id(value),
        control,
    }
}

fn answer(value: &Value) -> Option<Line> {
    let response = value.get("response")?;
    let is_success = response.get("subtype").and_then(Value::as_str) == Some("success");
    // Eine Antwort mit Fehler gilt als Absage: der Agent soll weiterarbeiten können.
    let body = if is_success {
        response.get("response").cloned().unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    Some(Line::Answer {
        id: request_id(response),
        response: body,
    })
}

fn request_id(value: &Value) -> String {
    value
        .get("request_id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}
