//! Gemeinsame MCP-Anmeldung pro Server-Adresse (ADR 109).
mod discovery;
#[cfg(windows)]
mod flow;
#[cfg(windows)]
mod store;

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use url::Url;

pub use crate::mcp::model::{
    McpLoginState as LoginState, McpLogout as LogoutOutcome, McpOauthSettings as OauthSettings,
};
pub(crate) use discovery::insufficient_scope;
pub use discovery::{Discovery, discover};

pub(crate) fn address(raw: &str) -> Result<Url, String> {
    let mut url = Url::parse(raw).map_err(|_| "Ungültige OAuth-Adresse.")?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(url.scheme() == "https" || url.scheme() == "http" && local)
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(
            "OAuth erfordert HTTPS oder lokales HTTP ohne Zugangsdaten in der Adresse.".into(),
        );
    }
    url.set_fragment(None);
    Ok(url)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .max_redirects(0)
        .http_status_as_error(false)
        .build()
        .into()
}

type Response = ureq::http::Response<ureq::Body>;
const NETWORK: &str = "Der OAuth-Server ist nicht erreichbar.";

// Der Server kann Codes oder Zugangsdaten zurückspiegeln, auch in error_description.
// Nur bekannte Fehlerbezeichner und eigene Beschreibungen dürfen in die Ausgabe.
fn oauth_error(status: &str, error: Option<&str>, description: Option<&str>) -> String {
    const ERRORS: &[&str] = &[
        "invalid_request",
        "invalid_client",
        "invalid_grant",
        "unauthorized_client",
        "unsupported_grant_type",
        "invalid_scope",
        "access_denied",
        "unsupported_response_type",
        "server_error",
        "temporarily_unavailable",
        "invalid_target",
        "invalid_redirect_uri",
        "invalid_client_metadata",
        "insufficient_scope",
    ];
    let name = error
        .filter(|name| ERRORS.contains(name))
        .unwrap_or("unbekannt");
    let detail = match description {
        Some(
            text @ ("Access denied" | "Invalid scope" | "Invalid grant" | "Invalid client"
            | "Invalid request"),
        ) => text,
        Some(_) => "aus Sicherheitsgründen ausgeblendet",
        None => "keine Angabe",
    };
    format!("OAuth ({status}), error: {name}, error_description: {detail}")
}

struct ResponseError {
    message: String,
    #[cfg(windows)]
    invalid_grant: bool,
}

impl From<String> for ResponseError {
    fn from(message: String) -> Self {
        Self {
            message,
            #[cfg(windows)]
            invalid_grant: false,
        }
    }
}

impl From<ResponseError> for String {
    fn from(error: ResponseError) -> Self {
        error.message
    }
}

fn json_response<T: serde::de::DeserializeOwned>(
    mut response: Response,
) -> Result<T, ResponseError> {
    let status = response.status();
    let bytes = response
        .body_mut()
        .with_config()
        .limit(1024 * 1024)
        .read_to_vec()
        .map_err(|_| format!("OAuth-Antwort nicht lesbar (HTTP {status})."))?;
    if !status.is_success() {
        let body = serde_json::from_slice::<serde_json::Value>(&bytes).unwrap_or_default();
        return Err(ResponseError {
            #[cfg(windows)]
            invalid_grant: status.is_client_error() && body["error"] == "invalid_grant",
            message: oauth_error(
                &format!("HTTP {status}"),
                body["error"].as_str(),
                body["error_description"].as_str(),
            ),
        });
    }
    serde_json::from_slice(&bytes)
        .map_err(|_| format!("Ungültige OAuth-Antwort (HTTP {status}).").into())
}

pub fn login(
    server_url: &str,
    settings: &OauthSettings,
    open: &dyn Fn(&str) -> Result<(), String>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        flow::login(server_url, settings, open, cancel)
    }
    #[cfg(not(windows))]
    {
        let _ = (server_url, settings, open, cancel);
        Err("Die Anmeldung gibt es nur unter Windows.".into())
    }
}

#[cfg(windows)]
use store::Store;
#[cfg(windows)]
use tokens::Record;
#[cfg(windows)]
pub use tokens::{bearer, logout, refresh_after_401, stamp, state, stored_bearer, stored_stamp};

#[cfg(windows)]
mod tokens {
    use super::{LoginState, LogoutOutcome, NETWORK, Store, address, agent, json_response};
    use chrono::Utc;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
    pub(super) struct Record {
        pub server_url: String,
        pub issuer: String,
        pub token_endpoint: String,
        pub revocation_endpoint: Option<String>,
        pub client_id: String,
        pub client_secret: Option<String>,
        pub access_token: String,
        pub refresh_token: Option<String>,
        pub expires_at: Option<i64>,
        pub issued_at: u64,
    }

    #[derive(Deserialize)]
    struct Tokens {
        access_token: String,
        refresh_token: Option<String>,
        expires_in: Option<u64>,
        token_type: Option<String>,
    }

    impl Record {
        fn expires(&self, seconds: i64) -> bool {
            self.expires_at
                .is_some_and(|time| time <= Utc::now().timestamp() + seconds)
        }

