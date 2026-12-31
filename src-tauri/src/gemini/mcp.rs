//! MCP unter Gemini (ADR 103): `agy` verbindet die Server selbst. Der Übersetzer gibt ihm die aus
//! `translator::mcp` mit `session/new` und `session/resume`.
//!
//! Die Einträge enthalten Zugangsdaten: sie gehen nur an `agy`; `redacted` hält sie aus den
//! Fehlersätzen, die der Übersetzer von dort weiterreicht.
use std::path::Path;

use serde_json::{Value, json};

use super::{MCP_ACCESS_VARIABLE, MCP_OFF_VARIABLE};
use crate::standalone::args::AgentArgs;
use crate::standalone::mcp::config::{ServerConfig, Transport};
use crate::translator::mcp::McpStatus;

/// Name des Zugangs, den der Verwalter je Session anlegt (ADR 046).
pub const ACCESS_SERVER: &str = "verwalter";
/// Kürzere Werte (`1`, `true`) sind keine Zugangsdaten und zerlegten nur den Satz.
const MIN_SECRET_LENGTH: usize = 6;
const MASK: &str = "***";

/// Die Server der Session mit dem Zugang und der Aus-Liste, die der Verwalter mitgibt.
pub fn load(home: &Path, cwd: &Path, args: &AgentArgs) -> McpStatus {
    McpStatus::load(home, cwd, args, MCP_ACCESS_VARIABLE, MCP_OFF_VARIABLE)
}

/// `mcpServers` in der Schreibweise des Agent Client Protocol; was sich nicht verbinden lässt, fehlt.
pub fn servers(status: &McpStatus) -> Vec<Value> {
    status
        .enabled_servers()
        .filter_map(acp_entry)
        .collect::<Vec<Value>>()
}

/// Ohne diesen Eintrag liest der Agent erst eine Beschreibungsdatei, bevor er ein Werkzeug nutzt.
/// Andere Server bleiben beim sparsamen Weg.
pub fn eager_servers(status: &McpStatus) -> Vec<&str> {
    status
        .enabled_servers()
        .map(|config: &ServerConfig| config.name.as_str())
        .filter(|name: &&str| status.is_access_server(name))
        .collect()
}

/// `text` ohne die Werte aus Umgebung und Headern der Server.
pub fn redacted(status: &McpStatus, text: &str) -> String {
    status
        .enabled_servers()
        .flat_map(|config: &ServerConfig| match &config.transport {
            Transport::Stdio { env, .. } => env.as_slice(),
            Transport::Http { headers, .. } => headers.as_slice(),
            Transport::Unsupported(_) => &[],
        })
        .map(|(_, value): &(String, String)| value.as_str())
        .filter(|value: &&str| value.len() >= MIN_SECRET_LENGTH)
        .fold(text.to_owned(), |text: String, secret: &str| {
            text.replace(secret, MASK)
        })
}

fn acp_entry(config: &ServerConfig) -> Option<Value> {
    match &config.transport {
        Transport::Stdio { command, args, env } => Some(json!({
            "name": config.name, "command": command, "args": args, "env": pairs(env)
        })),
        Transport::Http { url, headers, .. } => Some(json!({
            "type": "http", "name": config.name, "url": url, "headers": pairs(headers)
        })),
        Transport::Unsupported(_) => None,
    }
}

fn pairs(entries: &[(String, String)]) -> Vec<Value> {
    entries
        .iter()
        .map(|(name, value): &(String, String)| json!({ "name": name, "value": value }))
        .collect()
}
