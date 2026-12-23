//! `codex app-server` als Gegenstelle des Übersetzer-Rahmens: Start und Begrüßung.
use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::translator::rpc::{Peer, RpcClient};

const INITIALIZE_TIMEOUT: Duration = Duration::from_secs(20);

pub fn peer(exe: &Path) -> Peer {
    Peer {
        exe: exe.to_path_buf(),
        args: vec!["app-server".to_owned()],
        name: "Codex",
        // Codex spricht JSON-RPC ohne `"jsonrpc"`-Feld.
        sends_version: false,
        env: Vec::new(),
    }
}

/// Die Begrüßung, ohne die Codex keine weitere Anfrage annimmt.
pub fn initialize(rpc: &RpcClient) -> Result<(), String> {
    rpc.call(
        "initialize",
        json!({
            "clientInfo": { "name": "verwalter", "version": env!("CARGO_PKG_VERSION") },
        }),
        INITIALIZE_TIMEOUT,
    )?;
    rpc.notify("initialized", Value::Null)
        .map_err(|error: io::Error| format!("initialized: {error}"))
}
