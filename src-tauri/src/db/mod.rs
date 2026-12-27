//! SQLite: eine Verbindung hinter einem Mutex, das Schema wächst über nummerierte Migrationen.
//!
//! Sperr-Reihenfolge: Wer die Datenbank benutzt, während er eine Session-Sperre hält, nimmt
//! zuerst die Session-Sperre und dann die der Datenbank — nie umgekehrt. Unter `Database::with`
//! darf deshalb kein Code eine Session sperren.
pub mod background;
pub mod chat_entries;
pub mod cloud_costs;
pub mod cloud_report;
pub mod consumption;
pub mod consumption_kpis;
pub mod design_candidates;
pub mod implementations;
pub mod migrations;
pub(crate) mod model_catalogs;
pub(crate) mod model_providers;
pub mod own_runs;
pub mod pending_commit_scans;
pub mod projects;
pub mod quota;
pub mod report;
pub mod repositories;
pub mod runs;
pub mod session_commits;
pub mod session_files;
pub mod session_links;
pub mod session_repositories;
pub mod session_ticket_worktrees;
pub mod sessions;
pub mod settings;
pub mod skill_uses;
pub mod skins;
pub mod station_completions;
pub mod station_hook_runs;
pub mod tldr;
pub mod tool_details;

use std::fs;
use std::panic::Location;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::diagnostics;
use crate::error::CommandError;

pub(crate) const FILE_NAME: &str = "verwalter.db";

pub struct Database {
    connection: Mutex<Connection>,
}

impl Database {
    /// Öffnet die Datei (legt sie und ihren Ordner bei Bedarf an) und bringt das Schema auf den neuesten Stand.
    pub fn open(path: &Path) -> Result<Database, CommandError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut connection = Connection::open(path)?;
        connection.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
        )?;
        migrations::run(&mut connection)?;
        Ok(Database {
            connection: Mutex::new(connection),
        })
    }

    /// Für den Agentenprozess. Die App besitzt die Migration und öffnet die Datei zuerst.
    pub(crate) fn open_existing(path: &Path) -> Result<Self, CommandError> {
        let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        migrations::require_current(&connection)?;
        connection.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    /// Wartet die Sperre länger als `diagnostics::SLOW_WAIT` oder hält `work` sie länger als
    /// `SLOW_HOLD`, steht die Fundstelle des Aufrufers im Protokoll.
    #[track_caller]
    pub fn with<R>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<R, CommandError>,
    ) -> Result<R, CommandError> {
        let caller = Location::caller();
        let asked = Instant::now();
        let (result, waited, held) = {
            // Eigene Zeile: im Kopf eines `match` hielte die Sperre bis zu dessen Ende.
            let mut connection = self
                .connection
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let waited = asked.elapsed();
            let result = work(&mut connection);
            (result, waited, asked.elapsed().saturating_sub(waited))
        };
        // Nach der Freigabe: das Protokoll schreibt eine Datei und darf die Datenbank nicht aufhalten.
        diagnostics::slow_lock("db", caller, waited, Some(held));
        result
    }
}

/// Einfache Enums (Status, Modell, Modus …) liegen als ihr serde-Text in der Datenbank.
pub fn enum_to_text<T: Serialize>(value: &T) -> Result<String, CommandError> {
    match serde_json::to_value(value) {
        Ok(Value::String(text)) => Ok(text),
        Ok(_) => Err(CommandError::Database("Wert ist kein Text".to_owned())),
        Err(error) => Err(CommandError::Database(error.to_string())),
    }
}

pub fn enum_from_text<T: DeserializeOwned>(text: &str) -> Result<T, CommandError> {
    serde_json::from_value(Value::String(text.to_owned()))
        .map_err(|error| CommandError::Database(format!("Unbekannter Wert „{text}“: {error}")))
}
