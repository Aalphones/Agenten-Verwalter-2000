//! Die Modelle von Gemini (`agy models`) und der Zwischenspeicher, aus dem die Oberfläche sie liest.
use std::time::Duration;

use super::cli;
use crate::agents::event::Effort;
use crate::agents::models::{AgentModel, AgentModels, ModelCache, recommend};
use crate::cli_update::tail;
use crate::implementation::model::StationTier;
use crate::standalone::args::effort_from_cli;

const LIST_TIMEOUT: Duration = Duration::from_secs(20);
const ID_PREFIX: &str = "gemini-";

fn list() -> Result<Vec<AgentModel>, String> {
    let finished = cli::run(&cli::require_exe()?, &["models"], LIST_TIMEOUT)?;
    if !finished.succeeded {
        return Err(tail(&finished.output));
    }
    let models = parse(&finished.stdout);
    if models.is_empty() {
        return Err("`agy models` nennt keine Modelle".to_owned());
    }
    Ok(models)
}

/// Je Zeile `<id>-<stufe>\t<Name> (<Stufe>)`; Zeilen ohne Tabulator sind Meldungen. Der erste
/// Eintrag ist das Standardmodell, seine erste Stufe die voreingestellte.
fn parse(text: &str) -> Vec<AgentModel> {
    let mut models: Vec<AgentModel> = Vec::new();
    for line in text.lines() {
        let Some((full_id, name)) = line.split_once('\t') else {
            continue;
        };
        let (id, effort) = split_effort(full_id.trim());
        let mut display_name: &str = name.trim();
        if effort.is_some()
            && let Some((base, _)) = display_name.rsplit_once(" (")
        {
            display_name = base;
        }
        let index = match models.iter().position(|model: &AgentModel| model.id == id) {
            Some(index) => index,
            None => {
                models.push(AgentModel {
                    id: id.to_owned(),
                    display_name: display_name.to_owned(),
                    description: String::new(),
                    efforts: Vec::new(),
                    default_effort: effort.unwrap_or(Effort::Medium),
                    is_default: models.is_empty(),
                    recommended_for: Vec::new(),
                });
                models.len() - 1
            }
        };
        if let Some(effort) = effort {
            models[index].efforts.push(effort);
        }
    }
    for model in &mut models {
        model.efforts.sort();
    }
    for tier in StationTier::ALL {
        let (family, _) = tier.gemini_recommendation();
        recommend(&mut models, tier, |id: &str| model_version(id, family));
    }
    models
}

fn split_effort(full_id: &str) -> (&str, Option<Effort>) {
    if let Some((id, suffix)) = full_id.rsplit_once('-')
        && let Some(effort) = effort_from_cli(suffix)
    {
        return (id, Some(effort));
    }
    (full_id, None)
}

/// `gemini-4-hydrogen` → Version `[4]` der Familie `hydrogen`; ohne Zahl gilt die leere Version.
fn model_version(id: &str, family: &str) -> Option<Vec<u32>> {
    let (numbers, names): (Vec<&str>, Vec<&str>) = id
        .strip_prefix(ID_PREFIX)?
        .split('-')
        .partition(|part: &&str| part.starts_with(|first: char| first.is_ascii_digit()));
    if names.join("-") != family {
        return None;
    }
    Some(
        numbers
            .iter()
            .flat_map(|number: &&str| number.split('.'))
            .filter_map(|part: &str| part.parse().ok())
            .collect(),
    )
}

/// Die Liste über `agy models`, zwischengespeichert.
#[derive(Default)]
pub struct GeminiService {
    cache: ModelCache,
}

impl GeminiService {
    pub fn new() -> GeminiService {
        GeminiService::default()
    }

    /// Blockiert, solange ein frischer Aufruf nötig ist — vom Aufrufer auf einem Arbeits-Thread.
    pub fn models(&self) -> AgentModels {
        self.cache.models(list)
    }

    /// Verwirft die gemerkte Liste: nach Kontowechsel oder Aktualisierung gilt sie nicht mehr.
    pub fn invalidate(&self) {
        self.cache.invalidate();
    }
}
