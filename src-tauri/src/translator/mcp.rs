//! Die MCP-Server einer Übersetzer-Session: dieselben, die der autarke Agent aus der
//! Claude-Konfiguration liest, mit ihrem Stand für `mcp_status`. Verbunden werden sie vom Agenten.
//!
//! Die Einträge enthalten Zugangsdaten (Umgebung, Header): sie gehen nur an den Agenten, nie ins
//! Protokoll und nie in die Antwort an den Verwalter.
use std::collections::{HashMap, HashSet};
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::mcp::oauth;
use crate::standalone::args::AgentArgs;
use crate::standalone::mcp::config::{self, ServerConfig, Transport, has_authorization};
use crate::standalone::settings;

/// Name des Zugangs, den der Verwalter je Session anlegt (ADR 046).
const ACCESS_SERVER: &str = "verwalter";
const MIN_SECRET_LENGTH: usize = 6;
const MASK: &str = "***";

pub enum State {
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
    fn new(mut config: ServerConfig, switched_off: &HashSet<String>) -> Server {
        let state = if switched_off.contains(&config.name) {
            State::Disabled
        } else if let Transport::Unsupported(reason) = &config.transport {
            State::Failed(reason.clone())
        } else {
            if let Transport::Http { url, headers, .. } = &mut config.transport
                && !has_authorization(headers)
                && let Some(token) = oauth::stored_bearer(url)
            {
                headers.push(("Authorization".to_owned(), format!("Bearer {token}")));
            }
            State::Pending
        };
        Server { config, state }
    }
}

/// Die Server der Session in der Reihenfolge der Konfiguration, mit ihrem Stand.
pub struct McpStatus {
    servers: Vec<Server>,
    has_access: bool,
    redactor: Redactor,
}

#[derive(Clone, Default)]
pub(crate) struct Redactor(Vec<String>);

impl Redactor {
    fn for_servers(servers: &[Server]) -> Self {
        let mut secrets = Vec::new();
        for server in servers
            .iter()
            .filter(|server| !matches!(server.state, State::Disabled))
        {
            let pairs = match &server.config.transport {
                Transport::Stdio { env, .. } => env,
                Transport::Http { headers, .. } => headers,
                Transport::Unsupported(_) => continue,
            };
            for (key, value) in pairs {
                if value.len() >= MIN_SECRET_LENGTH {
                    secrets.push(value.clone());
                }
                if key.eq_ignore_ascii_case("Authorization")
                    && let Some(token) = value.strip_prefix("Bearer ")
                    && !token.is_empty()
                {
                    secrets.push(token.to_owned());
                }
            }
        }
        secrets.sort_unstable_by_key(|secret| std::cmp::Reverse(secret.len()));
        Self(secrets)
    }

    pub(crate) fn redact(&self, text: &str) -> String {
        self.0
            .iter()
            .fold(text.to_owned(), |text, secret| text.replace(secret, MASK))
    }
}

impl McpStatus {
    /// Dieselben Quellen wie beim autarken Agenten. Abgeschaltet ist, was eine von drei Listen
    /// nennt: die des autarken Agenten, `disabledMcpServers` des Arbeitsordners und „überall aus“.
    /// `access_variable` nennt die Konfigurationsdatei des Zugangs der Session, `off_variable` die
    /// Liste „überall aus“ als JSON-Array.
    pub fn load(
        home: &Path,
        cwd: &Path,
        args: &AgentArgs,
        access_variable: &str,
        off_variable: &str,
    ) -> McpStatus {
        let access = access_file(access_variable);
        // Die Datei des Zugangs zuerst: sonst überdeckte ein gleichnamiger Server aus der
        // `.mcp.json` eines Repositories den Zugang — und liefe wie er ohne Rückfrage.
        let files: Vec<PathBuf> = access.iter().chain(&args.mcp_configs).cloned().collect();
        let settings_files = settings::files(home, cwd, &args.add_dirs);
        let mut switched_off = config::switched_off(home, cwd);
        switched_off.extend(off_everywhere(off_variable));
        let servers: Vec<Server> = config::load(home, cwd, &files, &settings_files)
            .into_iter()
            .map(|config: ServerConfig| Server::new(config, &switched_off))
            .collect();
        McpStatus {
            redactor: Redactor::for_servers(&servers),
            servers,
            has_access: access.is_some(),
        }
    }

    pub(crate) fn redactor(&self) -> &Redactor {
        &self.redactor
    }

    /// Die Server, die der Agent verbinden soll, also alle nicht abgeschalteten.
    pub fn enabled_servers(&self) -> impl Iterator<Item = &ServerConfig> {
        self.servers
            .iter()
            .filter(|server: &&Server| !matches!(server.state, State::Disabled))
            .map(|server: &Server| &server.config)
    }

    /// Der Stand, den der Agent für einen Server meldet. Server, die nicht aus dieser Konfiguration
    /// stammen, und abgeschaltete bleiben außen vor.
    pub fn set_state(&mut self, name: &str, state: State) {
        let Some(server) = self
            .servers
            .iter_mut()
            .find(|server: &&mut Server| server.config.name == name)
        else {
            return;
        };
        if !matches!(server.state, State::Disabled) {
            server.state = match state {
                State::Failed(error) => State::Failed(self.redactor.redact(&error)),
                other => other,
            };
        }
    }

    /// Antwort auf `mcp_status` im Format der Claude-Kommandozeile. `tools_of` nennt je Servername
    /// die Werkzeuge; fehlt ein Server dort, bleiben sie leer.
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

fn access_file(variable: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .filter(|value: &OsString| !value.is_empty())
        .map(PathBuf::from)
}

fn off_everywhere(variable: &str) -> Vec<String> {
    env::var(variable)
        .ok()
        .and_then(|text: String| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}
