//! Typen, die Version und Aktualisierung von `agy` über die Tauri-Grenze beschreiben.
use serde::Serialize;
use ts_rs::TS;

use crate::cli_update::model::CliUpdateOutcome;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GeminiVersionStatus {
    /// Aus `agy --version`, z.B. `1.6.3`; `None` ohne `agy` oder bei unlesbarer Antwort.
    pub installed: Option<String>,
    /// Die Version aus dem Manifest, aus dem auch der Installer lädt.
    pub latest: Option<String>,
    /// `true`, nur wenn beide Versionen bekannt sind und `latest` neuer ist.
    pub has_update: bool,
    /// `agy` ist gefunden.
    pub can_update: bool,
    pub is_updating: bool,
    pub last_update: Option<CliUpdateOutcome>,
    /// Warum die installierte Version fehlt, wenn `agy` gefunden wurde.
    pub note: Option<String>,
    /// Fehler bei der Abfrage der neuesten Version.
    pub latest_error: Option<String>,
}
