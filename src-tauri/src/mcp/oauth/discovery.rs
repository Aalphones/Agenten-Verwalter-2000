use serde::Deserialize;
use serde_json::json;
use ureq::http::HeaderMap;
use url::Url;

use super::{NETWORK, OauthSettings, address, agent, json_response};
use crate::standalone::mcp::client::PROTOCOL_VERSION;

pub struct Discovery {
    pub resource: String,
    pub issuer: String,
    pub authorization_endpoint: Url,
    pub token_endpoint: Url,
    pub registration_endpoint: Option<Url>,
    pub revocation_endpoint: Option<Url>,
    pub scopes: Vec<String>,
    pub require_issuer: bool,
}

#[derive(Default, Deserialize)]
struct Resource {
    resource: Option<String>,
    #[serde(default)]
    authorization_servers: Vec<String>,
    #[serde(default)]
    scopes_supported: Vec<String>,
}

#[derive(Deserialize)]
struct Metadata {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    registration_endpoint: Option<String>,
    revocation_endpoint: Option<String>,
    #[serde(default)]
    code_challenge_methods_supported: Vec<String>,
    #[serde(default)]
    scopes_supported: Vec<String>,
    #[serde(default)]
    authorization_response_iss_parameter_supported: bool,
}

// Kommas in Anführungszeichen trennen keine Parameter.
fn challenge(headers: &HeaderMap, key: &str) -> Option<String> {
    for header in headers.get_all("www-authenticate") {
        let Ok(raw) = header.to_str() else { continue };
        let mut quoted = false;
        let mut escaped = false;
        let mut bearer = false;
        for part in raw.split(|ch| {
            if escaped {
                escaped = false;
            } else if quoted && ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quoted = !quoted;
            } else if ch == ',' && !quoted {
                return true;
            }
            false
        }) {
            let Some((name, value)) = part.trim().split_once('=') else {
                bearer = part.trim().eq_ignore_ascii_case("bearer");
                continue;
            };
            let mut name = name.trim();
            if let Some((scheme, param)) = name.split_once(char::is_whitespace) {
                bearer = scheme.eq_ignore_ascii_case("bearer");
                name = param.trim();
            }
            if bearer && name.eq_ignore_ascii_case(key) {
                return Some(value.trim().trim_matches('"').to_owned());
            }
        }
    }
    None
}

pub(crate) fn insufficient_scope(headers: &HeaderMap) -> bool {
    challenge(headers, "error").as_deref() == Some("insufficient_scope")
}

fn metadata<T: serde::de::DeserializeOwned>(urls: &[String]) -> Result<Option<T>, String> {
    for url in urls {
        let response = agent()
            .get(url)
            .header("Accept", "application/json")
            .call()
            .map_err(|_| NETWORK)?;
        if matches!(response.status().as_u16(), 404 | 405) {
            continue;
        }
        return Ok(Some(json_response(response)?));
    }
    Ok(None)
}

fn same_origin(server: &Url, raw: &str) -> Result<Url, String> {
    let candidate = address(raw)?;
    if candidate.origin() != server.origin() {
        return Err("Die Ressourcen-Metadaten gehören zu einem anderen Server.".into());
    }
    Ok(candidate)
}

fn issuer_metadata(issuer: &str) -> Result<Metadata, String> {
    let url = address(issuer)?;
    if url.query().is_some() || issuer.contains('#') {
        return Err("Ungültige Adresse des Ausstellers.".into());
    }
    let origin = url.origin().ascii_serialization();
    let path = url.path().trim_end_matches('/');
    let mut urls = vec![
        format!("{origin}/.well-known/oauth-authorization-server{path}"),
        format!("{origin}/.well-known/openid-configuration{path}"),
    ];
    if !path.is_empty() {
        urls.push(format!("{origin}{path}/.well-known/openid-configuration"));
    }
    let info: Metadata = metadata(&urls)?.ok_or("Keine Metadaten des Anmeldedienstes gefunden.")?;
    if info.issuer != issuer {
        return Err("Der Aussteller stimmt nicht mit den Metadaten überein.".into());
    }
    if !info
        .code_challenge_methods_supported
        .iter()
        .any(|m| m == "S256")
    {
        return Err("Der Anmeldedienst unterstützt kein PKCE mit S256.".into());
    }
    Ok(info)
}

pub fn discover(server_url: &str, settings: &OauthSettings) -> Result<Discovery, String> {
    let server = address(server_url)?;
    let init = json!({"jsonrpc":"2.0", "id":1, "method":"initialize", "params":{
        "protocolVersion": PROTOCOL_VERSION, "capabilities": {},
        "clientInfo":{"name":"verwalter","version":env!("CARGO_PKG_VERSION")}
    }});
    let response = agent()
        .post(server.as_str())
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream")
        .send(init.to_string())
        .map_err(|_| NETWORK)?;
    let origin = server.origin().ascii_serialization();
    let urls = if let Some(raw) = challenge(response.headers(), "resource_metadata") {
        vec![same_origin(&server, &raw)?.to_string()]
    } else {
        let base = format!("{origin}/.well-known/oauth-protected-resource");
        vec![format!("{base}{}", server.path()), base]
    };
    let requested = (response.status() == 401)
        .then(|| challenge(response.headers(), "scope"))
        .flatten();
    drop(response);
    let resource = metadata::<Resource>(&urls)?.unwrap_or_default();
    if let Some(raw) = resource.resource {
        same_origin(&server, &raw)?;
    }
    let issuer = resource
        .authorization_servers
        .into_iter()
        .next()
        .unwrap_or(origin);
    let info = issuer_metadata(&issuer)?;
    let mut scopes = settings
        .scopes
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or(requested.as_deref())
        .map(|s| s.split_ascii_whitespace().map(str::to_owned).collect())
        .unwrap_or(resource.scopes_supported);
    if info.scopes_supported.iter().any(|s| s == "offline_access")
        && !scopes.iter().any(|s| s == "offline_access")
    {
        scopes.push("offline_access".into());
    }
    Ok(Discovery {
        resource: server.into(),
        issuer,
        authorization_endpoint: address(&info.authorization_endpoint)?,
        token_endpoint: address(&info.token_endpoint)?,
        registration_endpoint: info
            .registration_endpoint
            .as_deref()
            .map(address)
            .transpose()?,
        revocation_endpoint: info
            .revocation_endpoint
            .as_deref()
            .map(address)
            .transpose()?,
        scopes,
        require_issuer: info.authorization_response_iss_parameter_supported,
    })
}
