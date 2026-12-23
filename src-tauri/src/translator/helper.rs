//! Ein kurzlebiger Agenten-Prozess für einzelne Fragen außerhalb einer Session.
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use super::files::DATA_DIR;
use super::rpc::{Incoming, Peer, RpcClient};
use crate::standalone::home_dir;

/// Gesamtzeit für Start und Frage; danach wird der Prozess beendet.
pub const QUICK_TIME_LIMIT: Duration = Duration::from_secs(20);

/// Startet die Gegenstelle, begrüßt sie mit `greet`, ruft `ask` und beendet sie wieder — höchstens
/// `time_limit` lang. `on_message` läuft auf dem Lese-Thread.
pub fn with_server<T>(
    peer: &Peer,
    time_limit: Duration,
    greet: impl FnOnce(&RpcClient) -> Result<(), String>,
    on_message: impl Fn(Incoming) + Send + 'static,
    ask: impl FnOnce(&RpcClient) -> Result<T, String>,
) -> Result<T, String> {
    let name = peer.name;
    let rpc = Arc::new(
        RpcClient::start(peer, &working_dir(), on_message)
            .map_err(|error: std::io::Error| format!("{name} startet nicht: {error}"))?,
    );
    let is_timed_out = Arc::new(AtomicBool::new(false));
    let (done_sender, done_receiver) = mpsc::channel::<()>();
    let watchdog_rpc = Arc::clone(&rpc);
    let watchdog_flag = Arc::clone(&is_timed_out);
    // Ohne Wachhund gälten nur die Zeitlimits der einzelnen Anfragen.
    let _ = thread::Builder::new()
        .name(format!("{}-helper-watchdog", name.to_lowercase()))
        .spawn(move || {
            if matches!(
                done_receiver.recv_timeout(time_limit),
                Err(RecvTimeoutError::Timeout)
            ) {
                watchdog_flag.store(true, Ordering::SeqCst);
                watchdog_rpc.shutdown();
            }
        });
    let outcome = greet(&rpc).and_then(|()| ask(&rpc));
    drop(done_sender);
    rpc.shutdown();
    if is_timed_out.load(Ordering::SeqCst) {
        return Err(format!(
            "{name} antwortete nicht innerhalb von {} s",
            time_limit.as_secs()
        ));
    }
    outcome
}

/// `%USERPROFILE%\.verwalter`, sonst der Temp-Ordner: Agenten lesen Projekt-Dateien aus dem
/// Arbeitsordner, und der Verwalter-Ordner enthält keine.
fn working_dir() -> PathBuf {
    home_dir()
        .map(|home: PathBuf| home.join(DATA_DIR))
        .filter(|dir: &PathBuf| dir.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}
