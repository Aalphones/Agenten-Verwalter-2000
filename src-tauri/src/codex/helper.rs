//! Ein kurzlebiger `codex app-server` für einzelne Fragen außerhalb einer Session: Modelle, Konto,
//! Kontingent, Anmeldung.
use std::time::Duration;

use super::app_server;
use crate::agents::codex::find_codex;
use crate::error::CommandError;
use crate::translator::helper;
pub use crate::translator::helper::QUICK_TIME_LIMIT;
use crate::translator::rpc::{Incoming, RpcClient};

/// Startet `codex app-server`, begrüßt ihn, ruft `ask` und beendet ihn wieder — höchstens
/// `QUICK_TIME_LIMIT` lang.
pub fn with_server<T>(ask: impl FnOnce(&RpcClient) -> Result<T, String>) -> Result<T, String> {
    with_listening_server(QUICK_TIME_LIMIT, |_: Incoming| {}, ask)
}

/// Wie `with_server`, mit eigenem Zeitlimit und einem Zuhörer für Benachrichtigungen von Codex
/// (`on_message` läuft auf dem Lese-Thread).
pub fn with_listening_server<T>(
    time_limit: Duration,
    on_message: impl Fn(Incoming) + Send + 'static,
    ask: impl FnOnce(&RpcClient) -> Result<T, String>,
) -> Result<T, String> {
    let exe = find_codex().ok_or_else(|| CommandError::CodexNotFound.to_string())?;
    helper::with_server(
        &app_server::peer(&exe),
        time_limit,
        app_server::initialize,
        on_message,
        ask,
    )
}
