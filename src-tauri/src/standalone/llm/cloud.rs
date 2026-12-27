//! Versand an die gespeicherte Anbieterrevision. Ein Tool-Ergebnis darf erst nach der Buchung
//! an die Turn-Schleife weitergegeben werden.
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ureq::http::header::{AUTHORIZATION, HeaderValue};
use url::Url;
use uuid::Uuid;

use super::response::{self, Protocol, StreamError};
use super::{CONNECT_TIMEOUT, ChatRequest, Completion, LlmError, request_body};
use crate::db::cloud_costs::{self, Cost, Release, Settlement, Usage};
use crate::db::{self, Database, model_catalogs, model_providers};
use crate::error::CommandError;
use crate::providers::budget::{BudgetError, RequestBounds};
use crate::providers::{self, CatalogModel, ProviderError, ProviderService};

const UNKNOWN_CONTEXT_WINDOW: u32 = 8_192;
const DEFAULT_OUTPUT_LIMIT: u32 = 4_096;
const CLOUD_READ_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_REPLY_BYTES: u64 = 32 * 1024 * 1024;
const INVALID_SCOPE: &str = "Dem Cloud-Aufruf fehlt die passende Autark-Session oder Station.";
const UNREADABLE_REPLY: &str = "Die Antwort des Cloud-Anbieters ist nicht lesbar.";

/// Interne Startargumente, ohne URL oder Zugangsdaten.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CloudReference {
    pub provider_id: String,
    pub revision: u32,
    pub model_id: String,
    pub session_id: String,
    pub station_id: Option<String>,
}

impl CloudReference {
    pub fn model_metadata(&self, database: &Database) -> Result<(u32, bool), CommandError> {
        database.with(|connection| self.metadata_in(connection))
    }

    pub(crate) fn metadata_in(&self, connection: &Connection) -> Result<(u32, bool), CommandError> {
        self.provider_url(connection)?;
        let entry = model_catalogs::known_entry(
            connection, &self.provider_id, self.revision, &self.model_id,
        )?.ok_or_else(|| CommandError::LocalModelUnavailable(format!(
            "Das Modell „{}“ fehlt im Katalog des gewählten Cloud-Anbieters. Aktualisiere den Katalog oder wähle dort ein anderes Modell.",
            self.model_id,
        )))?;
        let model: CatalogModel = serde_json::from_str(&entry).map_err(|_| {
            CommandError::Database("Der Modellkatalog ist nicht lesbar.".to_owned())
        })?;
        if model.offline {
            return Err(CommandError::LocalModelUnavailable(
                BudgetError::Offline.to_string(),
            ));
        }
        if model.tools == Some(false) {
            return Err(CommandError::LocalModelUnavailable(format!(
                "Das Modell „{}“ unterstützt keine Werkzeuge für Autark.",
                self.model_id,
            )));
        }
        Ok((
            model.context_tokens.unwrap_or(UNKNOWN_CONTEXT_WINDOW),
            model.vision == Some(true),
        ))
    }

    fn provider_url(&self, connection: &Connection) -> Result<String, CommandError> {
        let provider = model_providers::active(connection, &self.provider_id)?
            .filter(|provider| provider.revision == self.revision)
            .ok_or_else(|| {
                CommandError::LocalModelUnavailable(BudgetError::ProviderChanged.to_string())
            })?;
        providers::normalize_url(&provider.base_url)
            .map_err(|error| CommandError::LocalModelUnavailable(error.to_string()))
    }

    fn check_scope(&self, connection: &Connection) -> Result<(), CommandError> {
        let standalone: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM sessions WHERE id = ?1 AND operating_mode = 'standalone'
                AND cloud_provider_id = ?2 AND cloud_active_model_id = ?3 AND target_locked = 1)",
            [&self.session_id, &self.provider_id, &self.model_id],
            |row| row.get(0),
        )?;
        let station = db::implementations::station_of_session(connection, &self.session_id)?;
        if !standalone || self.station_id.as_deref() != station.as_ref().map(|(_, id)| id.as_str())
        {
            return Err(CommandError::LocalModelUnavailable(
                INVALID_SCOPE.to_owned(),
            ));
        }
        Ok(())
    }
}

pub(crate) struct CloudConnection {
    reference: CloudReference,
    database: Database,
    providers: ProviderService,
}

impl CloudConnection {
    pub fn open(data_dir: &Path, reference: CloudReference) -> Result<(Self, u32, bool), String> {
        let database =
            Database::open_existing(&data_dir.join(db::FILE_NAME)).map_err(command_message)?;
        database
            .with(|connection| reference.check_scope(connection))
            .map_err(command_message)?;
        let (window, vision) = reference
            .model_metadata(&database)
            .map_err(command_message)?;
        Ok((
            Self {
                reference,
                database,
                providers: ProviderService::new(data_dir),
            },
            window,
            vision,
        ))
    }

