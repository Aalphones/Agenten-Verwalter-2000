//! MCP unter Codex (ADR 079): Codex verbindet die Server selbst. Der Übersetzer gibt ihm die aus
//! `translator::mcp` über `config.mcp_servers` und überträgt, was Codex zu ihrem Stand meldet.
use std::collections::{BTreeMap, HashMap, HashSet};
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
const APPS_SERVER: &str = "codex_apps";

/// Die Server der Session mit dem Zugang und der Aus-Liste, die der Verwalter Codex mitgibt.
pub fn load(home: &Path, cwd: &Path, args: &AgentArgs) -> McpStatus {
    McpStatus::load(home, cwd, args, MCP_ACCESS_VARIABLE, MCP_OFF_VARIABLE)
}

#[derive(Default)]
pub struct Inventory {
    tools: HashMap<String, Vec<String>>,
    connectors: BTreeMap<String, Vec<String>>,
    apps: Vec<App>,
}

struct App {
    id: String,
    name: String,
    enabled: bool,
    callable: bool,
}

impl Inventory {
    /// Übernimmt nur Namen und Zuordnung der Werkzeuge aus einer Seite des Codex-Inventars.
    pub fn add_servers(&mut self, response: &Value) {
        let Some(servers) = response.get("data").and_then(Value::as_array) else {
            return;
        };
        for server in servers {
            let Some(name) = server.get("name").and_then(Value::as_str) else {
                continue;
            };
            let Some(tools) = server.get("tools").and_then(Value::as_object) else {
                continue;
            };
            self.tools
                .insert(name.to_owned(), tools.keys().cloned().collect());
            if name == APPS_SERVER {
                for (name, tool) in tools {
                    if let Some(id) = tool
                        .pointer("/_meta/connector_id")
                        .or_else(|| tool.pointer("/_meta/connectorId"))
                        .and_then(Value::as_str)
                    {
                        self.connectors
                            .entry(id.to_owned())
                            .or_default()
                            .push(name.clone());
                    }
                }
            }
        }
    }

    pub fn set_apps(&mut self, response: &Value) {
        let Some(apps) = response.get("apps").and_then(Value::as_array) else {
            return;
        };
        self.apps = apps
            .iter()
            .filter_map(|app| {
                let id = app.get("id")?.as_str()?;
                let name = app
                    .get("runtimeName")
                    .and_then(Value::as_str)
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or(id);
                Some(App {
                    id: id.to_owned(),
                    name: name.to_owned(),
                    enabled: app.get("enabled")?.as_bool()?,
                    callable: app.get("callable")?.as_bool()?,
                })
            })
            .collect();
    }

    /// ChatGPT-Verbindungen gehören dem Konto und werden als fest eingebundene Zeilen angezeigt.
    pub fn reply(&self, status: &McpStatus) -> Value {
        let mut reply = status.reply(&self.tools);
        let Some(servers) = reply.get_mut("mcpServers").and_then(Value::as_array_mut) else {
            return reply;
        };
        let mut names: HashSet<String> = servers
            .iter()
            .filter_map(|server| server.get("name")?.as_str().map(str::to_owned))
            .collect();
        let mut app_ids = HashSet::new();
        for app in &self.apps {
            if !app_ids.insert(app.id.as_str()) {
                continue;
            }
            let state = match (app.enabled, app.callable) {
                (false, _) => "disabled",
                (true, true) => "connected",
                (true, false) => "unknown",
            };
            let tools = self.connectors.get(&app.id).map_or(&[][..], Vec::as_slice);
            add_app(servers, &mut names, &app.name, &app.id, state, tools);
        }
        // Ältere Codex-Versionen liefern die Verbindungen nur in den Werkzeug-Metadaten.
        for (id, tools) in &self.connectors {
            if !app_ids.contains(id.as_str()) {
                add_app(servers, &mut names, id, id, "connected", tools);
            }
        }
        reply
    }
}

fn add_app(
    servers: &mut Vec<Value>,
    names: &mut HashSet<String>,
    name: &str,
    id: &str,
    state: &str,
    tools: &[String],
) {
    let mut name = name.to_owned();
    while !names.insert(name.clone()) {
        name.push_str(&format!(" ({id})"));
    }
    let tools: Vec<Value> = tools.iter().map(|name| json!({ "name": name })).collect();
    servers.push(json!({ "name": name, "scope": "chatgpt", "status": state, "tools": tools }));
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
