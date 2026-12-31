use std::collections::HashMap;
use std::sync::{Mutex, mpsc};
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use ureq::http::StatusCode;
use ureq::http::header::{AUTHORIZATION, HeaderValue};
use url::Url;

use super::{
    ProviderError, ProviderService, credentials, current_at_revision, http_agent, in_database,
};
use crate::agents::event::Effort;
use crate::db::Database;
use crate::db::model_catalogs::{self, Snapshot};
use crate::db::model_providers::{self, ProviderRow};

pub(crate) const VENICE: &str = "https://api.venice.ai/api/v1";
const MAX_RESPONSE_BYTES: u64 = 2 * 1024 * 1024;
const CATALOG_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_CATALOG_AGE: Duration = Duration::from_secs(60);
const REASONING_EFFORTS: [Effort; 5] = [
    Effort::Low,
    Effort::Medium,
    Effort::High,
    Effort::Xhigh,
    Effort::Max,
];
const NON_TEXT_TYPES: &[&str] = &[
    "asr",
    "audio",
    "decision",
    "embedding",
    "image",
    "inpaint",
    "music",
    "moderation",
    "rerank",
    "stt",
    "tts",
    "upscale",
    "video",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub(super) enum ModelPrivacy {
    Private,
    Anonymized,
}

#[derive(Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CatalogModel {
    pub(super) id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    privacy: Option<ModelPrivacy>,
    #[serde(default)]
    uncensored: bool,
    #[serde(default)]
    code: bool,
    #[serde(default)]
    created: Option<f64>,
    #[serde(default)]
    beta: bool,
    pub(crate) context_tokens: Option<u32>,
    pub(crate) max_output: Option<u32>,
    pub(crate) tools: Option<bool>,
    pub(crate) vision: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub(crate) reasoning_efforts: Option<Vec<Effort>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    default_reasoning_effort: Option<Effort>,
    pub(crate) offline: bool,
    pub(super) input_usd_per_million: Option<String>,
    pub(super) output_usd_per_million: Option<String>,
    pub(super) cache_read_usd_per_million: Option<String>,
    pub(super) cache_write_usd_per_million: Option<String>,
    #[serde(default = "missing_budget_terms")]
    #[ts(skip)]
    pub(super) ambiguous_budget_terms: bool,
}

fn missing_budget_terms() -> bool {
    true
}

#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCatalog {
    pub(super) revision: u32,
    pub(super) catalog_revision: Option<u32>,
    pub(super) fetched_at: Option<String>,
    pub(super) models: Vec<CatalogModel>,
    pub(super) error: Option<CatalogError>,
}

#[derive(Clone, Copy, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub(super) enum CatalogError {
    MissingKey,
    KeyRead,
    Network,
    Http,
    Schema,
    PreviousRefreshFailed,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
enum KeyStatus {
    Unchecked,
    Missing,
    Valid,
    Invalid,
    AccessDenied,
    CheckFailed,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProviderVerification {
    revision: u32,
    status: KeyStatus,
}

pub(super) type CatalogResult = Result<ProviderCatalog, ProviderError>;

struct Flight {
    revision: u32,
    waiters: Vec<mpsc::Sender<CatalogResult>>,
}

#[derive(Default)]
pub(super) struct CatalogRequests(Mutex<HashMap<String, Flight>>);

impl ProviderService {
    pub fn models(&self, database: &Database, id: &str, refresh: bool) -> CatalogResult {
        let provider = active_provider(database, id)?;
        self.models_at_revision(
            database,
            id,
            provider.revision,
            refresh || provider.base_url == VENICE,
            !refresh,
        )
    }

