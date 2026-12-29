//! Modellziel für Claude Code und Autark: LM Studio oder ein Cloud-Anbieter.
use std::env;
use std::path::PathBuf;
use std::process::Command;

use serde_json::json;

use crate::agents;
use crate::agents::claude::locate::find_claude;
use crate::claude_cloud;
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

    /// Autark nimmt einen neuen Denkaufwand ohne Neustart an.
    pub(crate) fn has_live_effort(&self) -> bool {
        self.program == LocalProgram::Standalone && self.cloud_reference().is_some()
    }

    /// Das zu startende Programm und seine Argumente vor allen anderen. Mit einem Cloud-Modell
    /// steht der Verwalter selbst vor `claude.exe` (ADR 107).
    pub(crate) fn launcher(&self) -> Result<(PathBuf, Vec<String>), CommandError> {
        if self.program == LocalProgram::Standalone {
            return Ok((
                agents::standalone::program()?,
                agents::standalone::leading_args(),
            ));
        }
        let claude = find_claude().ok_or(CommandError::ClaudeNotFound)?;
        if self.cloud_reference().is_none() {
            return Ok((claude, Vec::new()));
        }
        Ok((
            env::current_exe()?,
            vec![claude_cloud::SUBCOMMAND.to_owned()],
        ))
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
        let program = match mode {
            OperatingMode::ClaudeCodeLocal => LocalProgram::ClaudeCode,
            OperatingMode::Standalone => LocalProgram::Standalone,
            OperatingMode::Claude | OperatingMode::Codex | OperatingMode::Gemini => {
                return Err(CommandError::LocalModelUnavailable(
                    "Cloud-Modelle laufen über Claude Code oder Autark.".to_owned(),
                ));
            }
        };
        let (context_window, has_vision) = reference.model_metadata(database)?;
        return Ok(Some(LocalBackend {
            destination: Destination::Cloud(reference.clone()),
            model: reference.model_id.clone(),
            context_window,
            program,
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
/// Referenz. Den Schlüssel holt der gestartete Prozess erst für den
/// Versand.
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
    if backend.program == LocalProgram::Standalone {
        command
            .env(standalone::BASE_URL_VARIABLE, base_url)
            .env(
                standalone::CONTEXT_WINDOW_VARIABLE,
                backend.context_window.to_string(),
            )
            .env(
                standalone::VISION_VARIABLE,
                if backend.has_vision { "1" } else { "0" },
            );
        return;
    }
    claude_environment(
        command,
        base_url,
        AUTH_TOKEN,
        &backend.model,
        backend.context_window,
    );
}

/// Richtet `claude.exe` auf eine andere Adresse im Anthropic-Format; jede Modellstufe wird `model`.
pub(crate) fn claude_environment(
    command: &mut Command,
    base_url: &str,
    token: &str,
    model: &str,
    context_window: u32,
) {
    command
        .env("ANTHROPIC_BASE_URL", base_url)
        .env("ANTHROPIC_AUTH_TOKEN", token)
        .env("CLAUDE_CODE_ATTRIBUTION_HEADER", "0")
        // Keine Garantie, dass nichts an Anthropic geht (ADR 016), aber gemessen blieb damit der
        // Verkehr auf Loopback.
        .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
        .env("CLAUDE_CODE_DISABLE_OFFICIAL_MARKETPLACE_AUTOINSTALL", "1")
        .env("ANTHROPIC_DEFAULT_FABLE_MODEL", model)
        .env("ANTHROPIC_DEFAULT_OPUS_MODEL", model)
        .env("ANTHROPIC_DEFAULT_SONNET_MODEL", model)
        .env("ANTHROPIC_DEFAULT_HAIKU_MODEL", model)
        .env("CLAUDE_CODE_SUBAGENT_MODEL", model)
        .env("CLAUDE_CODE_MAX_CONTEXT_TOKENS", context_window.to_string())
        // Ein geerbter Schlüssel hätte sonst Vorrang vor dem Token.
        .env_remove("ANTHROPIC_API_KEY");
}
