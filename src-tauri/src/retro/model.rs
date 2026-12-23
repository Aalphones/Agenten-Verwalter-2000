//! Typen einer Vorhaben-Retro: was über die Tauri-Grenze geht, und die Antwort der Mini-Retro.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agents::event::ModelId;
use crate::settings::model::OperatingMode;

/// Das Modell, das die Session tatsächlich nutzt; das Claude-Modell gilt nur in der Betriebsart
/// Claude (ADR 079: in den anderen bleibt es unberührt, wirkt aber nicht). Leere Kennungen zählen
/// als fehlend.
pub fn session_model_label(
    mode: OperatingMode,
    claude: ModelId,
    agent_model: Option<&str>,
    local: Option<&str>,
) -> String {
    match mode {
        OperatingMode::Claude => claude.cli_id().to_owned(),
        OperatingMode::Codex => named(agent_model, "Codex-Standardmodell"),
        OperatingMode::Gemini => named(agent_model, "Gemini-Standardmodell"),
        OperatingMode::ClaudeCodeLocal | OperatingMode::Standalone => {
            named(local, "LM-Studio-Modell")
        }
    }
}

/// Die Kennung, oder `fallback`, wenn sie fehlt oder leer ist.
fn named(value: Option<&str>, fallback: &str) -> String {
    value
        .map(str::trim)
        .filter(|text: &&str| !text.is_empty())
        .unwrap_or(fallback)
        .to_owned()
}

/// Das Ergebnis eines Retro-Laufs: wo die Dateien liegen und wie viele Sessions einbezogen wurden.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RetroExport {
    /// Relativ zum Workspace, mit `/` getrennt, z. B. `.retro/lauf-1759830000000`.
    pub folder: String,
    pub session_count: u32,
    /// Sessions, deren Mini-Retro fehlschlug (stehen mit Fehlertext in `befunde.md`).
    pub failed_count: u32,
}

/// Fortschritt eines Laufs: nach dem Start (`done = 0`) und nach jeder fertigen Session.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RetroProgress {
    pub project_id: String,
    pub done: u32,
    pub total: u32,
}

/// Die Antwort der Mini-Retro einer Session, Felder wie in `prompt::SESSION_SCHEMA`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionFindings {
    pub corrections: Vec<Correction>,
    pub failures: Vec<Failure>,
    pub unbacked_claims: Vec<Claim>,
    pub effects: Vec<Effect>,
    pub facts: Vec<Fact>,
    #[serde(default)]
    pub patterns: Vec<Pattern>,
    pub open: Vec<String>,
    #[serde(default)]
    pub token_levers: Vec<TokenLever>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenLever {
    pub lever: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Correction {
    pub quote: String,
    pub about: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Failure {
    pub what: String,
    pub quote: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Claim {
    pub quote: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Effect {
    pub what: String,
    pub quote: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Fact {
    pub fact: String,
    pub quote: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Pattern {
    pub pattern: String,
    pub quote: String,
}

/// Die Antwort der Werkzeug-Retro einer Session (ADR 062), Felder wie in `prompt::TOOLS_SCHEMA`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolFindings {
    pub steps: Vec<StepSummary>,
    pub routines: Vec<Routine>,
    pub friction: Vec<Friction>,
    pub scripts: Vec<ScriptPurpose>,
}

/// Ziel und Weg eines Nutzer-Auftrags.
#[derive(Debug, Clone, Deserialize)]
pub struct StepSummary {
    pub step: u32,
    pub goal: String,
    pub path: String,
}

/// Ein fester Handgriff: zusammenhängende Aufrufe, die immer gleich ablaufen.
#[derive(Debug, Clone, Deserialize)]
pub struct Routine {
    /// Aufruf-Nummern als `<Schritt>.<Nr>`.
    pub calls: Vec<String>,
    pub recipe: String,
    pub inputs: String,
    pub proposal: String,
    /// `skript`, `werkzeug` oder `umgebung`.
    pub kind: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Friction {
    pub calls: Vec<String>,
    pub cause: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScriptPurpose {
    pub hash: String,
    pub purpose: String,
    pub reusable: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_names_the_model_that_actually_runs() {
        let label = |mode: OperatingMode, codex: Option<&str>, local: Option<&str>| {
            session_model_label(mode, ModelId::Sonnet, codex, local)
        };
        assert_eq!(
            label(OperatingMode::Claude, Some("gpt-x"), Some("qwen3")),
            ModelId::Sonnet.cli_id()
        );
        assert_eq!(
            label(OperatingMode::Codex, Some("gpt-6.2-sol"), None),
            "gpt-6.2-sol"
        );
        assert_eq!(
            label(OperatingMode::Codex, Some(" "), None),
            "Codex-Standardmodell"
        );
        assert_eq!(
            label(OperatingMode::Standalone, None, None),
            "LM-Studio-Modell"
        );
        assert_eq!(
            label(OperatingMode::ClaudeCodeLocal, None, Some("qwen3")),
            "qwen3"
        );
    }
}
