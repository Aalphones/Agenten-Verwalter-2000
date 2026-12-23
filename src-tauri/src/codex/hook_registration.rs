//! Meldet bei Codex je `PreToolUse`-Hook des Benutzers für Shell-Befehle einen eigenen Hook an
//! (ADR 079). Codex führt einen Hook erst aus, wenn sein Hash bestätigt ist, und überspringt ihn
//! sonst ohne Meldung. Den Hash nennt nur `hooks/list` an einem geladenen Thread: ein kurzlebiger
//! Hilfs-Thread liefert ihn, der echte Thread bekommt das Vertrauen in `config` — nur für sich,
//! `config.toml` bleibt unverändert.
use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::hook_adapter;
use crate::standalone::hooks::Hooks;
use crate::translator::hooks::agent_timeout;
use crate::translator::rpc::RpcClient;

const CALL_TIMEOUT: Duration = Duration::from_secs(60);
const EVENT_NAME: &str = "PreToolUse";
const SHELL_MATCHER: &str = "^Bash$";
/// Herkunft, die Codex Hooks aus `thread/start.config` gibt.
const SESSION_SOURCE: &str = "sessionFlags";
const TRUSTED: &str = "trusted";
const FAILED: &str = "failed";
const NOT_ACTIVE: &str =
    "Deine PreToolUse- und PostToolUse-Hooks greifen in dieser Codex-Session nicht vollständig";

struct Handler {
    event: String,
    matcher: &'static str,
    command_line: String,
    timeout_secs: u64,
}

/// Die Hooks einer Session: was Codex anmelden soll und was dabei schiefging.
pub struct HookRegistration {
    pending_groups: usize,
    handlers: Vec<Handler>,
    /// `config.hooks` samt Vertrauen; `None` ohne Hooks oder wenn die Anmeldung scheiterte.
    config: Option<Value>,
    problem: Option<String>,
}

impl HookRegistration {
    /// Liest die Hooks und holt ihre Hashes. Scheitert das, startet die Session ohne Hooks, und
    /// `warning` sagt es.
    pub fn prepare(rpc: &RpcClient, home: &Path, cwd: &Path, add_dirs: &[PathBuf]) -> Self {
        let mut registration = HookRegistration {
            pending_groups: 0,
            handlers: Vec::new(),
            config: None,
            problem: None,
        };
        let hooks = Hooks::load_translator(home, cwd, add_dirs);
        registration.pending_groups = hooks.pending_groups;
        let shell_hooks = hooks.shell_hooks(EVENT_NAME);
        let edit_hooks = hooks.edit_hooks();
        if shell_hooks.is_empty() && edit_hooks.is_empty() {
            return registration;
        }
        let exe = match env::current_exe() {
            Ok(exe) => exe,
            Err(error) => {
                registration.problem = Some(format!("Eigener Programmpfad unbekannt: {error}"));
                return registration;
            }
        };
        registration.handlers = shell_hooks
            .into_iter()
            .map(|(command, timeout): (&str, Duration)| Handler {
                event: EVENT_NAME.into(),
                matcher: SHELL_MATCHER,
                command_line: hook_adapter::command_line(&exe, command, timeout, ""),
                timeout_secs: agent_timeout(timeout),
            })
            .collect();
        for (event, command, timeout, names) in edit_hooks {
            registration.handlers.push(Handler {
                event: event.into(),
                matcher: "^apply_patch$",
                command_line: hook_adapter::command_line(&exe, command, timeout, &names),
                timeout_secs: agent_timeout(timeout),
            });
        }
        match registration.trusted_config(rpc, cwd) {
            Ok(config) => registration.config = Some(config),
            Err(error) => registration.problem = Some(error),
        }
        registration
    }

    pub fn config(&self) -> Option<&Value> {
        self.config.as_ref()
    }

    /// Prüft am echten Thread, ob Codex jeden Hook ausführen wird; `Some` mit dem Hinweis für den
    /// Benutzer, wenn nicht.
    pub fn warning(&self, rpc: &RpcClient, thread_id: &str) -> Option<String> {
        let mut messages: Vec<String> = self.active_warning(rpc, thread_id).into_iter().collect();
        if self.pending_groups > 0 {
            messages.push(format!("{} Projekt-Hook-Gruppen warten auf Freigabe in ~/.claude/verwalter-hook-freigaben.json (Anleitung in ADR 079).", self.pending_groups));
        }
        (!messages.is_empty()).then(|| messages.join("\n"))
    }

