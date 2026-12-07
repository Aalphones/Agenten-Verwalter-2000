//! Typen, die den Stand des Developer Vault (ADR 068) und das Bearbeiten der Bibliothek
//! (ADR 072) über die Tauri-Grenze beschreiben. Pfade sind relativ zur Bibliothek, Trenner `/`.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::library::VaultLayout;
use crate::environment::model::EnvironmentStatus;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultTree {
    pub layout: VaultLayout,
    /// Sortiert nach Gruppe, Untergruppe, Titel.
    pub artifacts: Vec<VaultTreeArtifact>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultTreeArtifact {
    pub path: String,
    pub title: String,
    pub description: String,
    pub kind: String,
    pub group: String,
    pub subgroup: String,
    /// true: Ordner-Artefakt (Skill-Ordner, Ordner mit manifest.yaml), sonst eine einzelne Datei.
    pub is_folder: bool,
    /// Sortiert nach Pfad.
    pub files: Vec<VaultTreeFile>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultTreeFile {
    pub path: String,
    #[ts(type = "number")]
    pub size: i64,
    #[ts(type = "number")]
    pub modified_ms: i64,
    pub editable: bool,
    /// Nur bei einer Markdown-Datei mit `beispiel` im Kopf: ihre `## `-Überschriften.
    pub sections: Vec<VaultTreeSection>,
}

/// Eine `## `-Überschrift einer Datei im Baum.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultTreeSection {
    /// Zeile der Überschrift in der ganzen Datei, ab 1.
    pub line: u32,
    pub title: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LineEnding {
    Lf,
    Crlf,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultText {
    pub path: String,
    /// Mit `\n` als Zeilenende, ohne BOM.
    pub text: String,
    /// Sha256 der Bytes auf der Platte.
    pub hash: String,
    #[ts(type = "number")]
    pub modified_ms: i64,
    pub line_ending: LineEnding,
    pub bom: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultWrite {
    pub path: String,
    pub text: String,
    /// None: Datei neu anlegen (darf nicht existieren). Some: Hash beim Öffnen.
    pub expected_hash: Option<String>,
    /// true: fremde Änderung überschreiben („Meine Fassung speichern“).
    pub force: bool,
    pub line_ending: LineEnding,
    pub bom: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum VaultWriteOutcome {
    Saved {
        hash: String,
        #[ts(type = "number")]
        modified_ms: i64,
        #[ts(type = "number")]
        size: i64,
        mirror: VaultMirror,
        /// Stand des Abgleichs nach dem Spiegeln; `None`, wenn nicht gespiegelt wurde.
        environment: Option<EnvironmentStatus>,
    },
    /// Auf der Platte liegt nicht mehr der Stand von `expected_hash`; 0, wenn die Datei fehlt.
    Changed {
        #[ts(type = "number")]
        modified_ms: i64,
    },
    /// Neu anlegen, aber die Datei gibt es schon.
    Exists,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum VaultMirror {
    NotMirrored,
    Mirrored,
    Pending { reason: String },
    Failed { message: String },
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultDeleted {
    pub path: String,
    pub trash_id: String,
    pub mirror_copy: MirrorCopy,
}

/// Was mit der Kopie unter `~\.claude` beim Löschen geschah.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum MirrorCopy {
    NotMirrored,
    Removed,
    Kept { reason: String },
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum VaultRestoreOutcome {
    Restored {
        path: String,
        mirror: VaultMirror,
        environment: Option<EnvironmentStatus>,
    },
    /// Am alten Ort liegt inzwischen wieder eine Datei; nichts überschrieben.
    Exists { path: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum VaultState {
    /// Kein Ordner gewählt oder der Schalter ist aus.
    Off,
    /// Der gewählte Ordner existiert nicht.
    Missing,
    Scanning,
    Ready,
    /// Der Ordner ist unbrauchbar oder der Abgleich ist gescheitert.
    Error,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatus {
    pub state: VaultState,
    pub dir: Option<String>,
    /// Zeilen in `files`.
    pub files: u32,
    /// Zeilen in `artifacts`.
    pub artifacts: u32,
    /// Zeilen in `files` mit gesetztem `error`.
    pub skipped: u32,
    /// Ende des letzten vollständigen Abgleichs in ms seit Epoche.
    pub scanned_at: Option<i64>,
    /// Ein Satz zu `Missing` und `Error`, sonst `None`.
    pub message: Option<String>,
    /// Aufbau des Ordners; `None` ohne brauchbaren Ordner.
    pub layout: Option<VaultLayout>,
    /// Das Grundgerüst lässt sich schreiben: in einem reinen Vault ist der Ordner ohne sichtbare
    /// Einträge, in einer Bibliothek fehlt `_vault` oder hat keine sichtbaren Einträge.
    pub can_create_skeleton: bool,
}
