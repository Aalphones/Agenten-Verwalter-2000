//! Antwortkörper und Abrechnungsdaten werden unabhängig ausgewertet.
use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::io::{self, BufRead};
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use super::fault::ProviderFault;
use super::{Completion, ToolCall};
use crate::providers::json_decimal;

const DATA_PREFIX: &str = "data:";
const DONE_MARKER: &str = "[DONE]";
const INVALID_RESPONSE: &str = "Die Antwort des Cloud-Anbieters ist nicht lesbar.";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Protocol {
    Local,
    Cloud,
}

pub(super) enum StreamError {
    Cancelled,
    Failed(String),
    /// Die Anfrage war gültig, die Antwort kam nicht vollständig an; ein neuer Versuch kann gelingen.
    Interrupted(String),
}

impl StreamError {
    fn invalid_response() -> Self {
        Self::Failed(INVALID_RESPONSE.to_owned())
    }

    fn provider(
        response: &Value,
        protocol: Protocol,
        has_calls: bool,
        completion: &mut Completion,
    ) -> Option<Self> {
        if protocol == Protocol::Local {
            return response
                .get("error")
                .filter(|error| !error.is_null())
                .map(|error| Self::Failed(error_text(error)));
        }
        let fault = ProviderFault::find(response)?;
        let has_content =
            has_calls || !completion.text.is_empty() || !completion.reasoning.is_empty();
        let message = fault.describe(has_content);
        let error = if fault.is_repeatable(has_content) {
            Self::Interrupted(message)
        } else {
            Self::Failed(message)
        };
        fault.record(has_content, completion);
        Some(error)
    }
}

pub(super) fn status_message(status: u16) -> String {
    match status {
        0 => "Der Cloud-Anbieter hat den Modellaufruf abgelehnt.".to_owned(),
        401 => "Der Cloud-Anbieter hat den API-Schlüssel abgelehnt.".to_owned(),
        402 => "Das Guthaben beim Cloud-Anbieter reicht für den Modellaufruf nicht aus.".to_owned(),
        429 => "Der Cloud-Anbieter begrenzt zurzeit weitere Modellaufrufe.".to_owned(),
        300..=399 => "Der Cloud-Anbieter hat den Modellaufruf umgeleitet.".to_owned(),
        _ => format!("Der Cloud-Anbieter antwortet mit HTTP {status}."),
    }
}

/// Kennung und Name kommen mit dem ersten Stück, die Argumente in Teilen.
#[derive(Default)]
struct PartialCall {
    id: Option<String>,
    name: String,
    arguments: String,
}

/// LM Studio akzeptiert auch Dateiende. Ein Cloud-Stream gibt Aufrufe erst bei [DONE] frei.
pub(super) fn read_stream(
    mut reader: impl BufRead,
    cancel: &AtomicBool,
    protocol: Protocol,
    completion: &mut Completion,
) -> Result<(), StreamError> {
    let mut calls = BTreeMap::new();
    let mut buffer = Vec::new();
    let mut provider_error = None;
    loop {
        check_cancel(cancel)?;
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer) {
            Ok(0) if protocol == Protocol::Local => break,
            Ok(0) => {
                check_cancel(cancel)?;
                return Err(provider_error.unwrap_or_else(|| {
                    StreamError::Interrupted("Der Cloud-Stream endete vor [DONE].".to_owned())
                }));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) if protocol == Protocol::Local => {
                return Err(StreamError::Failed(error.to_string()));
            }
            Err(error) => {
                check_cancel(cancel)?;
                return Err(provider_error.unwrap_or_else(|| {
                    let message = if super::cloud_transport::is_read_timeout(&error) {
                        "Im Cloud-Stream sind keine weiteren Daten eingetroffen."
                    } else {
                        "Die Verbindung wurde während des Cloud-Streams unterbrochen."
                    };
                    StreamError::Interrupted(message.to_owned())
                }));
            }
        }
        let line = match protocol {
            Protocol::Local => String::from_utf8_lossy(&buffer),
            Protocol::Cloud => Cow::Borrowed(
                std::str::from_utf8(&buffer).map_err(|_| StreamError::invalid_response())?,
            ),
        };
        let Some(data) = line.trim().strip_prefix(DATA_PREFIX) else {
            continue;
        };
        let data = data.trim_start();
        if data == DONE_MARKER {
            break;
        }
        let chunk: Value = serde_json::from_str(data).map_err(|error| {
            if protocol == Protocol::Cloud {
                StreamError::invalid_response()
            } else {
                StreamError::Failed(format!("Antwort nicht lesbar: {error}"))
            }
        })?;
        if protocol == Protocol::Cloud && !chunk.is_object() {
            return Err(StreamError::invalid_response());
        }
        read_receipt(&chunk, completion);
        check_cancel(cancel)?;
        if provider_error.is_none() {
            provider_error = StreamError::provider(&chunk, protocol, !calls.is_empty(), completion);
        }
        if provider_error.is_some() && protocol == Protocol::Local {
            break;
        }
        if provider_error.is_none() {
            apply_chunk(&chunk, completion, &mut calls);
        }
    }
    check_cancel(cancel)?;
    if let Some(error) = provider_error {
        return Err(error);
    }
    finish_calls(calls, completion, protocol)
}

