//! Agent Client Protocol über das gemeinsame JSON-RPC-Rohr.
pub mod permissions;
pub mod questions;
pub mod updates;

use crate::translator::rpc::RpcClient;
use serde_json::{Value, json};
use std::time::Duration;

// Nur Verbindungsaufbau und Einstellungen. session/prompt läuft immer über send.
pub fn call(rpc: &RpcClient, method: &str, params: Value) -> Result<Value, String> {
    rpc.call(method, params, Duration::from_secs(30))
}

pub fn initialize(rpc: &RpcClient) -> Result<(), String> {
    call(
        rpc,
        "initialize",
        json!({
            "protocolVersion":1,
            "clientInfo":{"name":"verwalter","version":env!("CARGO_PKG_VERSION")},
            "clientCapabilities":{"fs":{"readTextFile":false,"writeTextFile":false},
                "terminal":false,"elicitation":{"form":{}}}
        }),
    )?;
    Ok(())
}
