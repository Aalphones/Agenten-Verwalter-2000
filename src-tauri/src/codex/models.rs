//! Die Modelle von Codex (`model/list`) und der Zwischenspeicher, aus dem die Oberfläche sie liest.
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::helper::with_server;
use crate::agents::event::Effort;
use crate::agents::models::{AgentModel, AgentModels};
use crate::implementation::model::StationTier;
use crate::standalone::args::effort_from_cli;
use crate::translator::rpc::RpcClient;

const LIST_TIMEOUT: Duration = Duration::from_secs(20);
const CACHE_LIFETIME: Duration = Duration::from_secs(10 * 60);

/// Fragt ein laufendes `codex app-server` nach den sichtbaren Modellen. Es gibt nur eine Seite:
/// `nextCursor` war bei allen Proben `null`.
pub fn list(rpc: &RpcClient) -> Result<Vec<AgentModel>, String> {
    let result = rpc.call("model/list", serde_json::json!({}), LIST_TIMEOUT)?;
    Ok(parse(&result))
}

fn parse(result: &Value) -> Vec<AgentModel> {
    let Some(entries) = result.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut models: Vec<AgentModel> = entries.iter().filter_map(parse_model).collect();
    for tier in StationTier::ALL {
        let newest = models
            .iter_mut()
            .filter_map(|model| {
                let version = model_version(&model.id, tier.codex_family())?;
                Some((version, model))
            })
            .max_by(|(left, _), (right, _)| left.cmp(right));
        if let Some((_, model)) = newest {
            model.recommended_for.push(tier);
        }
    }
    models
}

fn model_version(id: &str, family: &str) -> Option<Vec<u32>> {
    let (version, suffix) = id.strip_prefix("gpt-")?.rsplit_once('-')?;
    if suffix != family {
        return None;
    }
    version.split('.').map(|part| part.parse().ok()).collect()
}

fn parse_model(entry: &Value) -> Option<AgentModel> {
    if entry.get("hidden").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let id = entry.get("id").and_then(Value::as_str)?;
    let efforts: Vec<Effort> = entry
        .get("supportedReasoningEfforts")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|option: &Value| option.get("reasoningEffort")?.as_str())
        .filter_map(effort_from_cli)
        .collect();
    let default_effort = entry
        .get("defaultReasoningEffort")
        .and_then(Value::as_str)
        .and_then(effort_from_cli)
        .unwrap_or(Effort::Medium);
    Some(AgentModel {
        id: id.to_owned(),
        display_name: entry
            .get("displayName")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_owned(),
        description: entry
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        efforts,
        default_effort,
        is_default: entry.get("isDefault").and_then(Value::as_bool) == Some(true),
        recommended_for: Vec::new(),
    })
}

/// Hält die Modellliste zehn Minuten vor: jede Abfrage startet sonst einen eigenen `codex
/// app-server` (gut eine Sekunde).
#[derive(Default)]
pub struct CodexService {
    cache: Mutex<Option<(Instant, Vec<AgentModel>)>>,
}

impl CodexService {
    pub fn new() -> CodexService {
        CodexService::default()
    }

    /// Blockiert, solange ein frischer Start nötig ist — vom Aufrufer auf einem Arbeits-Thread.
    pub fn models(&self) -> AgentModels {
        if let Some(models) = self.cached() {
            return AgentModels {
                models,
                error: None,
            };
        }
        match with_server(list) {
            Ok(models) => {
                *self.lock() = Some((Instant::now(), models.clone()));
                AgentModels {
                    models,
                    error: None,
                }
            }
            Err(error) => AgentModels {
                models: Vec::new(),
                error: Some(error),
            },
        }
    }

    /// Verwirft die gemerkte Liste: nach einer Aktualisierung von Codex gilt sie nicht mehr.
    pub fn invalidate(&self) {
        *self.lock() = None;
    }

    fn cached(&self) -> Option<Vec<AgentModel>> {
        let cache = self.lock();
        let (fetched_at, models) = cache.as_ref()?;
        (fetched_at.elapsed() < CACHE_LIFETIME).then(|| models.clone())
    }

    fn lock(&self) -> MutexGuard<'_, Option<(Instant, Vec<AgentModel>)>> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