        fn form(&self, fields: &[(&str, &str)]) -> String {
            let mut form = url::form_urlencoded::Serializer::new(String::new());
            form.extend_pairs(fields.iter().copied())
                .append_pair("client_id", &self.client_id);
            if let Some(secret) = &self.client_secret {
                form.append_pair("client_secret", secret);
            }
            form.finish()
        }

        pub fn exchange(&mut self, fields: &[(&str, &str)]) -> Result<(), super::ResponseError> {
            let mut params = fields.to_vec();
            params.push(("resource", &self.server_url));
            let body = self.form(&params);
            let response = agent()
                .post(address(&self.token_endpoint)?.as_str())
                .header("Content-Type", "application/x-www-form-urlencoded")
                .send(body)
                .map_err(|_| NETWORK.to_owned())?;
            let tokens: Tokens = json_response(response)?;
            if tokens.access_token.is_empty()
                || tokens
                    .token_type
                    .is_some_and(|s| !s.eq_ignore_ascii_case("bearer"))
            {
                return Err("Der Server hat kein Bearer-Token geliefert."
                    .to_owned()
                    .into());
            }
            let now = Utc::now();
            self.issued_at = (now.timestamp_millis() as u64).max(self.issued_at.saturating_add(1));
            self.expires_at = tokens
                .expires_in
                .map(|seconds| now.timestamp().saturating_add_unsigned(seconds));
            self.access_token = tokens.access_token;
            if let Some(refresh) = tokens.refresh_token.filter(|s| !s.is_empty()) {
                self.refresh_token = Some(refresh);
            }
            Ok(())
        }
    }

    pub fn state(server_url: &str) -> LoginState {
        match stored(server_url) {
            Some(record) if record.expires(0) => LoginState::Expired,
            Some(_) => LoginState::LoggedIn,
            None => LoginState::LoggedOut,
        }
    }

    fn stored(server_url: &str) -> Option<Record> {
        let resource = address(server_url).ok()?;
        let (store, _) = Store::existing(resource.as_str())?;
        store.read(resource.as_str()).ok()?
    }

    fn current(server_url: &str, seconds: i64, stale: Option<&str>) -> Option<Record> {
        let resource = address(server_url).ok()?;
        let (store, changed) = Store::existing(resource.as_str())?;
        let mut record = store.read(resource.as_str()).ok()??;
        let renew = !changed
            && stale.map_or_else(|| record.expires(seconds), |old| old == record.access_token);
        if renew && let Some(refresh) = record.refresh_token.clone() {
            match record.exchange(&[("grant_type", "refresh_token"), ("refresh_token", &refresh)]) {
                Ok(()) => store.write(&record).ok()?,
                Err(error) if error.invalid_grant => {
                    let _ = store.delete();
                    return None;
                }
                Err(_) => {}
            }
        }
        Some(record)
    }

    pub fn bearer(server_url: &str) -> Option<String> {
        Some(current(server_url, 60, None)?.access_token)
    }
    pub fn refresh_after_401(server_url: &str, stale: &str) -> Option<String> {
        Some(current(server_url, 0, Some(stale))?.access_token)
    }
    pub fn stamp(server_url: &str) -> Option<u64> {
        Some(current(server_url, 300, None)?.issued_at)
    }

    pub fn stored_stamp(server_url: &str) -> Option<u64> {
        Some(stored(server_url)?.issued_at)
    }

    /// Der Verwalter erneuert vor dem Start des Übersetzers. Dieser liest nur den gespeicherten Wert.
    pub fn stored_bearer(server_url: &str) -> Option<String> {
        Some(stored(server_url)?.access_token)
    }

    pub fn logout(server_url: &str) -> Result<LogoutOutcome, String> {
        let resource = address(server_url)?;
        let store = Store::lock(resource.as_str())?;
        let record = store.read(resource.as_str());
        let mut outcome = LogoutOutcome::LocalOnly;
        if let Ok(Some(record)) = &record
            && let Some(endpoint) = &record.revocation_endpoint
            && let Ok(url) = address(endpoint)
        {
            let token = record
                .refresh_token
                .as_ref()
                .unwrap_or(&record.access_token);
            let response = agent()
                .post(url.as_str())
                .header("Content-Type", "application/x-www-form-urlencoded")
                .send(record.form(&[("token", token)]));
            if response.is_ok_and(|r| r.status().is_success()) {
                outcome = LogoutOutcome::Revoked;
            }
        }
        store.delete()?;
        Ok(outcome)
    }
}

#[cfg(not(windows))]
pub use unsupported::*;
#[cfg(not(windows))]
mod unsupported {
    use super::{LoginState, LogoutOutcome};
    pub fn state(_: &str) -> LoginState {
        LoginState::LoggedOut
    }
    pub fn bearer(_: &str) -> Option<String> {
        None
    }
    pub fn stamp(_: &str) -> Option<u64> {
        None
    }
    pub fn stored_stamp(_: &str) -> Option<u64> {
        None
    }
    pub fn stored_bearer(_: &str) -> Option<String> {
        None
    }
    pub fn refresh_after_401(_: &str, _: &str) -> Option<String> {
        None
    }
    pub fn logout(_: &str) -> Result<LogoutOutcome, String> {
        Ok(LogoutOutcome::LocalOnly)
    }
}
