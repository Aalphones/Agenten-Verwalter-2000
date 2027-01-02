//! Versand an die gespeicherte Anbieterrevision. Ein Tool-Ergebnis darf erst nach der Buchung
//! an die Turn-Schleife weitergegeben werden.
use std::fs::{File, TryLockError};
use std::io::{self, BufReader, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ureq::Timeout;
use ureq::http::HeaderMap;
use ureq::http::header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue, RETRY_AFTER};
use url::Url;
use uuid::Uuid;

use super::fault::ProviderFault;
use super::response::{self, Protocol, StreamError};
use super::{ChatRequest, Completion, LlmError, cloud_transport::Timeouts, request_body};
use crate::agents::event::Effort;
use crate::db::cloud_costs::{self, Cost, Release, Settlement, Usage};
use crate::db::{self, Database, model_catalogs, model_providers};
use crate::error::CommandError;
use crate::providers::budget::{BudgetError, RequestBounds};
use crate::providers::{self, CatalogModel, ProviderError, ProviderService};
use crate::sessions::model::{
    CLOUD_ACTIVITY_PREFIX, CLOUD_MESSAGE_PREFIX, CLOUD_NOTE_PREFIX, CloudActivity, CloudPhase,
};

const UNKNOWN_CONTEXT_WINDOW: u32 = 8_192;
const DEFAULT_OUTPUT_LIMIT: u32 = 4_096;
const MAX_ATTEMPTS: u32 = 3;
const MAX_RETRY_WAIT: Duration = Duration::from_secs(120);
const WAIT_POLL: Duration = Duration::from_millis(100);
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
    effort: Mutex<Option<Effort>>,
    provider_name: String,
    venice: bool,
}

struct AttemptRequest<'a> {
    api_url: &'a Url,
    key: &'a str,
    venice: bool,
    chat: &'a ChatRequest<'a>,
}

enum AttemptResult {
    Complete(Completion),
    /// Nicht versandt, kostenfrei abgewiesen oder unterwegs abgebrochen: ein neuer Versuch lohnt.
    Repeatable {
        message: String,
        retry_after: Option<Duration>,
        rate_limited: bool,
    },
}

impl CloudConnection {
    pub fn open(
        data_dir: &Path,
        reference: CloudReference,
        effort: Option<Effort>,
    ) -> Result<(Self, u32, bool), String> {
        let database =
            Database::open_existing(&data_dir.join(db::FILE_NAME)).map_err(command_message)?;
        database
            .with(|connection| reference.check_scope(connection))
            .map_err(command_message)?;
        let (window, vision) = reference
            .model_metadata(&database)
            .map_err(command_message)?;
        let provider_name = database
            .with(|connection| {
                Ok(model_providers::active(connection, &reference.provider_id)?
                    .filter(|provider| provider.revision == reference.revision)
                    .map(|provider| provider.name))
            })
            .map_err(command_message)?
            .ok_or_else(|| BudgetError::ProviderChanged.to_string())?;
        let venice = database
            .with(|connection| reference.provider_url(connection))
            .map_err(command_message)?
            == providers::VENICE;
        Ok((
            Self {
                reference,
                database,
                providers: ProviderService::new(data_dir),
                effort: Mutex::new(effort),
                provider_name,
                venice,
            },
            window,
            vision,
        ))
    }

    pub(crate) fn is_venice(&self) -> bool {
        self.venice
    }

    pub fn set_effort(&self, effort: Effort) {
        *self.effort.lock().unwrap_or_else(PoisonError::into_inner) = Some(effort);
    }