    pub(super) fn models_at_revision(
        &self,
        database: &Database,
        id: &str,
        revision: u32,
        refresh: bool,
        allow_recent: bool,
    ) -> CatalogResult {
        loop {
            let mut requests = self
                .catalog_requests
                .0
                .lock()
                .map_err(|_| ProviderError::Access)?;
            if let Some(flight) = requests.get_mut(id) {
                let shared_revision = flight.revision;
                let (send, receive) = mpsc::channel();
                flight.waiters.push(send);
                drop(requests);
                let result = receive.recv().map_err(|_| ProviderError::Access)?;
                self.check_revision(database, id, revision)?;
                if shared_revision == revision {
                    return result;
                }
                continue;
            }

            if !refresh {
                let _guard = self.lock()?;
                let snapshot = in_database(database, |connection| {
                    current_at_revision(connection, Some(id), Some(revision))?;
                    Ok(model_catalogs::load(connection, id)?)
                })?;
                if snapshot
                    .as_ref()
                    .is_some_and(|snapshot| snapshot.revision == revision)
                {
                    return stored_catalog(revision, snapshot);
                }
            }

            requests.insert(
                id.to_owned(),
                Flight {
                    revision,
                    waiters: Vec::new(),
                },
            );
            drop(requests);
            let result = self.refresh_catalog_shared(database, id, revision, allow_recent);
            let mut requests = self
                .catalog_requests
                .0
                .lock()
                .map_err(|_| ProviderError::Access)?;
            if let Some(flight) = requests.remove(id) {
                for waiter in flight.waiters {
                    let _ = waiter.send(result.clone());
                }
            }
            drop(requests);
            self.check_revision(database, id, revision)?;
            return result;
        }
    }

    fn refresh_catalog_shared(
        &self,
        database: &Database,
        id: &str,
        revision: u32,
        allow_recent: bool,
    ) -> CatalogResult {
        let started = Utc::now();
        let file = self.lock_file(id, "catalog")?;
        file.lock().map_err(|_| ProviderError::Access)?;
        let snapshot = in_database(database, |connection| {
            current_at_revision(connection, Some(id), Some(revision))?;
            Ok(model_catalogs::load(connection, id)?)
        })?;
        if snapshot.as_ref().is_some_and(|snapshot| {
            snapshot.revision == revision
                && !snapshot.refresh_failed
                && (DateTime::parse_from_rfc3339(&snapshot.fetched_at)
                    .is_ok_and(|fetched| fetched >= started)
                    || (allow_recent && catalog_is_recent(&snapshot.fetched_at)))
        }) {
            return stored_catalog(revision, snapshot);
        }
        self.refresh_catalog(database, id, revision)
    }

    fn refresh_catalog(&self, database: &Database, id: &str, revision: u32) -> CatalogResult {
        let (provider, key) = self.request_credentials(database, id, revision)?;
        let result = match key {
            Ok(Some(key)) => get_catalog_json(&provider.base_url, &key)
                .map_err(RequestError::catalog)
                .and_then(|body| parse_models(&body, provider.base_url == VENICE, &key)),
            Ok(None) => Err(CatalogError::MissingKey),
            Err(_) => Err(CatalogError::KeyRead),
        };
        self.finish_catalog(database, id, revision, result)
    }

    fn finish_catalog(
        &self,
        database: &Database,
        id: &str,
        revision: u32,
        result: Result<Vec<CatalogModel>, CatalogError>,
    ) -> CatalogResult {
        let _guard = self.lock()?;
        in_database(database, |connection| {
            current_at_revision(connection, Some(id), Some(revision))?;
            match result {
                Ok(models) => {
                    let entries = models
                        .iter()
                        .map(|model| {
                            let details = serde_json::to_string(model)
                                .map_err(|_| ProviderError::Database)?;
                            Ok((model.id.clone(), details))
                        })
                        .collect::<Result<Vec<_>, ProviderError>>()?;
                    let transaction = connection.transaction()?;
                    let fetched_at = model_catalogs::replace(&transaction, id, revision, &entries)?;
                    transaction.commit()?;
                    Ok(ProviderCatalog {
                        revision,
                        catalog_revision: Some(revision),
                        fetched_at: Some(fetched_at),
                        models,
                        error: None,
                    })
                }
                Err(error) => {
                    eprintln!(
                        "Cloud · Modellkatalog konnte nicht aktualisiert werden ({error:?})."
                    );
                    model_catalogs::mark_stale(connection, id)?;
                    let mut catalog =
                        stored_catalog(revision, model_catalogs::load(connection, id)?)?;
                    catalog.error = Some(error);
                    Ok(catalog)
                }
            }
        })
    }

