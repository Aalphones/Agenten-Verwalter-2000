//! Modellziel für Claude Code + LM Studio und Autark.
use std::process::Command;

use serde_json::json;

use crate::db::Database;
use crate::error::CommandError;
use crate::lmstudio;
use crate::lmstudio::model::LocalModelKind;
use crate::settings::model::OperatingMode;
use crate::standalone;
use crate::standalone::llm::CloudReference;

/// LM Studio versteht jeden Schlüssel, solange „Require Authentication“ aus ist.
const AUTH_TOKEN: &str = "lmstudio";

/// Welches Programm die Session startet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalProgram {
    ClaudeCode,
    Standalone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalBackend {
    destination: Destination,
    pub model: String,
    pub context_window: u32,
    pub program: LocalProgram,
    /// Ob das geladene Modell Bilder versteht (nur der eigene Agent wertet es aus).
    pub has_vision: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Destination {
    Local(String),
    Cloud(CloudReference),
}

impl LocalBackend {
    pub(crate) fn cloud_reference(&self) -> Option<&CloudReference> {
        match &self.destination {
            Destination::Cloud(reference) => Some(reference),
            Destination::Local(_) => None,
        }
    }
}

/// `Ok(None)` bei Claude, Codex und Gemini. Fragt LM Studio (höchstens 3 s) — nie unter einer
/// Session-Sperre aufrufen.
pub(crate) fn resolve(
    mode: OperatingMode,
    local_model: Option<&str>,
    cloud: Option<(&CloudReference, &Database)>,
) -> Result<Option<LocalBackend>, CommandError> {
    if let Some((reference, database)) = cloud {
        if mode != OperatingMode::Standalone {
            return Err(CommandError::LocalModelUnavailable(
                "Cloud-Modelle sind in der Betriebsart Autark verfügbar.".to_owned(),
            ));
        }
        let (context_window, has_vision) = reference.model_metadata(database)?;
        return Ok(Some(LocalBackend {
            destination: Destination::Cloud(reference.clone()),
            model: reference.model_id.clone(),
            context_window,
            program: LocalProgram::Standalone,
            has_vision,
        }));
    }
    let program = match mode {
        OperatingMode::Claude | OperatingMode::Codex | OperatingMode::Gemini => return Ok(None),
        OperatingMode::ClaudeCodeLocal => LocalProgram::ClaudeCode,
        OperatingMode::Standalone => LocalProgram::Standalone,
    };
    let Some(model) = local_model.map(str::to_owned) else {
        return Err(CommandError::LocalModelUnavailable(
            "Kein lokales Modell gewählt — wähle eins im Modellmenü unter „Lokal“.".to_owned(),
        ));
    };
    let base_url = lmstudio::base_url();
    let found = lmstudio::find(&model).map_err(|error: String| {
        CommandError::LocalModelUnavailable(format!(
            "LM Studio nicht erreichbar unter {base_url}: {error}"
        ))
    })?;
    if !found.is_loaded {
        return Err(CommandError::LocalModelUnavailable(format!(
            "Das Modell „{model}“ ist in LM Studio nicht geladen — lade es dort und sende erneut."
        )));
    }
    Ok(Some(LocalBackend {
        destination: Destination::Local(base_url),
        model,
        context_window: found
            .loaded_context_length
            .unwrap_or(found.max_context_length),
        program,
        has_vision: found.kind == LocalModelKind::Vlm,
    }))
}

/// Setzt das Modellziel des Kindprozesses. Cloud-Startargumente enthalten ausschließlich die
/// Referenz. Den Schlüssel holt Autark erst für den Versand.
pub fn apply(command: &mut Command, backend: &LocalBackend) {
    let base_url = match &backend.destination {
        Destination::Local(base_url) => base_url,
        Destination::Cloud(reference) => {
            command
                .arg(standalone::args::CLOUD_TARGET_OPTION)
                .arg(json!(reference).to_string());
            return;
        }
    };
    let context_window = backend.context_window.to_string();
    if backend.program == LocalProgram::Standalone {
        command
            .env(standalone::BASE_URL_VARIABLE, base_url)
            .env(standalone::CONTEXT_WINDOW_VARIABLE, context_window)
            .env(
                standalone::VISION_VARIABLE,
                if backend.has_vision { "1" } else { "0" },
            );
        return;
    }
    command
        .env("ANTHROPIC_BASE_URL", base_url)
        .env("ANTHROPIC_AUTH_TOKEN", AUTH_TOKEN)
        .env("CLAUDE_CODE_ATTRIBUTION_HEADER", "0")
        // Keine Garantie, dass nichts an Anthropic geht (ADR 016), aber gemessen blieb damit der
        // Verkehr auf Loopback.
        .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
        .env("CLAUDE_CODE_DISABLE_OFFICIAL_MARKETPLACE_AUTOINSTALL", "1")
        .env("ANTHROPIC_DEFAULT_FABLE_MODEL", &backend.model)
        .env("ANTHROPIC_DEFAULT_OPUS_MODEL", &backend.model)
        .env("ANTHROPIC_DEFAULT_SONNET_MODEL", &backend.model)
        .env("ANTHROPIC_DEFAULT_HAIKU_MODEL", &backend.model)
        .env("CLAUDE_CODE_SUBAGENT_MODEL", &backend.model)
        .env("CLAUDE_CODE_MAX_CONTEXT_TOKENS", context_window)
        // Ein geerbter Schlüssel hätte sonst Vorrang vor dem Token.
        .env_remove("ANTHROPIC_API_KEY");
}