    pub(super) fn complete(
        &self,
        request: &ChatRequest<'_>,
        cancel: &Arc<AtomicBool>,
    ) -> Result<Completion, LlmError> {
        response::check_cancel(cancel)?;
        let target = &self.reference;
        if request.model != target.model_id {
            return Err(LlmError::Failed(INVALID_SCOPE.to_owned()));
        }
        let slot = self
            .providers
            .lock_file(&target.provider_id, "chat")
            .map_err(|error| LlmError::Failed(error.to_string()))?;
        self.activity(CloudPhase::Queued, None, None);
        let _slot = wait_for_slot(slot, cancel)?;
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

        let mut url = Url::parse(&base_url)
            .map_err(|_| LlmError::Failed(ProviderError::InvalidUrl.to_string()))?;
        url.path_segments_mut()
            .map_err(|_| LlmError::Failed(ProviderError::InvalidUrl.to_string()))?
            .pop_if_empty()
            .extend(["chat", "completions"]);
        let key = self
            .providers
            .chat_key(&self.database, &target.provider_id, target.revision)
            .map_err(|error| LlmError::Failed(error.to_string()))?;
        let request = AttemptRequest {
            api_url: &url,
            key: &key,
            venice: base_url == providers::VENICE,
            chat: request,
        };
        let timeouts = Timeouts::from_env();
        for number in 1..=MAX_ATTEMPTS {
            match self.attempt(&request, &timeouts, number, cancel)? {
                AttemptResult::Complete(completion) => return Ok(completion),
                AttemptResult::Repeatable {
                    message,
                    retry_after,
                    rate_limited,
                } => {
                    if number == MAX_ATTEMPTS
                        || retry_after.is_some_and(|delay| delay > MAX_RETRY_WAIT)
                    {
                        return Err(LlmError::Failed(format!(
                            "{message} Versuch {number} von {MAX_ATTEMPTS}."
                        )));
                    }
                    let delay = retry_after
                        .unwrap_or_default()
                        .max(Duration::from_secs(1 << (number - 1)));
                    self.note(&format!("Nächster Versuch nach {} s", delay.as_secs()));
                    let phase = if rate_limited {
                        CloudPhase::RateLimit
                    } else {
                        CloudPhase::Backoff
                    };
                    self.activity(phase, Some(delay), Some(number));
                    wait(delay, cancel)?;
                }
            }
        }
        unreachable!("Der letzte Versuch liefert das Ergebnis");
    }