    pub fn verify(
        &self,
        database: &Database,
        id: &str,
    ) -> Result<ProviderVerification, ProviderError> {
        let provider = active_provider(database, id)?;
        let revision = provider.revision;
        let status = if provider.base_url == VENICE {
            let (_, key) = self.request_credentials(database, id, revision)?;
            match key {
                Ok(Some(key)) => verify_venice(&key),
                Ok(None) => KeyStatus::Missing,
                Err(_) => KeyStatus::CheckFailed,
            }
        } else {
            KeyStatus::Unchecked
        };
        self.check_revision(database, id, revision)?;
        Ok(ProviderVerification { revision, status })
    }

    fn check_revision(
        &self,
        database: &Database,
        id: &str,
        revision: u32,
    ) -> Result<(), ProviderError> {
        in_database(database, |connection| {
            current_at_revision(connection, Some(id), Some(revision))?;
            Ok(())
        })
    }

    pub(crate) fn chat_key(
        &self,
        database: &Database,
        id: &str,
        revision: u32,
    ) -> Result<String, ProviderError> {
        let (_, key) = self.request_credentials(database, id, revision)?;
        key?.ok_or(ProviderError::KeyRequired)
    }

    fn request_credentials(
        &self,
        database: &Database,
        id: &str,
        revision: u32,
    ) -> Result<(ProviderRow, Result<Option<String>, ProviderError>), ProviderError> {
        let _guard = self.lock()?;
        let provider = active_provider(database, id)?;
        if provider.revision != revision {
            return Err(ProviderError::Conflict);
        }
        let key = provider
            .credential_ref
            .as_deref()
            .map(credentials::read)
            .transpose()
            .map(Option::flatten);
        Ok((provider, key))
    }
}

pub(super) fn catalog_is_recent(fetched_at: &str) -> bool {
    DateTime::parse_from_rfc3339(fetched_at)
        .ok()
        .and_then(|fetched| (Utc::now() - fetched.with_timezone(&Utc)).to_std().ok())
        .is_some_and(|age| age <= MAX_CATALOG_AGE)
}

fn active_provider(database: &Database, id: &str) -> Result<ProviderRow, ProviderError> {
    in_database(database, |connection| {
        model_providers::active(connection, id)?.ok_or(ProviderError::Conflict)
    })
}

fn stored_catalog(revision: u32, snapshot: Option<Snapshot>) -> CatalogResult {
    let Some(snapshot) = snapshot else {
        return Ok(ProviderCatalog {
            revision,
            catalog_revision: None,
            fetched_at: None,
            models: Vec::new(),
            error: None,
        });
    };
    let models = snapshot
        .entries
        .iter()
        .map(|details| serde_json::from_str(details).map_err(|_| ProviderError::Database))
        .collect::<Result<_, _>>()?;
    Ok(ProviderCatalog {
        revision,
        catalog_revision: Some(snapshot.revision),
        fetched_at: Some(snapshot.fetched_at),
        models,
        error: snapshot
            .refresh_failed
            .then_some(CatalogError::PreviousRefreshFailed),
    })
}

enum RequestError {
    Network,
    Http(u16),
    Schema,
}

impl RequestError {
    fn catalog(self) -> CatalogError {
        match self {
            Self::Network => CatalogError::Network,
            Self::Http(_) => CatalogError::Http,
            Self::Schema => CatalogError::Schema,
        }
    }
}

fn get_catalog_json(base_url: &str, key: &str) -> Result<Value, RequestError> {
    let result = get_json(base_url, &["models"], key, CATALOG_TIMEOUT);
    if matches!(
        result,
        Err(RequestError::Network | RequestError::Http(500..=599))
    ) {
        std::thread::sleep(Duration::from_secs(1));
        return get_json(base_url, &["models"], key, CATALOG_TIMEOUT);
    }
    result
}

fn get_json(
    base_url: &str,
    path: &[&str],
    key: &str,
    timeout: Duration,
) -> Result<Value, RequestError> {
    let mut url = Url::parse(base_url).map_err(|_| RequestError::Network)?;
    url.path_segments_mut()
        .map_err(|_| RequestError::Network)?
        .pop_if_empty()
        .extend(path);
    let mut authorization =
        HeaderValue::from_str(&format!("Bearer {key}")).map_err(|_| RequestError::Network)?;
    authorization.set_sensitive(true);
    let mut response = http_agent()
        .get(url.as_str())
        .header(AUTHORIZATION, authorization)
        .config()
        .timeout_global(Some(timeout))
        .build()
        .call()
        .map_err(|error| match error {
            ureq::Error::StatusCode(status) => RequestError::Http(status),
            _ => RequestError::Network,
        })?;
    if response.status() != StatusCode::OK {
        return Err(RequestError::Http(response.status().as_u16()));
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_RESPONSE_BYTES)
        .read_to_vec()
        .map_err(|error| match error {
            ureq::Error::BodyExceedsLimit(_) => RequestError::Schema,
            _ => RequestError::Network,
        })?;
    serde_json::from_slice(&bytes).map_err(|_| RequestError::Schema)
}

fn verify_venice(key: &str) -> KeyStatus {
    key_status(get_json(
        VENICE,
        &["api_keys", "rate_limits"],
        key,
        CATALOG_TIMEOUT,
    ))
}

fn key_status(result: Result<Value, RequestError>) -> KeyStatus {
    match result {
        Ok(body) => match body["data"]["accessPermitted"].as_bool() {
            Some(true) => KeyStatus::Valid,
            Some(false) => KeyStatus::AccessDenied,
            None => KeyStatus::CheckFailed,
        },
        Err(RequestError::Http(401)) => KeyStatus::Invalid,
        Err(RequestError::Http(403)) => KeyStatus::AccessDenied,
        Err(_) => KeyStatus::CheckFailed,
    }
}

fn parse_models(body: &Value, venice: bool, key: &str) -> Result<Vec<CatalogModel>, CatalogError> {
    let entries = body["data"].as_array().ok_or(CatalogError::Schema)?;
    let mut models = Vec::new();
    for entry in entries {
        if entry["type"]
            .as_str()
            .is_some_and(|kind| NON_TEXT_TYPES.contains(&kind))
        {
            continue;
        }
        let id = entry["id"]
            .as_str()
            .filter(|id| !id.trim().is_empty() && !id.contains(key))
            .ok_or(CatalogError::Schema)?;
        let spec = if venice {
            &entry["model_spec"]
        } else {
            &Value::Null
        };
        let name = optional_text(&spec["name"], key)?;
        let description = optional_text(&spec["description"], key)?;
        let privacy = match spec["privacy"].as_str() {
            Some("private") => Some(ModelPrivacy::Private),
            Some("anonymized") => Some(ModelPrivacy::Anonymized),
            _ => None,
        };
        let uncensored = spec["uncensored"].as_bool() == Some(true);
        let capabilities = &spec["capabilities"];
        let code = capabilities["optimizedForCode"].as_bool() == Some(true);
        let created = entry["created"]
            .as_f64()
            .filter(|value| value.is_finite() && *value > 0.0);
        let beta = spec["betaModel"].as_bool() == Some(true);
        let reasoning_efforts = reasoning_efforts(capabilities);
        let default_reasoning_effort = reasoning_efforts.as_ref().and_then(|_| {
            let default = capabilities["defaultReasoningEffort"].as_str()?;
            REASONING_EFFORTS
                .into_iter()
                .find(|effort| effort.cli_value() == default)
        });
        let pricing = &spec["pricing"];
        // Venice nennt Preise für Textmodelle in USD je Million. Generisches /models legt
        // kein Preisfeld und keine Einheit fest. Staffelpreise sind keine festen Tarife.
        let flat_pricing = pricing.as_object().filter(|fields| {
            fields.keys().all(|field| {
                matches!(
                    field.as_str(),
                    "input" | "output" | "cache_input" | "cache_write" | "cache_write_1h"
                )
            })
        });
        let price =
            |field: &str| flat_pricing.and_then(|fields| json_decimal(&fields.get(field)?["usd"]));
        models.push(CatalogModel {
            id: id.to_owned(),
            name,
            description,
            privacy,
            uncensored,
            code,
            created,
            beta,
            context_tokens: positive_tokens(&spec["availableContextTokens"]),
            max_output: positive_tokens(&spec["maxCompletionTokens"]),
            tools: capabilities["supportsFunctionCalling"].as_bool(),
            vision: capabilities["supportsVision"].as_bool(),
            reasoning_efforts,
            default_reasoning_effort,
            offline: spec["offline"].as_bool() == Some(true),
            input_usd_per_million: price("input"),
            output_usd_per_million: price("output"),
            cache_read_usd_per_million: price("cache_input"),
            cache_write_usd_per_million: if pricing.get("cache_write_1h").is_some() {
                None
            } else {
                price("cache_write")
            },
            ambiguous_budget_terms: flat_pricing.is_none_or(|fields| {
                fields.contains_key("cache_write_1h")
                    || fields.keys().any(|field| price(field).is_none())
            }),
        });
    }
    models.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    if models.windows(2).any(|pair| pair[0].id == pair[1].id) {
        return Err(CatalogError::Schema);
    }
    Ok(models)
}

fn reasoning_efforts(capabilities: &Value) -> Option<Vec<Effort>> {
    if capabilities["supportsReasoningEffort"].as_bool() == Some(false) {
        return None;
    }
    let advertised = capabilities["reasoningEffortOptions"].as_array()?;
    let efforts: Vec<Effort> = REASONING_EFFORTS
        .into_iter()
        .filter(|effort| {
            advertised
                .iter()
                .any(|option| option.as_str() == Some(effort.cli_value()))
        })
        .collect();
    (!efforts.is_empty()).then_some(efforts)
}

fn optional_text(value: &Value, key: &str) -> Result<Option<String>, CatalogError> {
    let Some(text) = value.as_str() else {
        return Ok(None);
    };
    if text.contains(key) {
        return Err(CatalogError::Schema);
    }
    let trimmed = text.trim();
    Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
}

fn positive_tokens(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?)
        .ok()
        .filter(|count| *count > 0)
}

