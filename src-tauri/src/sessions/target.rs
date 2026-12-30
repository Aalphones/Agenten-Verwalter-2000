use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agents::claude::local::{self, LocalBackend};
use crate::db::{Database, model_providers};
use crate::error::CommandError;
use crate::settings::model::OperatingMode;
use crate::standalone::llm::CloudReference;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CloudChoice {
    pub provider_id: String,
    pub model_id: String,
}

impl CloudChoice {
    pub(crate) fn from_columns(
        provider_id: Option<String>,
        model_id: Option<String>,
    ) -> Option<Self> {
        provider_id
            .zip(model_id)
            .map(|(provider_id, model_id)| Self {
                provider_id,
                model_id,
            })
    }

    pub(crate) fn columns(choice: Option<&Self>) -> (Option<&str>, Option<&str>) {
        choice.map_or((None, None), |choice| {
            (Some(&choice.provider_id), Some(&choice.model_id))
        })
    }

    pub(crate) fn reference(
        &self,
        connection: &Connection,
        session_id: &str,
        station_id: Option<String>,
    ) -> Result<CloudReference, CommandError> {
        let provider = model_providers::active(connection, &self.provider_id)?.ok_or_else(|| {
            CommandError::LocalModelUnavailable(format!(
                "Der gewählte Cloud-Anbieter ({}) wurde entfernt. Das Modell „{}“ kann dort nicht gestartet werden.",
                self.provider_id, self.model_id,
            ))
        })?;
        Ok(CloudReference {
            provider_id: self.provider_id.clone(),
            revision: provider.revision,
            model_id: self.model_id.clone(),
            session_id: session_id.to_owned(),
            station_id,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SessionTarget {
    pub mode: OperatingMode,
    pub local_model: Option<String>,
    pub cloud: Option<CloudChoice>,
}

impl SessionTarget {
    /// Eine Cloud-Wahl läuft nur in Autark. Nur eine Station ohne eigene Zielwahl übernimmt den Cloud-Anbieter ihrer Vorlage.
    pub fn resolve(
        mode: Option<OperatingMode>,
        local_model: Option<String>,
        cloud: Option<CloudChoice>,
        inherited: &Self,
    ) -> Result<Self, CommandError> {
        if let Some(cloud) = cloud {
            if mode.is_some_and(|mode| mode != OperatingMode::Standalone) {
                return Err(CommandError::LocalModelUnavailable(
                    "Cloud-Modelle laufen nur über Autark.".to_owned(),
                ));
            }
            if local_model.is_some()
                || cloud.provider_id.trim().is_empty()
                || cloud.model_id.trim().is_empty()
            {
                return Err(CommandError::LocalModelUnavailable(
                    "Eine Cloud-Wahl braucht Anbieter und Modell. Wähle dafür kein lokales Modell."
                        .to_owned(),
                ));
            }
            return Ok(Self {
                mode: OperatingMode::Standalone,
                local_model: None,
                cloud: Some(cloud),
            });
        }
        if mode.is_none() && local_model.is_none() {
            return Ok(inherited.clone());
        }
        Ok(Self {
            mode: mode.unwrap_or(inherited.mode),
            local_model: local_model.or_else(|| inherited.local_model.clone()),
            cloud: None,
        })
    }

    /// Was eine Folge-Session oder Station von dieser Vorlage übernimmt: Eine Cloud-Wahl läuft in
    /// Autark, auch wenn die Vorlage sie noch mit Claude Code führt (ADR 108).
    pub fn for_successor(mut self) -> Self {
        if self.cloud.is_some() {
            self.mode = OperatingMode::Standalone;
        }
        self
    }

    pub fn provider(&self) -> Option<&str> {
        self.cloud
            .as_ref()
            .map(|choice| choice.provider_id.as_str())
    }

    pub fn backend(
        &self,
        database: &Database,
        session_id: &str,
        station_id: Option<String>,
    ) -> Result<Option<LocalBackend>, CommandError> {
        let reference = self
            .cloud
            .as_ref()
            .map(|choice| {
                database.with(|connection| choice.reference(connection, session_id, station_id))
            })
            .transpose()?;
        local::resolve(
            self.mode,
            self.local_model.as_deref(),
            reference.as_ref().map(|reference| (reference, database)),
        )
    }
}