    pub(super) fn complete(
        &self,
        request: &ChatRequest<'_>,
        cancel: &AtomicBool,
    ) -> Result<Completion, LlmError> {
        response::check_cancel(cancel)?;
        let target = &self.reference;
        if request.model != target.model_id {
            return Err(LlmError::Failed(INVALID_SCOPE.to_owned()));
        }
        let base_url = self
            .database
            .with(|connection| {
                target.check_scope(connection)?;
                target.metadata_in(connection)?;
                target.provider_url(connection)
            })
            .map_err(command_message)
            .map_err(LlmError::Failed)?;
        response::check_cancel(cancel)?;

        let venice = base_url == providers::VENICE;
        // Nur für Venice liegen in dieser Phase belegte Preise und ein Ausgabelimit inklusive
        // Reasoning vor. Die API-eigene Websuche und das Scraping bleiben ausgeschaltet.
        let bounds = venice.then_some(RequestBounds {
            max_output: u32::MAX,
            extra_nanodollars: 0,
        });
        let (quote, model, limited) = self.providers.chat_quote(
            &self.database,
            &target.provider_id,
            target.revision,
            &target.model_id,
            bounds,
        )?;
        check_capabilities(request, model.as_ref())?;
        let stream = !(venice && limited);
        let output_limit = quote.output_limit().unwrap_or_else(|| {
            model
                .as_ref()
                .and_then(|model| model.max_output)
                .unwrap_or(DEFAULT_OUTPUT_LIMIT)
        });
        let mut body = request_body(request, stream);
        body["max_completion_tokens"] = Value::from(output_limit);
        if venice {
            body["venice_parameters"] = json!({
                "enable_web_search": "off",
                "enable_web_scraping": false,
            });
        }
        let body = body.to_string();
        let mut url = Url::parse(&base_url)
            .map_err(|_| LlmError::Failed(ProviderError::InvalidUrl.to_string()))?;
        url.path_segments_mut()
            .map_err(|_| LlmError::Failed(ProviderError::InvalidUrl.to_string()))?
            .pop_if_empty()
            .extend(["chat", "completions"]);
        response::check_cancel(cancel)?;
        let key = self
            .providers
            .chat_key(&self.database, &target.provider_id, target.revision)
            .map_err(|error| {
                LlmError::Failed(match error {
                    ProviderError::KeyRequired => {
                        "Für den Cloud-Anbieter ist kein API-Schlüssel gespeichert.".to_owned()
                    }
                    other => other.to_string(),
                })
            })?;
        let mut authorization = HeaderValue::from_str(&format!("Bearer {key}"))
            .map_err(|_| LlmError::Failed(ProviderError::InvalidKey.to_string()))?;
        authorization.set_sensitive(true);

        // Ein neuer Agent hat keinen Pool mit stale Verbindungen. HTTPS und null Weiterleitungen
        // kommen aus den gemeinsamen Vorgaben für Anbieter.
        let agent = providers::http_agent();
        let post = agent
            .post(url.as_str())
            .header("Content-Type", "application/json")
            .header(AUTHORIZATION, authorization)
            .config()
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_recv_response(Some(CLOUD_READ_TIMEOUT))
            .timeout_recv_body(Some(CLOUD_READ_TIMEOUT))
            .build();
        let attempt = Uuid::new_v4();
        self.book(|connection| {
            cloud_costs::reserve(
                connection,
                attempt,
                cloud_costs::CloudTarget {
                    session_id: &target.session_id,
                    station_id: target.station_id.as_deref(),
                },
                &quote,
            )
        })?;
        let ready = (|| {
            response::check_cancel(cancel)?;
            self.book(|connection| cloud_costs::mark_sent(connection, attempt))?;
            Ok::<_, LlmError>(())
        })();
        if let Err(error) = ready {
            self.book(|connection| cloud_costs::release(connection, attempt, Release::Unsent))?;
            return Err(error);
        }
        if response::check_cancel(cancel).is_err() {
            self.book(|connection| {
                cloud_costs::release(connection, attempt, Release::ConfirmedFree)
            })?;
            return Err(LlmError::Cancelled);
        }

        let mut completion = Completion::default();
        let sent = match post.send(body) {
            Ok(response) => read_reply(response, stream, cancel, &mut completion),
            Err(_) => Err(StreamError::Failed(
                "Der Cloud-Anbieter ist nicht erreichbar.".to_owned(),
            )),
        };
        // Auch bei fehlerhaftem Modellinhalt, Abbruch oder Statusfehler bleibt ein Beleg verwertbar.
        // Ohne USD-Beleg trägt die offene Buchung weiter die Reservierung.
        self.settle(attempt, &completion)?;
        response::check_cancel(cancel)?;
        sent?;
        if contains_key(&completion, &key) {
            return Err(LlmError::Failed(UNREADABLE_REPLY.to_owned()));
        }
        Ok(completion)
    }

