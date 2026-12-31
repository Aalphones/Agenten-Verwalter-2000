//! JSON-RPC über stdio mit dem Kindprozess eines Agenten: je Zeile eine Nachricht. Ein Lese-Thread
//! gibt Antworten an wartende Aufrufer (`call`) und alles Übrige an die Hauptschleife.
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::mcp::Redactor;
use crate::memory;
use crate::processes::hide_console;

/// Zeit, die der Kindprozess nach dem Schließen seiner Standardeingabe zum Beenden bekommt.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);
const EXIT_POLL_INTERVAL: Duration = Duration::from_millis(50);
/// Fehlercode für Anfragen des Agenten, die der Übersetzer nicht beantworten kann.
const METHOD_NOT_FOUND: i64 = -32601;
const JSONRPC_VERSION: &str = "2.0";

/// Die Gegenstelle: welches Programm wie gestartet wird und wie es spricht.
pub struct Peer {
    pub exe: PathBuf,
    pub args: Vec<String>,
    /// Steht in Fehlersätzen; klein geschrieben in Thread-Namen und vor seiner Fehlerausgabe.
    pub name: &'static str,
    /// Ob jede Nachricht `"jsonrpc":"2.0"` trägt.
    pub sends_version: bool,
    /// Zusätzlich zur geerbten Umgebung.
    pub env: Vec<(String, String)>,
}

/// Was der Lese-Thread an die Hauptschleife gibt.
pub enum Incoming {
    /// Eine Anfrage des Agenten, die eine Antwort braucht (`respond`/`respond_error`).
    Request {
        id: Value,
        method: String,
        params: Value,
    },
    Notification {
        method: String,
        params: Value,
    },
    /// Die Antwort auf eine mit `send` geschickte Anfrage.
    Response {
        id: u64,
        result: Result<Value, String>,
    },
    /// Der Agent hat seine Ausgabe geschlossen — der Prozess ist weg oder geht gerade.
    Closed,
}

/// Wohin die Antwort auf eine offene Anfrage geht.
enum Waiter {
    /// An den wartenden Aufrufer von `call`.
    Call(Sender<Result<Value, String>>),
    /// Als `Incoming::Response` an die Hauptschleife.
    Loop,
}

type Pending = Arc<Mutex<HashMap<u64, Waiter>>>;

pub struct RpcClient {
    name: &'static str,
    sends_version: bool,
    child: Mutex<Child>,
    stdin: Mutex<Option<ChildStdin>>,
    next_id: AtomicU64,
    pending: Pending,
}

impl RpcClient {
    /// Startet die Gegenstelle ohne Konsolenfenster im Ordner `cwd`. `on_message` läuft auf dem
    /// Lese-Thread; nach der letzten Nachricht kommt genau ein `Closed`. Die Begrüßung schickt der
    /// Aufrufer.
    pub fn start(
        peer: &Peer,
        cwd: &Path,
        on_message: impl Fn(Incoming) + Send + 'static,
    ) -> io::Result<RpcClient> {
        Self::start_redacted(peer, cwd, on_message, &Redactor::default())
    }