pub(super) fn read_json(response: &Value, completion: &mut Completion) -> Result<(), StreamError> {
    read_receipt(response, completion);
    if let Some(error) = StreamError::provider(response, Protocol::Cloud, false, completion) {
        return Err(error);
    }
    let choice = response
        .pointer("/choices/0")
        .ok_or_else(StreamError::invalid_response)?;
    let message = choice
        .get("message")
        .filter(|message| message.is_object())
        .ok_or_else(StreamError::invalid_response)?;
    let mut calls = BTreeMap::new();
    apply_choice(choice, message, false, completion, &mut calls);
    finish_calls(calls, completion, Protocol::Cloud)
}

pub(super) fn check_cancel(cancel: &AtomicBool) -> Result<(), StreamError> {
    if cancel.load(Ordering::SeqCst) {
        return Err(StreamError::Cancelled);
    }
    Ok(())
}

pub(super) fn read_receipt(response: &Value, completion: &mut Completion) {
    if let Some(usage) = response.get("usage").filter(|usage| usage.is_object()) {
        // Die Angaben sind kumulativ. Cache-Lese-Token sind im Prompt-Gesamtwert enthalten.
        let input = token_count(usage.get("prompt_tokens"));
        let output = token_count(usage.get("completion_tokens"));
        let complete_usage = input.is_some() && output.is_some();
        let previous_complete =
            completion.prompt_tokens.is_some() && completion.completion_tokens.is_some();
        if complete_usage || !previous_complete {
            completion.prompt_tokens = input;
            completion.completion_tokens = output;
            let details = &usage["prompt_tokens_details"];
            completion.cache_read_tokens = token_count(details.get("cached_tokens"))
                .or_else(|| token_count(usage.get("cache_read_input_tokens")));
            completion.cache_write_tokens = token_count(details.get("cache_write_tokens"))
                .or_else(|| token_count(details.get("cache_creation_input_tokens")))
                .or_else(|| token_count(usage.get("cache_creation_input_tokens")));
        }
    }
    if let Some(cost) = response.get("cost").filter(|cost| cost.is_object()) {
        completion.cost_usd = cost.get("usd").and_then(json_decimal);
        completion.cost_diem = cost.get("diem").and_then(json_decimal);
    }
}

fn token_count(value: Option<&Value>) -> Option<u32> {
    u32::try_from(value?.as_u64()?).ok()
}

fn apply_chunk(chunk: &Value, completion: &mut Completion, calls: &mut BTreeMap<u64, PartialCall>) {
    if let Some(choice) = chunk.pointer("/choices/0") {
        apply_choice(choice, &choice["delta"], true, completion, calls);
    }
}

fn apply_choice(
    choice: &Value,
    message: &Value,
    stream: bool,
    completion: &mut Completion,
    calls: &mut BTreeMap<u64, PartialCall>,
) {
    if let Some(reason) = choice.get("finish_reason").and_then(Value::as_str) {
        completion.finish_reason = Some(reason.to_owned());
    }
    if let Some(text) = message.get("content").and_then(Value::as_str) {
        completion.text.push_str(text);
    }
    if let Some(reasoning) = message.get("reasoning_content").and_then(Value::as_str) {
        completion.reasoning.push_str(reasoning);
    }
    for (position, part) in message
        .get("tool_calls")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let index = if stream {
            part.get("index").and_then(Value::as_u64).unwrap_or(0)
        } else {
            position as u64
        };
        let call = calls.entry(index).or_default();
        if call.id.is_none() {
            call.id = part
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
                .map(str::to_owned);
        }
        if call.name.is_empty()
            && let Some(name) = part.pointer("/function/name").and_then(Value::as_str)
        {
            call.name = name.to_owned();
        }
        if let Some(arguments) = part.pointer("/function/arguments").and_then(Value::as_str) {
            call.arguments.push_str(arguments);
        }
    }
}

fn finish_calls(
    calls: BTreeMap<u64, PartialCall>,
    completion: &mut Completion,
    protocol: Protocol,
) -> Result<(), StreamError> {
    let mut ids = HashSet::new();
    let mut tool_calls = Vec::new();
    if protocol == Protocol::Cloud
        && !calls.is_empty()
        && matches!(
            completion.finish_reason.as_deref(),
            Some("length" | "content_filter")
        )
    {
        return Err(StreamError::invalid_response());
    }
    for call in calls.into_values() {
        // Der Verwalter ordnet Werkzeugergebnisse über die Kennung zu.
        let id = call
            .id
            .unwrap_or_else(|| format!("call_{}", uuid::Uuid::new_v4().simple()));
        if protocol == Protocol::Cloud
            && (call.name.is_empty()
                || !ids.insert(id.clone())
                || !serde_json::from_str::<Value>(&call.arguments)
                    .is_ok_and(|arguments| arguments.is_object()))
        {
            return Err(StreamError::invalid_response());
        }
        tool_calls.push(ToolCall {
            id,
            name: call.name,
            arguments: call.arguments,
        });
    }
    completion.tool_calls = tool_calls;
    Ok(())
}

fn error_text(error: &Value) -> String {
    match error {
        Value::String(text) => text.clone(),
        other => other
            .get("message")
            .and_then(Value::as_str)
            .map_or_else(|| other.to_string(), str::to_owned),
    }
}
