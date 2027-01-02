//! Gemeinsamer Versandweg für OpenAI-kompatible Modellaufrufe.
mod cloud;
mod cloud_transport;
mod fault;
mod response;

use std::io::BufReader;
use std::sync::{Arc, atomic::AtomicBool};
use std::time::Duration;

use serde_json::{Value, json};

pub(crate) use cloud::{CloudConnection, CloudReference};
use response::{Protocol, StreamError, read_stream};

/// Nur der Verbindungsaufbau ist begrenzt: eine Antwort darf Minuten dauern.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const COMPLETIONS_PATH: &str = "/v1/chat/completions";
/// So viel vom Fehlerkörper kommt in den Satz an den Benutzer.
const ERROR_BODY_CHARS: usize = 300;

#[derive(Clone)]
pub(crate) enum Target {
    Local(String),
    Cloud(Arc<CloudConnection>),
}

impl Target {
    pub(crate) fn tool_policy(&self) -> Result<super::mcp::window::ToolPolicy, String> {
        use super::mcp::window::{TOOL_LIMIT_VARIABLE, ToolPolicy};
        let configured = match std::env::var(TOOL_LIMIT_VARIABLE) {
            Ok(value) => Some(value),
            Err(std::env::VarError::NotPresent) => None,
            Err(std::env::VarError::NotUnicode(_)) => {
                return Err(format!(
                    "{TOOL_LIMIT_VARIABLE} muss eine positive ganze Zahl sein."
                ));
            }
        };
        ToolPolicy::from_config(
            matches!(self, Self::Cloud(cloud) if cloud.is_venice()),
            configured.as_deref(),
        )
    }
}

pub(crate) struct ChatRequest<'a> {
    pub target: &'a Target,
    pub model: &'a str,
    pub messages: &'a [Value],
    pub tools: &'a [Value],
    pub response_format: Option<&'a Value>,
}

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Default)]
pub struct Completion {
    pub text: String,
    pub reasoning: String,
    pub tool_calls: Vec<ToolCall>,
    pub prompt_tokens: Option<u32>,
    pub completion_tokens: Option<u32>,
    pub cache_read_tokens: Option<u32>,
    pub cache_write_tokens: Option<u32>,
    pub cost_usd: Option<String>,
    pub cost_diem: Option<String>,
    pub finish_reason: Option<String>,
    pub provider_rejected: bool,
    pub retry_after_seconds: Option<u64>,
    pub provider_message: Option<String>,
}

#[derive(Debug, Clone)]
pub enum LlmError {
    Cancelled,
    Failed(String),
}

pub(crate) fn complete(
    request: &ChatRequest<'_>,
    cancel: &Arc<AtomicBool>,
) -> Result<Completion, LlmError> {
    request
        .target
        .tool_policy()
        .and_then(|policy| policy.check_count(request.tools.len()))
        .map_err(LlmError::Failed)?;
    match request.target {
        Target::Local(base_url) => complete_local(base_url, request, cancel),
        Target::Cloud(cloud) => cloud.complete(request, cancel),
    }
}

fn complete_local(
    base_url: &str,
    request: &ChatRequest<'_>,
    cancel: &AtomicBool,
) -> Result<Completion, LlmError> {
    let failed = |error: String| -> LlmError {
        LlmError::Failed(format!(
            "LM Studio unter {base_url} antwortet nicht: {error}"
        ))
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(CONNECT_TIMEOUT))
        // Sonst wäre ein Status ab 400 ein Fehler ohne Körper — und der Grund („model not loaded“)
        // stünde nur im Körper.
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .post(&format!("{base_url}{COMPLETIONS_PATH}"))
        .header("Content-Type", "application/json")
        .send(request_body(request, true).to_string())
        .map_err(|error: ureq::Error| failed(error.to_string()))?;
    let status = response.status();
    if !status.is_success() {
        let body = response.body_mut().read_to_string().unwrap_or_default();
        let excerpt: String = body.chars().take(ERROR_BODY_CHARS).collect();
        return Err(failed(format!("Status {status}: {excerpt}")));
    }
    let reader = BufReader::new(response.into_body().into_reader());
    let mut completion = Completion::default();
    read_stream(reader, cancel, Protocol::Local, &mut completion).map_err(|error| match error {
        StreamError::Cancelled => LlmError::Cancelled,
        StreamError::Failed(message) | StreamError::Interrupted(message) => failed(message),
    })?;
    Ok(completion)
}

fn request_body(request: &ChatRequest<'_>, stream: bool) -> Value {
    let mut body = json!({
        "model": request.model,
        "messages": request.messages,
        "stream": stream,
    });
    if stream {
        body["stream_options"] = json!({ "include_usage": true });
    }
    if !request.tools.is_empty() {
        body["tools"] = Value::from(request.tools.to_vec());
        body["tool_choice"] = Value::from("auto");
    }
    if let Some(format) = request.response_format {
        body["response_format"] = format.clone();
    }
    body
}