    fn attempt(
        &self,
        request: &AttemptRequest<'_>,
        timeouts: &Timeouts,
        number: u32,
        cancel: &Arc<AtomicBool>,
    ) -> Result<AttemptResult, LlmError> {
        response::check_cancel(cancel)?;
        let target = &self.reference;
        self.activity(CloudPhase::Catalog, None, Some(number));
        // Nur für Venice liegen in dieser Phase belegte Preise und ein Ausgabelimit inklusive
        // Reasoning vor. Die API-eigene Websuche und das Scraping bleiben ausgeschaltet.
        let bounds = request.venice.then_some(RequestBounds {
            max_output: u32::MAX,
            extra_nanodollars: 0,
        });
        let (quote, model) = self.providers.chat_quote(
            &self.database,
            &target.provider_id,
            target.revision,
            &target.model_id,
            bounds,
        )?;
        check_capabilities(request.chat, model.as_ref())?;
        let output_limit = quote.output_limit().unwrap_or_else(|| {
            model
                .as_ref()
                .and_then(|model| model.max_output)
                .unwrap_or(DEFAULT_OUTPUT_LIMIT)
        });
        // Venice liefert den Kostenbeleg im letzten SSE-Block vor [DONE].
        let mut body = request_body(request.chat, true);
        body["max_completion_tokens"] = Value::from(output_limit);
        let effort = *self.effort.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(effort) = effort
            && model
                .as_ref()
                .and_then(|model| model.reasoning_efforts.as_ref())
                .is_some_and(|supported| supported.contains(&effort))
        {
            body["reasoning_effort"] = Value::from(effort.cli_value());
        }
        if request.venice {
            body["venice_parameters"] = json!({
                "enable_web_search": "off",
                "enable_web_scraping": false,
            });
        }
        let body = body.to_string();
        response::check_cancel(cancel)?;
        let mut authorization = HeaderValue::from_str(&format!("Bearer {}", request.key))
            .map_err(|_| LlmError::Failed(ProviderError::InvalidKey.to_string()))?;
        authorization.set_sensitive(true);

        let headers_received = Arc::new(AtomicBool::new(false));
        let agent = timeouts.agent(Arc::clone(&headers_received), Arc::clone(cancel));
        let post = agent
            .post(request.api_url.as_str())
            .header("Content-Type", "application/json")
            .header(AUTHORIZATION, authorization);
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

        let started = Instant::now();
        self.activity(CloudPhase::Waiting, Some(timeouts.response), Some(number));
        self.note(&format!(
            "Versuch {number}/{MAX_ATTEMPTS}, Buchung {attempt}, warte auf HTTP-Header"
        ));
        let reply = match post.send(body) {
            Ok(reply) => reply,
            Err(error) => {
                let (message, unsent) = transport_failure(&error, timeouts);
                self.note(&format!(
                    "{message} Nach {:.2} s.",
                    started.elapsed().as_secs_f64()
                ));
                if unsent {
                    self.release_free(attempt)?;
                } else {
                    self.activity(CloudPhase::Interrupted, None, Some(number));
                }
                response::check_cancel(cancel)?;
                return if unsent {
                    Ok(AttemptResult::Repeatable {
                        message,
                        retry_after: None,
                        rate_limited: false,
                    })
                } else {
                    Err(LlmError::Failed(with_open_cost(&message)))
                };
            }
        };
        headers_received.store(true, Ordering::Relaxed);
        let status = reply.status().as_u16();
        if reply.status().is_success() {
            self.activity(CloudPhase::Receiving, Some(timeouts.read), Some(number));
        }
        let request_id = request_id(reply.headers(), request.key).to_owned();
        let header_delay = retry_after(reply.headers());
        self.note(&format!(
            "HTTP {status}, Request-ID {request_id}, erste Antwort nach {:.2} s",
            started.elapsed().as_secs_f64()
        ));
        let mut completion = Completion::default();
        let mut confirmed_rejection = false;
        let sent = read_reply(reply, cancel, &mut completion, &mut confirmed_rejection);

        // Auch bei fehlerhaftem Modellinhalt, Abbruch oder Statusfehler bleibt ein Beleg verwertbar.
        // Ohne USD-Beleg trägt die offene Buchung weiter die Reservierung.
        let no_receipt = completion.cost_usd.is_none()
            && completion.cost_diem.is_none()
            && completion.prompt_tokens.is_none()
            && completion.completion_tokens.is_none();
        let is_free_rejection = sent.is_err()
            && ((request.venice
                && (status == 429 || confirmed_rejection || completion.provider_rejected)
                && no_receipt)
                || (matches!(status, 429 | 500..=599) && explicit_zero_cost(&completion)));
        let booking = if is_free_rejection && no_receipt {
            self.release_free(attempt)?;
            "kostenfrei abgewiesen".to_owned()
        } else {
            self.settle(attempt, &completion)?;
            completion
                .cost_usd
                .as_ref()
                .map_or_else(|| "Kosten offen".to_owned(), |usd| format!("{usd} USD"))
        };
        self.note(&format!(
            "HTTP {status}, Request-ID {request_id}, {booking}, insgesamt {:.2} s",
            started.elapsed().as_secs_f64()
        ));
        response::check_cancel(cancel)?;
        if let Err(error) = sent {
            let (message, is_interrupted) = match error {
                StreamError::Cancelled => return Err(LlmError::Cancelled),
                StreamError::Failed(message) => (message, false),
                StreamError::Interrupted(message) => (message, true),
            };
            self.note_failure(&message, &completion, request.key);
            if status == 200 && !is_free_rejection {
                self.activity(CloudPhase::Interrupted, None, Some(number));
            }
            let has_open_cost = !is_free_rejection
                && completion.cost_usd.is_none()
                && (status == 200 || status >= 500);
            let message = if has_open_cost {
                with_open_cost(&message)
            } else {
                message
            };
            if !is_free_rejection && !is_interrupted {
                return Err(LlmError::Failed(message));
            }
            let retry_after =
                header_delay.max(completion.retry_after_seconds.map(Duration::from_secs));
            return Ok(AttemptResult::Repeatable {
                message,
                retry_after,
                rate_limited: status == 429 || (status == 200 && retry_after.is_some()),
            });
        }
        if contains_key(&completion, request.key) {
            return Err(LlmError::Failed(UNREADABLE_REPLY.to_owned()));
        }
        Ok(AttemptResult::Complete(completion))
    }

