//! Start der Übersetzer-Betriebsarten: dasselbe Programm wie die App mit einem Unterbefehl, das
//! seinerseits das Programm des Anbieters startet. Was je Anbieter verschieden ist, steht in seinem
//! Modul (`agents::codex`).
use std::env;
use std::path::PathBuf;

use crate::agents::codex;
use crate::error::CommandError;
use crate::settings::model::TranslatorAgent;

/// Wohin ein Übersetzer die Session oder den Einmal-Aufruf schickt.
#[derive(Debug, Clone)]
pub struct TranslatorTarget {
    pub agent: TranslatorAgent,
    /// Das Programm des Anbieters, das der Übersetzer startet.
    pub exe: PathBuf,
    /// `None` = Standardmodell des Agenten.
    pub model: Option<String>,
    /// Die Liste „überall aus“ der MCP-Server; leer bei einem Einmal-Aufruf.
    pub mcp_off: Vec<String>,
}

impl TranslatorTarget {
    /// Fehler, wenn das Programm des Anbieters auf diesem Rechner fehlt.
    pub fn locate(
        agent: TranslatorAgent,
        model: Option<String>,
    ) -> Result<TranslatorTarget, CommandError> {
        Ok(TranslatorTarget {
            agent,
            exe: find_exe(agent)?,
            model,
            mcp_off: Vec::new(),
        })
    }

    /// Der Wert für `--model`; leer = Standardmodell des Agenten.
    pub fn model_arg(&self) -> &str {
        self.model.as_deref().unwrap_or_default()
    }
}

pub fn find_exe(agent: TranslatorAgent) -> Result<PathBuf, CommandError> {
    match agent {
        TranslatorAgent::Codex => codex::find_codex().ok_or(CommandError::CodexNotFound),
        TranslatorAgent::Gemini => {
            crate::agents::gemini::find_agy().ok_or(CommandError::GeminiNotFound)
        }
    }
}

/// Der Übersetzer selbst: die laufende `verwalter.exe`.
pub fn program() -> Result<PathBuf, CommandError> {
    Ok(env::current_exe()?)
}

pub fn leading_args(agent: TranslatorAgent) -> Vec<String> {
    match agent {
        TranslatorAgent::Codex => vec![crate::codex::SUBCOMMAND.to_owned()],
        TranslatorAgent::Gemini => vec![crate::gemini::SUBCOMMAND.to_owned()],
    }
}

/// Ob der Übersetzer für diese Session schon einen Verlauf beim Anbieter kennt.
pub fn has_history(agent: TranslatorAgent, session_id: &str) -> bool {
    match agent {
        TranslatorAgent::Codex => codex::has_thread(session_id),
        TranslatorAgent::Gemini => {
            crate::gemini::session_file(session_id).is_some_and(|file| file.is_file())
        }
    }
}
