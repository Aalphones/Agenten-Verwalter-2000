use crate::agents::models::AgentModels;
use crate::codex::models::CodexService;
use crate::error::CommandError;
use crate::gemini::models::GeminiService;
use crate::settings::model::{OperatingMode, TranslatorAgent};

const NO_AGENT_MODELS: &str = "Diese Betriebsart hat keine eigene Modellliste.";

// `async`, damit der kurze Start von `codex app-server` bzw. `agy models` nicht auf dem
// Haupt-Thread läuft.

/// Die Modelle, die der Agent einer Übersetzer-Betriebsart anbietet; ein Fehler steht in `error`,
/// kein Throw.
#[tauri::command]
pub async fn agent_models(
    codex: tauri::State<'_, CodexService>,
    gemini: tauri::State<'_, GeminiService>,
    operating_mode: OperatingMode,
) -> Result<AgentModels, CommandError> {
    Ok(match operating_mode.translator() {
        Some(TranslatorAgent::Codex) => codex.models(),
        Some(TranslatorAgent::Gemini) => gemini.models(),
        None => AgentModels {
            models: Vec::new(),
            error: Some(NO_AGENT_MODELS.to_owned()),
        },
    })
}