    fn release_free(&self, attempt: Uuid) -> Result<(), BudgetError> {
        self.book(|connection| cloud_costs::release(connection, attempt, Release::ConfirmedFree))
    }

    /// Landet auch in `verwalter.log`: nur feste Texte, Zahlen und Kennungen.
    fn note(&self, detail: &str) {
        eprintln!("{CLOUD_NOTE_PREFIX}{detail}");
    }

    fn note_failure(&self, message: &str, completion: &Completion, key: &str) {
        self.note(&format!(
            "{message} Empfangen: {} Zeichen Denktext, {} Zeichen Antwort.",
            completion.reasoning.chars().count(),
            completion.text.chars().count()
        ));
        if let Some(text) = &completion.provider_message
            && !text.contains(key)
        {
            eprintln!("{CLOUD_MESSAGE_PREFIX}{text}");
        }
    }

    pub(crate) fn activity(
        &self,
        phase: CloudPhase,
        timeout: Option<Duration>,
        attempt: Option<u32>,
    ) {
        let billed_usd = self
            .database
            .with(|connection| {
                let mut query = connection.prepare_cached(
                    "SELECT actual_usd, actual_usd_overflow FROM cloud_requests
                 WHERE session_id = ?1 AND status = 'settled' AND actual_usd IS NOT NULL",
                )?;
                let mut rows = query.query([&self.reference.session_id])?;
                let mut total = 0i128;
                while let Some(row) = rows.next()? {
                    if row.get::<_, bool>(1)? {
                        return Ok(None);
                    }
                    total += i128::from(row.get::<_, i64>(0)?);
                }
                Ok(Some(crate::providers::budget::format_usd(total)))
            })
            .ok()
            .flatten();
        let activity = CloudActivity {
            phase,
            model: self.reference.model_id.clone(),
            provider: self.provider_name.clone(),
            started_at: Utc::now().timestamp_millis() as f64,
            timeout_seconds: timeout.and_then(|duration| u32::try_from(duration.as_secs()).ok()),
            attempt,
            max_attempts: MAX_ATTEMPTS,
            billed_usd,
        };
        if let Ok(payload) = serde_json::to_string(&activity) {
            eprintln!("{CLOUD_ACTIVITY_PREFIX}{payload}");
        }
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

fn wait_for_slot(file: File, cancel: &AtomicBool) -> Result<File, LlmError> {
    loop {
        response::check_cancel(cancel)?;
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) => std::thread::sleep(WAIT_POLL),
            Err(TryLockError::Error(_)) => {
                return Err(LlmError::Failed(
                    "Die Warteschlange des Cloud-Anbieters ist nicht verfügbar.".to_owned(),
                ));
            }
        }
    }
}

fn wait(duration: Duration, cancel: &AtomicBool) -> Result<(), LlmError> {
    let start = Instant::now();
    loop {
        response::check_cancel(cancel)?;
        let remaining = duration.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Ok(());
        }
        std::thread::sleep(remaining.min(WAIT_POLL));
    }
}

