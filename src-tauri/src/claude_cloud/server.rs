//! Loopback-Adresse, an die Claude Code seine Modellanfragen schickt. Die Antwort beginnt erst,
//! wenn der Anbieter fertig ist: nur so tragen Fehler einen HTTP-Status, und eine abgebrochene
//! Antwort lässt sich unbemerkt wiederholen.
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use uuid::Uuid;

use super::{reply, request};
use crate::mcp_access::http::{self, Head, Reply};
use crate::sessions::model::CloudPhase;
use crate::standalone::llm::{self, ChatRequest, LlmError, Target};

const PATH: &str = "/v1/messages";
const BEARER: &str = "Bearer ";
const JSON: &str = "application/json";
const EVENT_STREAM: &str = "text/event-stream";
const READ_TIMEOUT: Duration = Duration::from_secs(30);
const WATCH_INTERVAL: Duration = Duration::from_millis(500);
/// Bilder stehen als Base64 im Verlauf und gehen in jeder Anfrage mit.
const MAX_BODY_BYTES: usize = 128 * 1024 * 1024;

pub(super) struct Gateway {
    pub base_url: String,
    pub token: String,
}

pub(super) struct Upstream {
    pub target: Target,
    pub model: String,
    pub has_vision: bool,
}

struct Shared {
    upstream: Upstream,
    host: String,
    token: String,
}

/// Bindet an einen freien Port auf `127.0.0.1` und nimmt in einem eigenen Thread Verbindungen an.
pub(super) fn start(upstream: Upstream) -> io::Result<Gateway> {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
    let host = format!("127.0.0.1:{}", listener.local_addr()?.port());
    let gateway = Gateway {
        base_url: format!("http://{host}"),
        token: Uuid::new_v4().simple().to_string(),
    };
    let shared = Arc::new(Shared {
        upstream,
        host,
        token: gateway.token.clone(),
    });
    thread::Builder::new()
        .name("claude-cloud".to_owned())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = Arc::clone(&shared);
                // Subagenten fragen gleichzeitig.
                let _ = thread::Builder::new()
                    .name("claude-cloud-request".to_owned())
                    .spawn(move || shared.serve(stream));
            }
        })?;
    Ok(gateway)
}

impl Shared {
    fn serve(&self, mut stream: TcpStream) {
        let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
        let Some(head) = http::read_head(&mut stream) else {
            return;
        };
        if let Some(refusal) = self.refuse(&head) {
            let _ = http::write_reply(&mut stream, &refusal);
            http::drain(&mut stream);
            return;
        }
        let body = http::read_body(&mut stream, head, MAX_BODY_BYTES)
            .ok()
            .and_then(|body: Vec<u8>| serde_json::from_slice::<Value>(&body).ok());
        let answer = match body {
            Some(body) => self.answer(&stream, &body),
            None => Some(error_reply(
                400,
                "Bad Request",
                "Die Anfrage ist nicht lesbar.",
            )),
        };
        if let Some(answer) = answer {
            let _ = http::write_reply(&mut stream, &answer);
        }
    }

    fn refuse(&self, head: &Head) -> Option<Reply> {
        // Gegen DNS-Rebinding: eine fremde Seite unter eigenem Namen trägt ihren Host-Namen.
        if head.header("host") != Some(self.host.as_str()) {
            return Some(error_reply(403, "Forbidden", "Nicht erlaubt"));
        }
        let token = head
            .header("authorization")
            .and_then(|value: &str| value.strip_prefix(BEARER));
        if token != Some(self.token.as_str()) {
            return Some(error_reply(401, "Unauthorized", "Schlüssel fehlt"));
        }
        // Ohne `count_tokens` schätzt Claude Code die Eingabe selbst.
        if head.method != "POST" || head.path.split('?').next() != Some(PATH) {
            return Some(error_reply(404, "Not Found", "Nicht gefunden"));
        }
        None
    }

    /// `None`, wenn Claude Code die Anfrage inzwischen abgebrochen hat.
    fn answer(&self, stream: &TcpStream, body: &Value) -> Option<Reply> {
        let translated = request::translate(body, self.upstream.has_vision);
        let chat = ChatRequest {
            target: &self.upstream.target,
            model: &self.upstream.model,
            messages: &translated.messages,
            tools: &translated.tools,
            tool_choice: translated.tool_choice.as_ref(),
            response_format: translated.response_format.as_ref(),
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let is_done = Arc::new(AtomicBool::new(false));
        watch(stream, &cancel, &is_done);
        let result = llm::complete(&chat, &cancel);
        is_done.store(true, Ordering::Relaxed);
        match result {
            Ok(completion) => {
                if !completion.tool_calls.is_empty()
                    && let Target::Cloud(cloud) = &self.upstream.target
                {
                    cloud.activity(CloudPhase::Tool, None, None);
                }
                let message =
                    reply::message(&completion, &self.upstream.model, translated.wants_thinking);
                let (content_type, body) = if translated.is_stream {
                    (EVENT_STREAM, reply::events(&message))
                } else {
                    (JSON, message.to_string().into_bytes())
                };
                Some(Reply {
                    status: 200,
                    reason: "OK",
                    content_type,
                    body,
                    headers: Vec::new(),
                })
            }
            Err(LlmError::Cancelled) => None,
            // Wiederholt hat schon der Versand, jeder Versuch mit eigener Buchung. Bei 400 schickt
            // Claude Code die Anfrage in vereinfachter Form noch viermal, bei 409 nicht.
            Err(LlmError::Failed(message)) => Some(error_reply(409, "Conflict", &message)),
        }
    }
}

/// Setzt `cancel`, sobald Claude Code die Verbindung schließt: Esc soll die Anfrage beim Anbieter
/// beenden, nicht nur ihre Anzeige.
fn watch(stream: &TcpStream, cancel: &Arc<AtomicBool>, is_done: &Arc<AtomicBool>) {
    let Ok(watched) = stream.try_clone() else {
        return;
    };
    let _ = watched.set_read_timeout(Some(WATCH_INTERVAL));
    let cancel = Arc::clone(cancel);
    let is_done = Arc::clone(is_done);
    let _ = thread::Builder::new()
        .name("claude-cloud-watch".to_owned())
        .spawn(move || {
            let mut byte = [0u8; 1];
            while !is_done.load(Ordering::Relaxed) {
                match watched.peek(&mut byte) {
                    // Eine zweite Anfrage auf derselben Verbindung ist kein Abbruch.
                    Ok(read) if read > 0 => thread::sleep(WATCH_INTERVAL),
                    Err(error)
                        if matches!(
                            error.kind(),
                            ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                        ) => {}
                    _ => {
                        cancel.store(true, Ordering::Relaxed);
                        return;
                    }
                }
            }
        });
}

fn error_reply(status: u16, reason: &'static str, message: &str) -> Reply {
    let kind = match status {
        401 => "authentication_error",
        403 => "permission_error",
        404 => "not_found_error",
        _ => "invalid_request_error",
    };
    Reply {
        status,
        reason,
        content_type: JSON,
        body: json!({ "type": "error", "error": { "type": kind, "message": message } })
            .to_string()
            .into_bytes(),
        headers: vec![("x-should-retry", "false".to_owned())],
    }
}
