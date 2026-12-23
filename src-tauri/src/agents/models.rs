//! Die Modellliste einer Übersetzer-Betriebsart, wie die Menüs sie zeigen. Jeder Übersetzer füllt
//! sie selbst (Codex: `codex/models.rs`).
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agents::event::Effort;
use crate::implementation::model::StationTier;

const CACHE_LIFETIME: Duration = Duration::from_secs(10 * 60);

/// Ein Modell, das der Agent für das Konto anbietet.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentModel {
    pub id: String,
    pub display_name: String,
    /// Der Satz, mit dem der Agent das Modell beschreibt; leer, wenn er fehlt.
    pub description: String,
    /// Die Denkaufwand-Stufen, die das Modell kennt und der Verwalter anbietet (`ultra` von Codex
    /// fehlt hier).
    pub efforts: Vec<Effort>,
    pub default_effort: Effort,
    pub is_default: bool,
    #[serde(default)]
    pub recommended_for: Vec<StationTier>,
}

/// Was die Menüs zeigen. Ein Fehler steht in `error`, kein Command-Fehler (wie bei `LocalModels`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentModels {
    pub models: Vec<AgentModel>,
    pub error: Option<String>,
}

/// Hält eine Modellliste zehn Minuten vor: jede Abfrage startet sonst einen eigenen Prozess (gut
/// eine Sekunde).
#[derive(Default)]
pub struct ModelCache {
    entry: Mutex<Option<(Instant, Vec<AgentModel>)>>,
}

impl ModelCache {
    /// Die gemerkte Liste, sonst die von `fetch`; ein Fehler wird nicht gemerkt.
    pub fn models(&self, fetch: impl FnOnce() -> Result<Vec<AgentModel>, String>) -> AgentModels {
        if let Some(models) = self.cached() {
            return AgentModels {
                models,
                error: None,
            };
        }
        match fetch() {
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

    /// Verwirft die gemerkte Liste: nach einer Aktualisierung des Agenten gilt sie nicht mehr.
    pub fn invalidate(&self) {
        *self.lock() = None;
    }

    fn cached(&self) -> Option<Vec<AgentModel>> {
        let entry = self.lock();
        let (fetched_at, models) = entry.as_ref()?;
        (fetched_at.elapsed() < CACHE_LIFETIME).then(|| models.clone())
    }

    fn lock(&self) -> MutexGuard<'_, Option<(Instant, Vec<AgentModel>)>> {
        self.entry.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Trägt `tier` beim Modell mit der höchsten Version ein; `version_of` liefert die Version nur für
/// Kennungen der Familie, die zur Stufe gehört.
pub fn recommend(
    models: &mut [AgentModel],
    tier: StationTier,
    version_of: impl Fn(&str) -> Option<Vec<u32>>,
) {
    let newest = models
        .iter_mut()
        .filter_map(|model: &mut AgentModel| {
            let version = version_of(&model.id)?;
            Some((version, model))
        })
        .max_by(|(left, _), (right, _)| left.cmp(right));
    if let Some((_, model)) = newest {
        model.recommended_for.push(tier);
    }
}