    fn book<T>(
        &self,
        operation: impl FnOnce(&mut Connection) -> Result<T, BudgetError>,
    ) -> Result<T, BudgetError> {
        self.database
            .with(|connection| Ok(operation(connection)))
            .map_err(|_| BudgetError::Database)?
    }

    fn settle(&self, attempt: Uuid, completion: &Completion) -> Result<(), BudgetError> {
        let settlement = self.book(|connection| {
            cloud_costs::settle(
                connection,
                attempt,
                &Usage {
                    input: completion.prompt_tokens,
                    output: completion.completion_tokens,
                    cache_read: completion.cache_read_tokens,
                    cache_write: completion.cache_write_tokens,
                },
                &Cost {
                    usd: completion.cost_usd.as_deref(),
                    diem: completion.cost_diem.as_deref(),
                    ..Cost::default()
                },
            )
        })?;
        match settlement {
            Settlement::Overrun | Settlement::Conflict => Err(BudgetError::PriceIssue),
            Settlement::Settled | Settlement::Open | Settlement::AlreadySettled => Ok(()),
        }
    }
}

fn command_message(error: CommandError) -> String {
    match error {
        CommandError::LocalModelUnavailable(message) => message,
        _ => BudgetError::Database.to_string(),
    }
}

fn check_capabilities(
    request: &ChatRequest<'_>,
    model: Option<&CatalogModel>,
) -> Result<(), LlmError> {
    if !request.tools.is_empty() && model.is_some_and(|model| model.tools == Some(false)) {
        return Err(LlmError::Failed(
            "Das Cloud-Modell unterstützt keine Werkzeuge.".to_owned(),
        ));
    }
    let has_images = request
        .messages
        .iter()
        .filter_map(|message| message["content"].as_array())
        .flatten()
        .any(|part| part["type"].as_str() == Some("image_url"));
    if has_images && !model.is_some_and(|model| model.vision == Some(true)) {
        return Err(LlmError::Failed(
            "Das Cloud-Modell kann diese Bilder nicht verarbeiten.".to_owned(),
        ));
    }
    Ok(())
}

fn read_reply(
    reply: ureq::http::Response<ureq::Body>,
    stream: bool,
    cancel: &AtomicBool,
    completion: &mut Completion,
) -> Result<(), StreamError> {
    let status = reply.status();
    let reader = reply.into_body().into_reader();
    if !status.is_success() {
        if let Ok(body) = read_json_body(reader, cancel) {
            response::read_receipt(&body, completion);
        }
        return Err(StreamError::Failed(response::status_message(
            status.as_u16(),
        )));
    }
    if stream {
        let reader = BufReader::new(reader.take(MAX_REPLY_BYTES));
        return response::read_stream(reader, cancel, Protocol::Cloud, completion);
    }
    response::read_json(&read_json_body(reader, cancel)?, completion)
}

fn read_json_body(mut reader: impl Read, cancel: &AtomicBool) -> Result<Value, StreamError> {
    let mut body = Vec::new();
    let mut buffer = [0; 8 * 1024];
    loop {
        response::check_cancel(cancel)?;
        let size = reader
            .read(&mut buffer)
            .map_err(|_| StreamError::Failed(UNREADABLE_REPLY.to_owned()))?;
        if size == 0 {
            break;
        }
        body.extend_from_slice(&buffer[..size]);
        if body.len() as u64 > MAX_REPLY_BYTES {
            return Err(StreamError::Failed(UNREADABLE_REPLY.to_owned()));
        }
    }
    serde_json::from_slice(&body).map_err(|_| StreamError::Failed(UNREADABLE_REPLY.to_owned()))
}

fn contains_key(completion: &Completion, key: &str) -> bool {
    completion.reasoning.contains(key)
        || completion
            .finish_reason
            .as_ref()
            .is_some_and(|reason| reason.contains(key))
        || completion.tool_calls.iter().any(|call| {
            call.id.contains(key)
                || call.name.contains(key)
                || text_contains_key(&call.arguments, key)
        })
        || text_contains_key(&completion.text, key)
}

fn text_contains_key(text: &str, key: &str) -> bool {
    text.contains(key)
        || serde_json::from_str(text).is_ok_and(|value| json_contains_key(&value, key))
}

fn json_contains_key(value: &Value, key: &str) -> bool {
    match value {
        Value::String(value) => value.contains(key),
        Value::Array(values) => values.iter().any(|value| json_contains_key(value, key)),
        Value::Object(object) => object
            .iter()
            .any(|(field, value)| field.contains(key) || json_contains_key(value, key)),
        _ => false,
    }
}

impl From<StreamError> for LlmError {
    fn from(error: StreamError) -> Self {
        match error {
            StreamError::Cancelled => Self::Cancelled,
            StreamError::Failed(message) => Self::Failed(message),
        }
    }
}

impl From<BudgetError> for LlmError {
    fn from(error: BudgetError) -> Self {
        Self::Failed(error.to_string())
    }
}
