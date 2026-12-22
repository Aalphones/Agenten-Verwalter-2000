//! Modellkatalog der angemeldeten Claude-Kommandozeile ohne Chat-Turn.
use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::{helper, locate::find_claude};
use crate::agents::event::ModelId;

#[derive(Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeModel {
    pub value: ModelId,
    pub display_name: String,
    pub description: Option<String>,
}

pub fn load(cwd: &Path) -> Result<Vec<ClaudeModel>, String> {
    let exe = find_claude().ok_or_else(|| "Claude-Kommandozeile nicht gefunden".to_owned())?;
    let body = helper::ask_once(
        &exe,
        cwd,
        json!({"subtype": "initialize"}),
        Duration::from_secs(15),
    )?;
    let entries = body
        .get("models")
        .and_then(Value::as_array)
        .ok_or_else(|| "Claude hat keine Modellliste geliefert".to_owned())?;
    let mut seen = HashSet::new();
    let models: Vec<ClaudeModel> = entries
        .iter()
        .filter_map(|entry| ClaudeModel::deserialize(entry).ok())
        .filter(|model| {
            !model.display_name.trim().is_empty() && seen.insert(model.value.cli_id().to_owned())
        })
        .collect();
    if models.is_empty() {
        return Err("Claude hat keine gültigen Modelle geliefert".to_owned());
    }
    Ok(models)
}
