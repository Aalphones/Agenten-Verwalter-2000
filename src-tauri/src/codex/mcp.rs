//! MCP unter Codex (ADR 079): Codex verbindet die Server selbst. Der Übersetzer gibt ihm die aus
//! `translator::mcp` über `config.mcp_servers` und überträgt, was Codex zu ihrem Stand meldet.
use std::collections::HashMap;
use std::path::Path;

use serde_json::{Map, Value, json};

use super::{MCP_ACCESS_VARIABLE, MCP_OFF_VARIABLE};
use crate::standalone::args::AgentArgs;
use crate::standalone::mcp::config::{ServerConfig, Transport};
use crate::translator::mcp::{McpStatus, State};

pub const STATUS_NOTIFICATION: &str = "mcpServer/startupStatus/updated";
/// Meldet das Ende einer Anmeldung bei einem Server (`mcpServer/oauth/login`).
pub const LOGIN_NOTIFICATION: &str = "mcpServer/oauthLogin/completed";
const CANCELLED: &str = "Codex hat den Start abgebrochen.";
const NO_REASON: &str = "Codex nennt keinen Grund.";

/// Die Server der Session mit dem Zugang und der Aus-Liste, die der Verwalter Codex mitgibt.
pub fn load(home: &Path, cwd: &Path, args: &AgentArgs) -> McpStatus {
    McpStatus::load(home, cwd, args, MCP_ACCESS_VARIABLE, MCP_OFF_VARIABLE)
}

/// Werkzeugnamen je Server aus der Antwort auf `mcpServerStatus/list`; Einträge ohne `name`
/// fallen weg.
pub fn tools_by_server(response: &Value) -> HashMap<String, Vec<String>> {
    let servers = response.get("data").and_then(Value::as_array);
    servers
        .into_iter()
        .flatten()
        .filter_map(|server: &Value| {
            let name = server.get("name")?.as_str()?.to_owned();
            let tools = server.get("tools")?.as_object()?;
            Some((name, tools.keys().cloned().collect()))
        })
        .collect()
}

/// Die Anmeldeadresse aus der Antwort auf `mcpServer/oauth/login`, im Format der Antwort der
/// Claude-Kommandozeile auf `mcp_authenticate`.
pub fn login_reply(response: &Value) -> Option<Value> {
    let url = response.get("authorizationUrl")?.as_str()?;
    Some(json!({ "requiresUserAction": true, "authUrl": url, "callbackExpected": true }))
}

/// Übernimmt die Angaben aus `mcpServer/startupStatus/updated`. Server, die nur Codex kennt
/// (`codex_apps`, `config.toml`), stehen nicht in `status` und bleiben außen vor.
pub fn apply_startup_status(status: &mut McpStatus, params: &Value) {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return;
    };
    let state = match params.get("status").and_then(Value::as_str) {
        Some("starting") => State::Pending,
        Some("ready") => State::Connected,
        Some("failed") => {
            let error = params.get("error").and_then(Value::as_str);
            State::Failed(error.unwrap_or(NO_REASON).to_owned())
        }
        Some("cancelled") => State::Failed(CANCELLED.to_owned()),
        _ => return,
    };
    status.set_state(name, state);
}

/// `config.mcp_servers` für `thread/start` und `thread/resume`; `None` ohne Server.
pub fn servers_config(status: &McpStatus) -> Option<Value> {
    let entries: Map<String, Value> = status
        .enabled_servers()
        .filter_map(|config: &ServerConfig| {
            let entry = codex_entry(&config.transport)?;
            Some((config.name.clone(), entry))
        })
        .collect();
    (!entries.is_empty()).then(|| Value::Object(entries))
}

/// Der Eintrag in der Schreibweise von Codex; `None`, was sich nicht verbinden lässt.
fn codex_entry(transport: &Transport) -> Option<Value> {
    match transport {
        Transport::Stdio { command, args, env } => {
            Some(json!({ "command": command, "args": args, "env": object(env) }))
        }
        Transport::Http { url, headers, .. } => {
            Some(json!({ "url": url, "http_headers": object(headers) }))
        }
        Transport::Unsupported(_) => None,
    }
}

fn object(pairs: &[(String, String)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(key, value): &(String, String)| (key.clone(), json!(value)))
        .collect()
}
