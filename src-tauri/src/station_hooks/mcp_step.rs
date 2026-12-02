//! `mcp`-Schritte: ein Werkzeug-Aufruf an einen eingerichteten MCP-Server des Repositories.
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use serde_json::Value;

use super::Failure;
use crate::standalone::mcp::client::McpClient;
use crate::standalone::mcp::config::{self, ServerConfig};

/// Die Server-Verbindungen eines Hook-Laufs in einem Repository: je Server eine, erst beim
/// ersten Aufruf geöffnet, am Ende (oder beim Verwerfen) geschlossen.
pub struct McpSession {
    home: PathBuf,
    repo: PathBuf,
    loaded: Option<Loaded>,
    clients: HashMap<String, McpClient>,
}

struct Loaded {
    servers: Vec<ServerConfig>,
    switched_off: HashSet<String>,
}

impl McpSession {
    pub fn new(home: Option<&Path>, repo: &Path) -> McpSession {
        McpSession {
            home: home.map(Path::to_path_buf).unwrap_or_default(),
            repo: repo.to_path_buf(),
            loaded: None,
            clients: HashMap::new(),
        }
    }

    /// Text des Ergebnisses; `isError` des Servers ist ein Fehlschlag mit dem Text als Grund.
    pub fn call(
        &mut self,
        server: &str,
        tool: &str,
        arguments: &Value,
        cancel: &AtomicBool,
    ) -> Result<String, Failure> {
        let client = self.client_for(server, cancel)?;
        match client.call(tool, arguments, cancel) {
            Ok((text, false)) => Ok(text),
            Ok((text, true)) => Err(Failure {
                reason: first_line(&text),
                detail: text,
            }),
            Err(error) => Err(Failure {
                reason: error,
                detail: String::new(),
            }),
        }
    }

    pub fn close(&mut self) {
        for (_, client) in self.clients.drain() {
            client.close();
        }
    }

    fn client_for(&mut self, server: &str, cancel: &AtomicBool) -> Result<&McpClient, Failure> {
        if !self.clients.contains_key(server) {
            let client = self.connect(server, cancel)?;
            self.clients.insert(server.to_owned(), client);
        }
        Ok(&self.clients[server])
    }

    fn connect(&mut self, server: &str, cancel: &AtomicBool) -> Result<McpClient, Failure> {
        let loaded = self
            .loaded
            .get_or_insert_with(|| load(&self.home, &self.repo));
        let fail = |reason: String| Failure {
            reason,
            detail: String::new(),
        };
        let Some(configuration) = loaded
            .servers
            .iter()
            .find(|candidate: &&ServerConfig| candidate.name == server)
        else {
            return Err(fail(format!("Server {server} nicht eingerichtet")));
        };
        if loaded.switched_off.contains(server) {
            return Err(fail(format!("Server {server} ist ausgeschaltet")));
        }
        McpClient::connect_in(configuration, Some(&self.repo), cancel)
            .map_err(|error: String| fail(format!("Server {server} nicht erreichbar: {error}")))
    }
}

impl Drop for McpSession {
    fn drop(&mut self) {
        self.close();
    }
}

fn load(home: &Path, repo: &Path) -> Loaded {
    let settings_files = [
        repo.join(".claude").join("settings.json"),
        repo.join(".claude").join("settings.local.json"),
    ];
    Loaded {
        servers: config::load(home, repo, &[], &settings_files),
        switched_off: config::switched_off(home, repo),
    }
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().to_owned()
}
