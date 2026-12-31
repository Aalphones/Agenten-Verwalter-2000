use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    Discovery, NETWORK, OauthSettings, Record, Store, agent, discover, json_response, oauth_error,
};

const LISTEN: &str = "Der lokale Rückruf-Port ist nicht verfügbar.";
const CANCELLED: &str = "Anmeldung abgebrochen.";
const INVALID: &str = "Ungültiger Rückruf des Anmeldedienstes.";

#[derive(Deserialize)]
struct Client {
    client_id: String,
    client_secret: Option<String>,
}

fn register(info: &Discovery, redirect: &str) -> Result<Client, String> {
    let endpoint = info.registration_endpoint.as_ref().ok_or(
        "Dieser Server erlaubt keine automatische Anmeldung. Trage unter „Erweitert“ eine Client-ID ein."
    )?;
    let request = json!({
        "client_name": "Agenten Verwalter", "application_type": "native",
        "grant_types": ["authorization_code","refresh_token"], "response_types": ["code"],
        "token_endpoint_auth_method": "none", "redirect_uris": [redirect]
    });
    let response = agent()
        .post(endpoint.as_str())
        .header("Content-Type", "application/json")
        .send(request.to_string())
        .map_err(|_| NETWORK)?;
    let client: Client = json_response(response)?;
    if client.client_id.trim().is_empty() {
        return Err("Die Registrierung lieferte keine Client-ID.".into());
    }
    Ok(client)
}

fn listeners(port: u16) -> Result<(Vec<TcpListener>, String), String> {
    let ipv4 = TcpListener::bind(("127.0.0.1", port)).map_err(|_| LISTEN)?;
    let port = ipv4.local_addr().map_err(|_| LISTEN)?.port();
    let mut listeners = vec![ipv4];
    if let Ok(ipv6) = TcpListener::bind(("::1", port)) {
        listeners.push(ipv6);
    }
    for listener in &listeners {
        listener.set_nonblocking(true).map_err(|_| LISTEN)?;
    }
    Ok((listeners, format!("http://localhost:{port}/callback")))
}

