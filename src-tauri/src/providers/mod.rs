//! Anbieter für Autark. Schlüssel und deren Referenzen gehören nicht in die IPC-Antwort.
pub mod budget;
mod catalog;
mod credentials;

pub(crate) use catalog::{CatalogModel, VENICE, json_decimal};
pub use catalog::{ProviderCatalog, ProviderVerification};

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Serialize;
use ts_rs::TS;
use url::Url;
use uuid::Uuid;

use crate::db::Database;
use crate::db::model_providers::{self as rows, ProviderRow};
use crate::db::sessions;
use crate::diagnostics;

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelProvider {
    id: String,
    name: String,
    base_url: String,
    has_key: bool,
    revision: u32,
    default_model_id: Option<String>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelProviders {
    providers: Vec<ModelProvider>,
    cleanup_pending: bool,
}

#[derive(Clone, Debug, thiserror::Error, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ProviderError {
    #[error("Der Anbieter wurde inzwischen geändert oder gelöscht. Öffne den Eintrag erneut.")]
    Conflict,
    #[error("Ein aktiver Anbieter hat bereits diesen Namen.")]
    DuplicateName,
    #[error("Gib einen Namen für den Anbieter ein.")]
    InvalidName,
    #[error("Gib eine vollständige HTTPS-Adresse ohne Zugangsdaten, Abfrage oder Fragment ein.")]
    InvalidUrl,
    #[error("Für diese Adresse ist ein neuer API-Schlüssel erforderlich.")]
    KeyRequired,
    #[error(
        "Der Schlüssel enthält Leer- oder Sonderzeichen, die ein API-Schlüssel nicht enthalten darf."
    )]
    InvalidKey,
    #[error("Windows konnte den API-Schlüssel nicht speichern.")]
    KeyWrite,
    #[error("Windows konnte den Schlüsselstatus nicht lesen.")]
    KeyRead,
    #[error("Windows konnte einen alten API-Schlüssel nicht entfernen.")]
    KeyDelete,
    #[error("Eine Schlüsselreferenz ist ungültig.")]
    CredentialReference,
    #[error("Der Anmeldespeicher für API-Schlüssel ist nur unter Windows verfügbar.")]
    Unsupported,
    #[error("Die Anbieter-Datenbank konnte nicht bearbeitet werden.")]
    Database,
    #[error("Der Zugriff auf die Anbieterverwaltung ist fehlgeschlagen.")]
    Access,
}

impl From<rusqlite::Error> for ProviderError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Database
    }
}

pub struct ProviderService {
    lock_path: PathBuf,
    catalog_requests: catalog::CatalogRequests,
}

pub struct SaveProvider {
    pub id: Option<String>,
    pub expected_revision: Option<u32>,
    pub name: String,
    pub base_url: String,
    pub new_key: Option<String>,
}

