//! Fehlerangaben des Cloud-Anbieters. Nur Kennung und Status gehen in Fehlermeldungen; der
//! Meldungstext kann die Anfrage zitieren und bleibt im Cloud-Protokoll der Session.
use serde_json::Value;

use super::Completion;
use super::response::status_message;

const MAX_CODE_CHARS: usize = 48;
const MAX_MESSAGE_CHARS: usize = 300;

pub(super) struct ProviderFault {
    code: Option<String>,
    status: Option<u16>,
    message: Option<String>,
    retry_after_seconds: Option<u64>,
}

impl ProviderFault {
    /// `None`, wenn die Antwort keinen Fehler trägt.
    pub fn find(body: &Value) -> Option<Self> {
        body.get("error")
            .filter(|error: &&Value| !error.is_null())
            .map(|_| Self::read(body))
    }

    /// Anbieter legen die Kennung in `error.code`, `code`, `error.status` oder direkt in `error` ab.
    pub fn read(body: &Value) -> Self {
        let error = &body["error"];
        let fields = [
            &error["code"],
            &body["code"],
            &error["status"],
            &body["status"],
            error,
            &error["type"],
        ];
        let code = fields.iter().find_map(|field| identifier(field));
        let status = fields
            .iter()
            .find_map(|field| http_status(field))
            .or_else(|| code.as_deref().and_then(status_of_code));
        Self {
            status,
            message: error
                .as_str()
                .or_else(|| error["message"].as_str())
                .map(one_line),
            retry_after_seconds: error["retry_after"]
                .as_u64()
                .or_else(|| body["retry_after"].as_u64()),
            code,
        }
    }

    /// Dieselbe Anfrage kann beim nächsten Mal gelingen. Eine unbekannte Kennung zählt nur dann
    /// dazu, wenn schon Inhalt kam: eine teilweise beantwortete Anfrage war gültig.
    pub fn is_repeatable(&self, has_content: bool) -> bool {
        match self.status {
            Some(408 | 429 | 500..=599) => true,
            Some(_) => false,
            None => has_content,
        }
    }

    pub fn describe(&self, has_content: bool) -> String {
        let sentence = match self.status {
            Some(status @ (401 | 402 | 429)) => status_message(status),
            _ if has_content => {
                "Der Cloud-Anbieter hat die laufende Antwort abgebrochen.".to_owned()
            }
            status => status_message(status.unwrap_or(0)),
        };
        let code = match (&self.code, self.status) {
            (Some(code), _) => code.clone(),
            (None, Some(status)) => format!("HTTP {status}"),
            (None, None) => "nicht angegeben".to_owned(),
        };
        format!("{sentence} Fehlercode: {code}.")
    }

    /// Die Meldung zu einem HTTP-Fehler; der Status steht schon darin.
    pub fn describe_status(&self, status: u16) -> String {
        let sentence = status_message(status);
        match &self.code {
            Some(code) => format!("{sentence} Fehlercode: {code}."),
            None => sentence,
        }
    }

    /// Kostenfrei abgewiesen ist eine Anfrage nur, wenn vor dem Fehler kein Inhalt kam.
    pub fn record(self, has_content: bool, completion: &mut Completion) {
        completion.provider_rejected = !has_content
            && self.code.as_deref().is_some_and(|code: &str| {
                matches!(
                    code.to_ascii_lowercase().as_str(),
                    "model_offline"
                        | "model_at_capacity"
                        | "rate_limit_exceeded"
                        | "model_overloaded"
                )
            });
        completion.retry_after_seconds = self.retry_after_seconds;
        completion.provider_message = self.message;
    }
}

/// Nur Buchstaben und Trennzeichen: Meldungstexte und Schlüssel sehen anders aus.
fn identifier(field: &Value) -> Option<String> {
    field
        .as_str()
        .filter(|text: &&str| {
            (1..=MAX_CODE_CHARS).contains(&text.len())
                && text.bytes().any(|byte: u8| byte.is_ascii_alphabetic())
                && text
                    .bytes()
                    .all(|byte: u8| byte.is_ascii_alphabetic() || b"_-.".contains(&byte))
        })
        .map(str::to_owned)
}

fn http_status(field: &Value) -> Option<u16> {
    field
        .as_u64()
        .and_then(|number: u64| u16::try_from(number).ok())
        .or_else(|| field.as_str().and_then(|text: &str| text.parse().ok()))
        .filter(|status: &u16| (400..=599).contains(status))
}

fn status_of_code(code: &str) -> Option<u16> {
    let status = match code.to_ascii_lowercase().as_str() {
        "invalid_request" | "invalid_model" | "too_many_tokens" | "context_length_exceeded" => 400,
        "invalid_api_key" | "authentication_failed" | "authentication_failed_inactive_key" => 401,
        "insufficient_credits"
        | "insufficient_balance"
        | "api_key_diem_spend_limit_exceeded"
        | "api_key_usd_spend_limit_exceeded" => 402,
        "unauthorized" | "api_access_disabled" => 403,
        "model_not_found" => 404,
        "payload_too_large" => 413,
        "content_policy_violation" | "adult_content_not_supported" => 422,
        "rate_limit_exceeded" | "model_overloaded" => 429,
        "inference_failed" | "unknown_error" | "server_error" => 500,
        "upstream_inference_failed" => 502,
        "model_offline" | "model_at_capacity" => 503,
        "request_timeout" => 504,
        _ => return None,
    };
    Some(status)
}

fn one_line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .join(" ")
        .chars()
        .filter(|character: &char| !character.is_control())
        .take(MAX_MESSAGE_CHARS)
        .collect()
}
