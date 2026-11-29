//! Typen der Aufbewahrung (ADR 078).
use serde::Serialize;
use ts_rs::TS;

/// Was der nächste Lauf bei einer bestimmten Frist löschen würde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RetentionPreview {
    pub projects: u32,
    pub sessions: u32,
}

/// Was ein Ausdünnen tatsächlich gelöscht hat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrimStats {
    pub files: u64,
    pub bytes: u64,
}