impl ProviderService {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            lock_path: data_dir.join("model-providers.lock"),
            catalog_requests: catalog::CatalogRequests::default(),
        }
    }

    pub(crate) fn lock_file(&self, id: &str, purpose: &str) -> Result<File, ProviderError> {
        let id = Uuid::parse_str(id).map_err(|_| ProviderError::Conflict)?;
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(
                self.lock_path
                    .with_file_name(format!("model-provider-{id}-{purpose}.lock")),
            )
            .map_err(|_| ProviderError::Access)
    }

    /// Die Dateisperre gilt auch über mehrere App-Prozesse derselben Datenbank. Das Schließen
    /// des Handles gibt sie frei, auch bei Prozessabbruch zwischen Vormerkung und Aktivierung.
    fn lock(&self) -> Result<File, ProviderError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&self.lock_path)
            .map_err(|_| ProviderError::Access)?;
        file.lock().map_err(|_| ProviderError::Access)?;
        Ok(file)
    }

    pub fn recover(&self, database: &Database) {
        match self.lock() {
            Ok(_guard) => cleanup(database),
            Err(error) => diagnostics::log("model-providers", &error.to_string()),
        }
    }

    pub fn list(&self, database: &Database) -> Result<ModelProviders, ProviderError> {
        let _guard = self.lock()?;
        let (stored, cleanup_pending) = in_database(database, |connection| {
            Ok((rows::list(connection)?, rows::cleanup_pending(connection)?))
        })?;
        let providers = stored
            .into_iter()
            .map(|row| {
                let has_key = match row.credential_ref {
                    Some(reference) => credentials::exists(&reference)?,
                    None => false,
                };
                Ok(ModelProvider {
                    id: row.id,
                    name: row.name,
                    base_url: row.base_url,
                    has_key,
                    revision: row.revision,
                    default_model_id: row.default_model_id,
                })
            })
            .collect::<Result<_, ProviderError>>()?;
        Ok(ModelProviders {
            providers,
            cleanup_pending,
        })
    }

    pub fn save(&self, database: &Database, change: SaveProvider) -> Result<(), ProviderError> {
        let _guard = self.lock()?;
        cleanup(database);
        let name = change.name.trim();
        if name.is_empty() {
            return Err(ProviderError::InvalidName);
        }
        let base_url = normalize_url(&change.base_url)?;
        let new_key = change
            .new_key
            .as_deref()
            .map(str::trim)
            .filter(|key| !key.is_empty());
        if new_key.is_some_and(|key| !key.bytes().all(|byte| byte.is_ascii_graphic())) {
            return Err(ProviderError::InvalidKey);
        }
        let id = change.id.as_deref();
        let current = in_database(database, |connection| {
            current_at_revision(connection, id, change.expected_revision)
        })?;
        let same_address = current.as_ref().is_some_and(|row| row.base_url == base_url);
        if !same_address && new_key.is_none() {
            return Err(ProviderError::KeyRequired);
        }

        let reference = new_key.map(|_| credentials::reference());
        let result = (|| {
            if let Some((reference, key)) = reference.as_deref().zip(new_key) {
                in_database(database, |connection| {
                    Ok(rows::queue_cleanup(connection, reference)?)
                })?;
                credentials::write(reference, key)?;
            }
            in_database(database, |connection| {
                let transaction = connection.transaction()?;
                let current = current_at_revision(&transaction, id, change.expected_revision)?;
                if rows::name_taken(&transaction, name, id)? {
                    return Err(ProviderError::DuplicateName);
                }
                if same_address {
                    let mut row = current.ok_or(ProviderError::Conflict)?;
                    row.name = name.to_owned();
                    if let Some(reference) = reference.as_deref()
                        && let Some(previous) = row.credential_ref.replace(reference.to_owned())
                    {
                        rows::queue_cleanup(&transaction, &previous)?;
                    }
                    rows::update(&transaction, &row)?;
                } else {
                    if let Some(row) = current.as_ref() {
                        rows::deactivate(&transaction, row)?;
                    }
                    rows::insert(
                        &transaction,
                        &ProviderRow {
                            id: Uuid::new_v4().to_string(),
                            name: name.to_owned(),
                            base_url,
                            credential_ref: reference.clone(),
                            revision: 1,
                            default_model_id: None,
                        },
                    )?;
                }
                if let Some(reference) = reference.as_deref() {
                    rows::finish_cleanup(&transaction, reference)?;
                }
                transaction.commit()?;
                Ok(())
            })
        })();
        // Nach einem Fehlschlag steht hier die neue Referenz an. Nach Commit ist es die alte.
        cleanup(database);
        result
    }

    pub fn delete(
        &self,
        database: &Database,
        id: &str,
        expected_revision: u32,
    ) -> Result<(), ProviderError> {
        let _guard = self.lock()?;
        cleanup(database);
        in_database(database, |connection| {
            let transaction = connection.transaction()?;
            let row = current_at_revision(&transaction, Some(id), Some(expected_revision))?
                .ok_or(ProviderError::Conflict)?;
            rows::deactivate(&transaction, &row)?;
            transaction.commit()?;
            Ok(())
        })?;
        cleanup(database);
        Ok(())
    }

    pub fn set_default_model(
        &self,
        database: &Database,
        id: &str,
        model_id: Option<&str>,
    ) -> Result<(), ProviderError> {
        let _guard = self.lock()?;
        let model_id = model_id.map(str::trim).filter(|model| !model.is_empty());
        in_database(database, |connection| {
            if rows::set_default_model(connection, id, model_id)? == 0 {
                return Err(ProviderError::Conflict);
            }
            Ok(())
        })
    }

    pub fn recent_models(
        &self,
        database: &Database,
        id: &str,
    ) -> Result<Vec<String>, ProviderError> {
        in_database(database, |connection| {
            sessions::recent_cloud_models(connection, id).map_err(|_| ProviderError::Database)
        })
    }
}

fn current_at_revision(
    connection: &Connection,
    id: Option<&str>,
    expected_revision: Option<u32>,
) -> Result<Option<ProviderRow>, ProviderError> {
    let Some(id) = id else {
        return if expected_revision.is_none() {
            Ok(None)
        } else {
            Err(ProviderError::Conflict)
        };
    };
    let row = rows::active(connection, id)?.ok_or(ProviderError::Conflict)?;
    if Some(row.revision) != expected_revision {
        return Err(ProviderError::Conflict);
    }
    Ok(Some(row))
}

// Database::with hält die Verbindung nur während der SQL-Operation, nie beim Windows-Zugriff.
fn in_database<T>(
    database: &Database,
    work: impl FnOnce(&mut Connection) -> Result<T, ProviderError>,
) -> Result<T, ProviderError> {
    database
        .with(|connection| Ok(work(connection)))
        .map_err(|_| ProviderError::Database)?
}

fn cleanup(database: &Database) {
    let result = in_database(database, |connection| {
        Ok(rows::unreferenced_credentials(connection)?)
    });
    match result {
        Ok(references) => {
            for reference in references {
                if let Err(error) = credentials::delete(&reference).and_then(|()| {
                    in_database(database, |connection| {
                        Ok(rows::finish_cleanup(connection, &reference)?)
                    })
                }) {
                    diagnostics::log("model-providers", &error.to_string());
                }
            }
        }
        Err(error) => diagnostics::log("model-providers", &error.to_string()),
    }
}

pub(crate) fn normalize_url(input: &str) -> Result<String, ProviderError> {
    let input = input.trim();
    let (scheme, rest) = input.split_once("://").ok_or(ProviderError::InvalidUrl)?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if !scheme.eq_ignore_ascii_case("https")
        || authority.is_empty()
        || authority.contains('@')
        || input.contains('\\')
        || input
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err(ProviderError::InvalidUrl);
    }
    let url = Url::parse(input).map_err(|_| ProviderError::InvalidUrl)?;
    if url.host().is_none() || url.query().is_some() || url.fragment().is_some() {
        return Err(ProviderError::InvalidUrl);
    }
    Ok(url.as_str().trim_end_matches('/').to_owned())
}

/// Gemeinsame Transportvorgabe für Katalog, Verbindungsprüfung und Chat.
/// Aufrufer werten 3xx als Fehler aus. Ureq gibt die erste Antwort unverändert zurück.
pub fn http_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .build()
        .into()
}
