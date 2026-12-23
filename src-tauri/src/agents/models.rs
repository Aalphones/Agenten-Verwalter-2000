//! Die Modellliste einer Übersetzer-Betriebsart, wie die Menüs sie zeigen. Jeder Übersetzer füllt
//! sie selbst (Codex: `codex/models.rs`).
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agents::event::Effort;
use crate::implementation::model::StationTier;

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
