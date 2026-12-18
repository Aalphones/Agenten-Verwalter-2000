//! MCP unter Codex (ADR 079): Codex verbindet die Server selbst. Der Übersetzer gibt ihm über
//! `config.mcp_servers` dieselben, die der autarke Agent aus der Claude-Konfiguration liest, und
//! merkt sich ihren Stand für `mcp_status`.
//!
//! Die Einträge enthalten Zugangsdaten (Umgebung, Header): sie gehen nur an Codex, nie ins
//! Protokoll und nie in die Antwort an den Verwalter.
use std::collections::{HashMap, HashSet};
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::{MCP_ACCESS_VARIABLE, MCP_OFF_VARIABLE};
use crate::standalone::args::AgentArgs;
use crate::standalone::mcp::config::{self, ServerConfig, Transport};
use crate::standalone::settings;

pub const STATUS_NOTIFICATION: &str = "mcpServer/startupStatus/updated";
/// Meldet das Ende einer Anmeldung bei einem Server (`mcpServer/oauth/login`).
pub const LOGIN_NOTIFICATION: &str = "mcpServer/oauthLogin/completed";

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
/// Name des Zugangs, den der Verwalter je Session anlegt (ADR 046).
const ACCESS_SERVER: &str = "verwalter";
const CANCELLED: &str = "Codex hat den Start abgebrochen.";
const NO_REASON: &str = "Codex nennt keinen Grund.";

enum State {
    Pending,
    Connected,
    Failed(String),
    Disabled,
}

struct Server {
    config: ServerConfig,
    state: State,
}

impl Server {
    fn new(config: ServerConfig, switched_off: &HashSet<String>) -> Server {
        let state = if switched_off.contains(&config.name) {
            State::Disabled
        } else if let Transport::Unsupported(reason) = &config.transport {
            State::Failed(reason.clone())
        } else {
            State::Pending
        };
        Server { config, state }
    }
}

/// Die Server der Session in der Reihenfolge der Konfiguration, mit ihrem Stand.
pub struct McpStatus {
    servers: Vec<Server>,
    has_access: bool,
}

impl McpStatus {
    /// Dieselben Quellen wie beim autarken Agenten. Abgeschaltet ist, was eine von drei Listen
    /// nennt: die des autarken Agenten, `disabledMcpServers` des Arbeitsordners und „überall aus“.
    pub fn load(home: &Path, cwd: &Path, args: &AgentArgs) -> McpStatus {
        let access = access_file();
        // Die Datei des Zugangs zuerst: sonst überdeckte ein gleichnamiger Server aus der
        // `.mcp.json` eines Repositories den Zugang — und liefe wie er ohne Rückfrage.
        let files: Vec<PathBuf> = access.iter().chain(&args.mcp_configs).cloned().collect();
        let settings_files = settings::files(home, cwd, &args.add_dirs);
        let mut switched_off = config::switched_off(home, cwd);
        switched_off.extend(off_everywhere());
        let servers = config::load(home, cwd, &files, &settings_files)
            .into_iter()
            .map(|config: ServerConfig| Server::new(config, &switched_off))
            .collect();
        McpStatus {
            servers,
            has_access: access.is_some(),
        }
    }

    /// `config.mcp_servers` für `thread/start` und `thread/resume`; `None` ohne Server.
    pub fn servers_config(&self) -> Option<Value> {
        let entries: Map<String, Value> = self
            .servers
            .iter()
            .filter(|server: &&Server| !matches!(server.state, State::Disabled))
            .filter_map(|server: &Server| {
                let entry = codex_entry(&server.config.transport)?;
                Some((server.config.name.clone(), entry))
            })
            .collect();
        (!entries.is_empty()).then(|| Value::Object(entries))
    }

    /// Übernimmt die Angaben aus `mcpServer/startupStatus/updated`. Server, die nicht aus dieser
    /// Konfiguration stammen (`codex_apps`, `config.toml`), und abgeschaltete bleiben außen vor.
    pub fn update(&mut self, params: &Value) {
        let name = params.get("name").and_then(Value::as_str);
        let Some(server) = self
            .servers
            .iter_mut()
            .find(|server: &&mut Server| Some(server.config.name.as_str()) == name)
        else {
            return;
        };
        if matches!(server.state, State::Disabled) {
            return;
        }
        server.state = match params.get("status").and_then(Value::as_str) {
            Some("starting") => State::Pending,
            Some("ready") => State::Connected,
            Some("failed") => {
                let error = params.get("error").and_then(Value::as_str);
                State::Failed(error.unwrap_or(NO_REASON).to_owned())
            }
            Some("cancelled") => State::Failed(CANCELLED.to_owned()),
            _ => return,
        };
    }

    /// Antwort auf `mcp_status` im Format der Claude-Kommandozeile. Die Werkzeugnamen liefert
    /// `mcpServerStatus/list` (`tools_of`, je Servername); fehlt die Abfrage, bleiben sie leer.
    pub fn reply(&self, tools_of: &HashMap<String, Vec<String>>) -> Value {
        let entries: Vec<Value> = self
            .servers
            .iter()
            .map(|server: &Server| {
                let mut entry = status_entry(server);
                if let Some(names) = tools_of.get(&server.config.name) {
                    let tools: Vec<Value> = names
                        .iter()
                        .map(|name: &String| json!({ "name": name }))
                        .collect();
                    entry["tools"] = Value::Array(tools);
                }
                entry
            })
            .collect();
        json!({ "mcpServers": entries })
    }

    /// Werkzeuge des Verwalter-Zugangs laufen ohne Rückfrage, wie unter Claude durch die
    /// Freigabe-Regel — nur wenn der Verwalter den Zugang mitgegeben hat.
    pub fn is_access_server(&self, name: &str) -> bool {
        self.has_access && name == ACCESS_SERVER
    }
}

fn status_entry(server: &Server) -> Value {
    let mut entry = json!({
        "name": server.config.name,
        "scope": server.config.scope,
        "config": server.config.public_config(),
    });
    let status = match &server.state {
        State::Pending => "pending",
        State::Connected => "connected",
        State::Failed(error) => {
            entry["error"] = json!(error);
            "failed"
        }
        State::Disabled => "disabled",
    };
    entry["status"] = json!(status);
    entry
}

/// Der Eintrag in der Schreibweise von Codex; `None`, was sich nicht verbinden lässt.
fn codex_entry(transport: &Transport) -> Option<Value> {
    match transport {
        Transport::Stdio { command, args, env } => {
            Some(json!({ "command": command, "args": args, "env": object(env) }))
        }
        Transport::Http { url, headers } => {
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

fn access_file() -> Option<PathBuf> {
    env::var_os(MCP_ACCESS_VARIABLE)
        .filter(|value: &OsString| !value.is_empty())
        .map(PathBuf::from)
}

fn off_everywhere() -> Vec<String> {
    env::var(MCP_OFF_VARIABLE)
        .ok()
        .and_then(|text: String| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}