    fn active_warning(&self, rpc: &RpcClient, thread_id: &str) -> Option<String> {
        if let Some(problem) = &self.problem {
            return Some(format!("{NOT_ACTIVE}: {problem}"));
        }
        if self.handlers.is_empty() {
            return None;
        }
        let listed = match list(rpc, thread_id) {
            Ok(listed) => listed,
            Err(error) => return Some(format!("{NOT_ACTIVE}, soweit prüfbar: {error}")),
        };
        let active = self
            .handlers
            .iter()
            .filter(|handler: &&Handler| {
                listed.iter().any(|hook: &Value| {
                    is_session_hook(hook, handler)
                        && text(hook, "trustStatus") == TRUSTED
                        && hook.get("enabled").and_then(Value::as_bool) == Some(true)
                })
            })
            .count();
        (active < self.handlers.len()).then(|| {
            format!(
                "{NOT_ACTIVE}: Codex führt {active} von {} aus.",
                self.handlers.len()
            )
        })
    }

    fn definitions(&self) -> Value {
        let mut definitions = json!({});
        for event in [EVENT_NAME, "PostToolUse"] {
            let groups: Vec<Value> = self
                .handlers
                .iter()
                .filter(|handler| handler.event == event)
                .map(|handler| {
                    json!({
                        "matcher": handler.matcher,
                        "hooks": [{
                            "type": "command",
                            "command": handler.command_line,
                            "timeout": handler.timeout_secs,
                        }],
                    })
                })
                .collect();
            definitions[event] = json!(groups);
        }
        definitions
    }

    fn trusted_config(&self, rpc: &RpcClient, cwd: &Path) -> Result<Value, String> {
        let mut definitions = self.definitions();
        let params = json!({
            "cwd": cwd.to_string_lossy(),
            "ephemeral": true,
            "config": { "hooks": definitions },
        });
        let started = rpc.call("thread/start", params, CALL_TIMEOUT)?;
        let helper_id = started
            .pointer("/thread/id")
            .and_then(Value::as_str)
            .ok_or("thread/start: Antwort ohne thread.id")?;
        let listed = list(rpc, helper_id);
        let unsubscribed = rpc.call(
            "thread/unsubscribe",
            json!({ "threadId": helper_id }),
            CALL_TIMEOUT,
        );
        if let Err(error) = unsubscribed {
            eprintln!("{error}");
        }
        definitions["state"] = Value::Object(self.trust_state(&listed?));
        Ok(definitions)
    }

    /// Vertraut wird nur, was der Übersetzer selbst angemeldet hat — nie Hooks aus `config.toml`,
    /// einem Repository oder einem Plugin.
    fn trust_state(&self, listed: &[Value]) -> Map<String, Value> {
        listed
            .iter()
            .filter(|hook: &&Value| {
                self.handlers
                    .iter()
                    .any(|handler: &Handler| is_session_hook(hook, handler))
            })
            .map(|hook: &Value| {
                let trust = json!({ "trusted_hash": text(hook, "currentHash") });
                (text(hook, "key").to_owned(), trust)
            })
            .collect()
    }
}

/// Der Satz zu einer `hook/completed`-Benachrichtigung, wenn einer der angemeldeten Hooks
/// gescheitert ist: Codex führt den Befehl dann ungeprüft aus.
pub fn failure(params: &Value) -> Option<String> {
    let run = params.get("run")?;
    if text(run, "source") != SESSION_SOURCE || text(run, "status") != FAILED {
        return None;
    }
    let details: Vec<&str> = run
        .get("entries")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|entry: &Value| text(entry, "text"))
        .collect();
    Some(format!(
        "Ein Hook ist unter Codex gescheitert: {}",
        details.join("; ")
    ))
}

fn list(rpc: &RpcClient, thread_id: &str) -> Result<Vec<Value>, String> {
    let result = rpc.call("hooks/list", json!({ "threadId": thread_id }), CALL_TIMEOUT)?;
    let entries = result
        .get("data")
        .and_then(Value::as_array)
        .ok_or("hooks/list: Antwort ohne data")?;
    Ok(entries
        .iter()
        .filter_map(|entry: &Value| entry.get("hooks").and_then(Value::as_array))
        .flatten()
        .cloned()
        .collect())
}

fn is_session_hook(hook: &Value, handler: &Handler) -> bool {
    let event = if handler.event == EVENT_NAME {
        "preToolUse"
    } else {
        "postToolUse"
    };
    text(hook, "source") == SESSION_SOURCE
        && text(hook, "command") == handler.command_line
        && text(hook, "eventName") == event
        && text(hook, "matcher") == handler.matcher
        && hook["timeoutSec"].as_u64() == Some(handler.timeout_secs)
}

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value.get(field).and_then(Value::as_str).unwrap_or_default()
}