pub(crate) fn json_decimal(value: &Value) -> Option<String> {
    // Kommazahlen kommen als kürzeste f64-Darstellung an, Exponenten werden hier aufgelöst.
    // `arbitrary_precision` bleibt aus: es bricht das Lesen von `f64` in getaggten Enums (Chat-Verlauf).
    let number = value.as_number()?.to_string();
    if number.starts_with('-') || number.len() > 64 {
        return None;
    }
    let Some((mantissa, exponent)) = number.split_once(['e', 'E']) else {
        return Some(number);
    };
    let exponent = exponent.parse::<i32>().ok()?;
    if !(-64..=64).contains(&exponent) {
        return None;
    }
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{whole}{fraction}");
    let point = i32::try_from(whole.len()).ok()? + exponent;
    if point <= 0 {
        return Some(format!(
            "0.{}{digits}",
            "0".repeat(point.unsigned_abs() as usize)
        ));
    }
    let point = usize::try_from(point).ok()?;
    if point >= digits.len() {
        let integer = format!("{digits}{}", "0".repeat(point - digits.len()));
        return Some(decimal_integer(&integer).to_owned());
    }
    Some(format!(
        "{}.{}",
        decimal_integer(&digits[..point]),
        &digits[point..]
    ))
}

fn decimal_integer(digits: &str) -> &str {
    let significant = digits.trim_start_matches('0');
    if significant.is_empty() {
        "0"
    } else {
        significant
    }
}
