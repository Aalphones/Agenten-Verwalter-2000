//! Verbrauchsbeleg: rechnet aus dem Transkript der Claude-Kommandozeile, wohin die Kosten einer
//! Session gingen ([ADR 080](../../../docs/decisions/080-verbrauchsbeleg.md)).
use std::path::{Path, PathBuf};

use crate::agents::claude::locate;

pub mod attribute;
pub mod classify;
pub mod model;
pub mod receipt;
pub mod render;
pub mod transcript;
pub mod weights;

pub use model::ConsumptionReceipt;

const TRANSCRIPT_EXTENSION: &str = "jsonl";

/// Rechnet den Beleg einer Transkript-Datei.
pub fn receipt_from_transcript(path: &Path) -> Result<ConsumptionReceipt, String> {
    if !path.is_file() {
        return Err(
            "Für diese Session gibt es keinen Verlauf der Claude-Kommandozeile.".to_string(),
        );
    }
    receipt::build(path).map_err(|error: std::io::Error| format!("Verlauf nicht lesbar: {error}"))
}

/// Sucht das Transkript einer Session: die erste `.jsonl` unter den Fundstellen der Kommandozeile.
pub fn transcript_of(session_id: &str) -> Option<PathBuf> {
    locate::transcript_paths(session_id)
        .into_iter()
        .find(|path: &PathBuf| {
            path.extension()
                .is_some_and(|extension: &std::ffi::OsStr| extension == TRANSCRIPT_EXTENSION)
                && path.is_file()
        })
}
