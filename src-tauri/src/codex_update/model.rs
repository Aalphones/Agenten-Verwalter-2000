//! Typen, die Version und Aktualisierung von Codex über die Tauri-Grenze beschreiben.
use serde::Serialize;
use ts_rs::TS;

use crate::cli_update::model::CliUpdateOutcome;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CodexVersionStatus {
    /// Die Version der VS-Code-Erweiterung, aus der der Verwalter Codex startet, z.B. `26.1209.22210`;
    /// `None`, wenn Codex von woanders kommt oder nicht gefunden wurde.
    pub installed: Option<String>,
    /// Die jüngste stabile Version der Erweiterung im Marketplace; `None`, wenn die Abfrage scheiterte
    /// oder Codex nicht aus der Erweiterung stammt.
    pub latest: Option<String>,
    /// `true`, nur wenn beide Versionen bekannt sind und `latest` neuer ist.
    pub has_update: bool,
    /// Der Verwalter kann aktualisieren: Codex stammt aus der Erweiterung und die Kommandozeile von
    /// VS Code (`code`) ist auffindbar.
    pub can_update: bool,
    pub is_updating: bool,
    pub last_update: Option<CliUpdateOutcome>,
    /// Warum nicht aktualisiert werden kann, wenn Codex gefunden wurde.
    pub note: Option<String>,
    /// Fehler bei der Abfrage der jüngsten Version.
    pub latest_error: Option<String>,
}