fn transport_failure(error: &ureq::Error, timeouts: &Timeouts) -> (String, bool) {
    let (detail, unsent) = match error {
        ureq::Error::HostNotFound => (
            "Der Hostname des Cloud-Anbieters konnte nicht aufgelöst werden.",
            true,
        ),
        ureq::Error::ConnectionFailed
        | ureq::Error::Timeout(Timeout::Connect | Timeout::Resolve) => (
            "Die Verbindung zum Cloud-Anbieter konnte nicht aufgebaut werden.",
            true,
        ),
        ureq::Error::Timeout(Timeout::RecvResponse) => {
            return (
                format!(
                    "Der Cloud-Anbieter hat innerhalb von {} s keine HTTP-Antwort begonnen.",
                    timeouts.response.as_secs()
                ),
                false,
            );
        }
        ureq::Error::Timeout(_) => (
            "Die Übertragung zum Cloud-Anbieter hat zu lange gedauert.",
            false,
        ),
        ureq::Error::Io(error) if error.kind() == io::ErrorKind::ConnectionReset => (
            "Die Verbindung wurde vor der HTTP-Antwort zurückgesetzt.",
            false,
        ),
        ureq::Error::Io(error) if error.kind() == io::ErrorKind::BrokenPipe => (
            "Die Verbindung wurde beim Senden der Anfrage geschlossen.",
            false,
        ),
        ureq::Error::Protocol(_) => (
            "Der Cloud-Anbieter lieferte eine ungültige HTTP-Antwort.",
            false,
        ),
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => (
            "Die verschlüsselte Verbindung zum Cloud-Anbieter ist fehlgeschlagen.",
            false,
        ),
        _ => (
            "Der Transport zum Cloud-Anbieter ist vor der HTTP-Antwort fehlgeschlagen.",
            false,
        ),
    };
    (detail.to_owned(), unsent)
}

fn with_open_cost(message: &str) -> String {
    format!("{message} Die Kosten dieses Versuchs sind noch offen.")
}

fn explicit_zero_cost(completion: &Completion) -> bool {
    let zero = |amount: &str| crate::providers::budget::canonical(amount) == Some("0");
    completion.cost_usd.as_deref().is_some_and(zero)
        && completion.cost_diem.as_deref().is_none_or(zero)
}

fn request_id<'a>(headers: &'a HeaderMap, key: &str) -> &'a str {
    headers
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .filter(|value| uuid::Uuid::parse_str(value).is_ok() && !value.contains(key))
        .unwrap_or("–")
}

fn retry_after(headers: &HeaderMap) -> Option<Duration> {
    let value = headers.get(RETRY_AFTER)?.to_str().ok()?.trim();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    let date = DateTime::parse_from_rfc2822(value).ok()?;
    Some(
        (date.with_timezone(&Utc) - Utc::now())
            .to_std()
            .unwrap_or_default(),
    )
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
    cancel: &AtomicBool,
    completion: &mut Completion,
    confirmed_rejection: &mut bool,
) -> Result<(), StreamError> {
    let status = reply.status();
    let is_json = reply
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case("application/json"));
    let reader = reply.into_body().into_reader();
    if !status.is_success() {
        let mut message = response::status_message(status.as_u16());
        if let Ok(body) = read_json_body(reader, cancel) {
            response::read_receipt(&body, completion);
            let fault = ProviderFault::read(&body);
            message = fault.describe_status(status.as_u16());
            fault.record(false, completion);
            *confirmed_rejection =
                status.is_server_error() && body["credits_refunded"].as_bool() == Some(true);
        }
        return Err(if status.is_server_error() {
            StreamError::Interrupted(message)
        } else {
            StreamError::Failed(message)
        });
    }
    if is_json {
        return response::read_json(&read_json_body(reader, cancel)?, completion);
    }
    let reader = BufReader::new(reader.take(MAX_REPLY_BYTES));
    response::read_stream(reader, cancel, Protocol::Cloud, completion)
}

fn read_json_body(mut reader: impl Read, cancel: &AtomicBool) -> Result<Value, StreamError> {
    let mut body = Vec::new();
    let mut buffer = [0; 8 * 1024];
    loop {
        response::check_cancel(cancel)?;
        let size = reader.read(&mut buffer).map_err(|error| {
            let message = if super::cloud_transport::is_read_timeout(&error) {
                "Der Cloud-Anbieter hat die Antwort nicht weiter übertragen."
            } else {
                "Die Verbindung wurde während der Cloud-Antwort unterbrochen."
            };
            StreamError::Interrupted(message.to_owned())
        })?;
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
            StreamError::Failed(message) | StreamError::Interrupted(message) => {
                Self::Failed(message)
            }
        }
    }
}

impl From<BudgetError> for LlmError {
    fn from(error: BudgetError) -> Self {
        Self::Failed(error.to_string())
    }
}