fn reply(mut connection: TcpStream, success: bool) {
    let (status, body) = if success {
        (
            "200 OK",
            "Anmeldung abgeschlossen. Du kannst dieses Fenster schließen.",
        )
    } else {
        ("400 Bad Request", "Anmeldung fehlgeschlagen.")
    };
    let _ = connection.set_write_timeout(Some(Duration::from_secs(1)));
    let _ = write!(
        connection,
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

// Ohne passendes state gehört die Anfrage nicht zu diesem Anmeldeversuch.
fn callback(
    mut connection: &TcpStream,
    state: &str,
    info: &Discovery,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Option<Result<String, String>> {
    connection.set_nonblocking(false).ok()?;
    let mut buffer = [0; 16384];
    let mut size = 0;
    let end = deadline.min(Instant::now() + Duration::from_secs(1));
    while !buffer[..size].ends_with(b"\r\n\r\n") {
        if Instant::now() >= end || cancel.load(Ordering::Acquire) {
            return None;
        }
        connection
            .set_read_timeout(Some(
                end.saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(500)),
            ))
            .ok()?;
        let count = connection.read(&mut buffer[size..]).ok()?;
        if count == 0 {
            return None;
        }
        size += count;
    }
    let request = std::str::from_utf8(&buffer[..size]).ok()?;
    let (query, version) = request
        .lines()
        .next()?
        .strip_prefix("GET /callback?")?
        .split_once(' ')?;
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") {
        return None;
    }
    let params: Vec<_> = url::form_urlencoded::parse(query.as_bytes()).collect();
    let mut states = params.iter().filter(|(k, _)| k == "state");
    if states.next()?.1 != state || states.next().is_some() {
        return None;
    }
    let mut fields = std::collections::HashMap::new();
    for (name, value) in params {
        if fields.insert(name, value).is_some() {
            return Some(Err(INVALID.into()));
        }
    }
    let field = |key: &str| fields.get(key).map(|s| s.as_ref());
    if field("iss").map_or(info.require_issuer, |issuer| issuer != info.issuer) {
        return Some(Err(
            "Der Aussteller im Rückruf stimmt nicht überein oder fehlt.".into(),
        ));
    }
    if let Some(error) = field("error") {
        return Some(Err(oauth_error(
            "Rückruf",
            Some(error),
            field("error_description"),
        )));
    }
    Some(
        field("code")
            .filter(|code| !code.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| INVALID.into()),
    )
}

fn wait(
    listeners: &[TcpListener],
    state: &str,
    info: &Discovery,
    cancel: &AtomicBool,
) -> Result<(TcpStream, String), String> {
    let deadline = Instant::now() + Duration::from_secs(300);
    while Instant::now() < deadline {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        for listener in listeners {
            match listener.accept() {
                Ok((connection, _)) => match callback(&connection, state, info, deadline, cancel) {
                    Some(Ok(code)) if Instant::now() < deadline => return Ok((connection, code)),
                    Some(Err(message)) => {
                        reply(connection, false);
                        return Err(message);
                    }
                    _ => reply(connection, false),
                },
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => return Err(LISTEN.into()),
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err("Nach fünf Minuten ist die Anmeldung abgelaufen.".into())
}

pub(super) fn login(
    server_url: &str,
    settings: &OauthSettings,
    open: &dyn Fn(&str) -> Result<(), String>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let info = discover(server_url, settings)?;
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    let id = settings
        .client_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let port = settings
        .callback_port
        .unwrap_or(if id.is_some() { 33418 } else { 0 });
    let (listeners, redirect) = listeners(port)?;
    let client = match id {
        Some(id) => Client {
            client_id: id.into(),
            client_secret: None,
        },
        None => register(&info, &redirect)?,
    };
    let verifier =
        URL_SAFE_NO_PAD.encode([Uuid::new_v4().into_bytes(), Uuid::new_v4().into_bytes()].concat());
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = Uuid::new_v4().to_string();
    let mut url = info.authorization_endpoint.clone();
    if url.query_pairs().any(|(key, _)| {
        matches!(
            key.as_ref(),
            "state"
                | "redirect_uri"
                | "client_id"
                | "response_type"
                | "resource"
                | "scope"
                | "code_challenge"
                | "code_challenge_method"
                | "client_secret"
                | "access_token"
                | "code"
                | "code_verifier"
        )
    }) {
        return Err("Ungültige Parameter in der Anmeldeadresse.".into());
    }
    url.query_pairs_mut().extend_pairs([
        ("response_type", "code"),
        ("client_id", &client.client_id),
        ("redirect_uri", &redirect),
        ("state", &state),
        ("resource", &info.resource),
        ("code_challenge", &challenge),
        ("code_challenge_method", "S256"),
    ]);
    if !info.scopes.is_empty() {
        url.query_pairs_mut()
            .append_pair("scope", &info.scopes.join(" "));
    }
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    open(url.as_str()).map_err(|_| "Die Anmeldeadresse ließ sich nicht öffnen.")?;
    let (connection, code) = wait(&listeners, &state, &info, cancel)?;
    drop(listeners);
    let mut record = Record {
        server_url: info.resource,
        issuer: info.issuer,
        token_endpoint: info.token_endpoint.into(),
        revocation_endpoint: info.revocation_endpoint.map(Into::into),
        client_id: client.client_id,
        client_secret: client.client_secret,
        access_token: String::new(),
        refresh_token: None,
        issued_at: 0,
        expires_at: None,
    };
    let result = (|| -> Result<(), String> {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        record.exchange(&[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", &redirect),
            ("code_verifier", &verifier),
        ])?;
        let store = Store::lock(&record.server_url)?;
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        store.write(&record)
    })();
    reply(connection, result.is_ok());
    result
}