    pub(crate) fn start_redacted(
        peer: &Peer,
        cwd: &Path,
        on_message: impl Fn(Incoming) + Send + 'static,
        redactor: &Redactor,
    ) -> io::Result<RpcClient> {
        let mut command = Command::new(&peer.exe);
        command
            .args(&peer.args)
            .envs(peer.env.iter().map(|(key, value)| (key, value)))
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_console(&mut command);
        let mut child = command.spawn()?;
        memory::job::adopt(&child);
        let (Some(stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            let _ = child.kill();
            return Err(io::Error::other(format!(
                "Ein-/Ausgabe von {} nicht verfügbar",
                peer.name
            )));
        };
        let pending: Pending = Arc::new(Mutex::new(HashMap::new()));
        let reader_pending = Arc::clone(&pending);
        let label = peer.name.to_lowercase();
        let reader_label = label.clone();
        let stdout_redactor = redactor.clone();
        let stderr_redactor = redactor.clone();
        let started = thread::Builder::new()
            .name(format!("{label}-stdout"))
            .spawn(move || {
                for_each_line(stdout, |line: &str| {
                    dispatch(
                        &reader_label,
                        line,
                        &reader_pending,
                        &on_message,
                        &stdout_redactor,
                    );
                });
                // Wer noch wartet, bekommt mit dem Ende der Sender seinen Fehler.
                lock(&reader_pending).clear();
                on_message(Incoming::Closed);
            })
            .and_then(|_| {
                thread::Builder::new()
                    .name(format!("{label}-stderr"))
                    .spawn(move || {
                        for_each_line(stderr, |line: &str| {
                            eprintln!("{label}: {}", stderr_redactor.redact(line));
                        });
                    })
            });
        if let Err(error) = started {
            let _ = child.kill();
            return Err(error);
        }
        Ok(RpcClient {
            name: peer.name,
            sends_version: peer.sends_version,
            child: Mutex::new(child),
            stdin: Mutex::new(Some(stdin)),
            next_id: AtomicU64::new(1),
            pending,
        })
    }

    /// Schickt eine Anfrage und wartet höchstens `timeout` auf ihre Antwort.
    pub fn call(&self, method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
        let name = self.name;
        let (sender, receiver) = mpsc::channel::<Result<Value, String>>();
        let id =
            self.request(method, params, Waiter::Call(sender))
                .map_err(|error: io::Error| {
                    format!("{method}: {name} nimmt nichts mehr an ({error})")
                })?;
        match receiver.recv_timeout(timeout) {
            Ok(result) => result.map_err(|error: String| format!("{method}: {error}")),
            Err(RecvTimeoutError::Timeout) => {
                lock(&self.pending).remove(&id);
                Err(format!(
                    "{method}: keine Antwort von {name} nach {} s",
                    timeout.as_secs()
                ))
            }
            Err(RecvTimeoutError::Disconnected) => Err(format!("{method}: {name} wurde beendet")),
        }
    }

    /// Schickt eine Anfrage, ohne zu warten: ihre Antwort kommt als `Incoming::Response` mit der
    /// zurückgegebenen ID. Für Anfragen, die erst am Ende eines Turns beantwortet werden.
    pub fn send(&self, method: &str, params: Value) -> io::Result<u64> {
        self.request(method, params, Waiter::Loop)
    }

    /// `params` mit `Value::Null` lässt das Feld weg.
    pub fn notify(&self, method: &str, params: Value) -> io::Result<()> {
        let mut message = json!({ "method": method });
        if !params.is_null() {
            message["params"] = params;
        }
        self.write(message)
    }

    pub fn respond(&self, id: &Value, result: Value) -> io::Result<()> {
        self.write(json!({ "id": id, "result": result }))
    }

    pub fn respond_error(&self, id: &Value, message: &str) -> io::Result<()> {
        self.write(json!({
            "id": id,
            "error": { "code": METHOD_NOT_FOUND, "message": message },
        }))
    }

    /// Schließt die Standardeingabe, wartet kurz auf das Ende und beendet den Prozess sonst hart.
    pub fn shutdown(&self) {
        drop(lock(&self.stdin).take());
        let deadline = Instant::now() + SHUTDOWN_GRACE;
        while Instant::now() < deadline {
            // Eigene Zeile: im `match`-Kopf hielte die Sperre bis nach dem `sleep`.
            let exit_status = lock(&self.child).try_wait();
            match exit_status {
                Ok(None) => thread::sleep(EXIT_POLL_INTERVAL),
                Ok(Some(_)) | Err(_) => return,
            }
        }
        let _ = lock(&self.child).kill();
    }

    fn request(&self, method: &str, params: Value, waiter: Waiter) -> io::Result<u64> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        // Vor dem Schreiben eintragen: die Antwort kann sofort kommen.
        lock(&self.pending).insert(id, waiter);
        if let Err(error) = self.write(json!({ "id": id, "method": method, "params": params })) {
            lock(&self.pending).remove(&id);
            return Err(error);
        }
        Ok(id)
    }

    fn write(&self, mut message: Value) -> io::Result<()> {
        if self.sends_version {
            message["jsonrpc"] = json!(JSONRPC_VERSION);
        }
        let mut stdin = lock(&self.stdin);
        let Some(pipe) = stdin.as_mut() else {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        };
        serde_json::to_writer(&mut *pipe, &message)?;
        pipe.write_all(b"\n")?;
        pipe.flush()
    }
}

/// Antworten tragen `id` und `result` bzw. `error`, Anfragen `id` und `method`,
/// Benachrichtigungen nur `method`.
fn dispatch(
    label: &str,
    line: &str,
    pending: &Pending,
    on_message: &impl Fn(Incoming),
    redactor: &Redactor,
) {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        eprintln!("{label}: Zeile ist kein JSON, überlesen");
        return;
    };
    let method = message.get("method").and_then(Value::as_str);
    let id = message.get("id");
    match (method, id) {
        (Some(method), Some(id)) => on_message(Incoming::Request {
            id: id.clone(),
            method: method.to_owned(),
            params: message.get("params").cloned().unwrap_or(Value::Null),
        }),
        (Some(method), None) => on_message(Incoming::Notification {
            method: method.to_owned(),
            params: message.get("params").cloned().unwrap_or(Value::Null),
        }),
        (None, Some(id)) => deliver(&message, id, pending, on_message, redactor),
        (None, None) => eprintln!("{label}: Nachricht ohne id und method, überlesen"),
    }
}

fn deliver(
    message: &Value,
    id: &Value,
    pending: &Pending,
    on_message: &impl Fn(Incoming),
    redactor: &Redactor,
) {
    let Some(id) = id.as_u64() else {
        return;
    };
    // Eigene Zeile: die Sperre gilt nicht mehr, wenn `on_message` läuft.
    let waiter = lock(pending).remove(&id);
    let Some(waiter) = waiter else {
        return;
    };
    let result = match message.get("error") {
        Some(error) => Err(error
            .get("message")
            .and_then(Value::as_str)
            .map_or_else(|| error.to_string(), str::to_owned)),
        None => Ok(message.get("result").cloned().unwrap_or(Value::Null)),
    }
    .map_err(|error| redactor.redact(&error));
    match waiter {
        Waiter::Call(sender) => {
            let _ = sender.send(result);
        }
        Waiter::Loop => on_message(Incoming::Response { id, result }),
    }
}

/// Liest bis Dateiende; ungültiges UTF-8 wird ersetzt, damit ein voller Pipe-Puffer den Agenten nie
/// blockiert.
fn for_each_line(stream: impl Read, mut handle: impl FnMut(&str)) {
    let mut reader = BufReader::new(stream);
    let mut buffer: Vec<u8> = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer) {
            Ok(0) => return,
            Ok(_) => {
                let line = String::from_utf8_lossy(&buffer);
                let line = line.trim_end_matches(['\r', '\n']);
                if !line.trim().is_empty() {
                    handle(line);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return,
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
