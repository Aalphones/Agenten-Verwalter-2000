//! Befehle für die Design-Vorschläge (ADR 091): auflisten, ansehen, übernehmen, verwerfen,
//! zurücknehmen und die Adresse der Vorschau.
use tauri::Manager;

use crate::artifacts::server::{ArtifactServer, SERVER_MISSING};
use crate::db::design_candidates::CandidateStatus;
use crate::design::candidates::{self, DesignCandidate};
use crate::error::CommandError;

#[tauri::command]
pub async fn design_candidates_list(
    app: tauri::AppHandle,
    status: Option<CandidateStatus>,
) -> Result<Vec<DesignCandidate>, CommandError> {
    candidates::list(&app, status)
}

#[tauri::command]
pub async fn design_candidate_get(
    app: tauri::AppHandle,
    id: i64,
) -> Result<DesignCandidate, CommandError> {
    candidates::get(&app, id)
}

// Übernahme und Rücknahme schreiben Dateien und starten Python (bis 60 s): nicht auf dem
// Laufzeit-Thread.

#[tauri::command]
pub async fn design_candidate_apply(
    app: tauri::AppHandle,
    id: i64,
) -> Result<DesignCandidate, CommandError> {
    tauri::async_runtime::spawn_blocking(move || candidates::apply(&app, id))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

#[tauri::command]
pub async fn design_candidate_reject(
    app: tauri::AppHandle,
    id: i64,
) -> Result<DesignCandidate, CommandError> {
    tauri::async_runtime::spawn_blocking(move || candidates::reject(&app, id))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

#[tauri::command]
pub async fn design_candidate_revert(
    app: tauri::AppHandle,
    id: i64,
) -> Result<DesignCandidate, CommandError> {
    tauri::async_runtime::spawn_blocking(move || candidates::revert(&app, id))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Die Adresse der Vorschau eines Vorschlags im Artefakt-Server: die Seite mit den Operationen
/// des Vorschlags, solange er offen ist, danach die Seite der Bibliothek.
#[tauri::command]
pub async fn design_candidate_preview_url(
    app: tauri::AppHandle,
    id: i64,
) -> Result<String, CommandError> {
    let library_path = candidates::preview_library_path(&app, id)?;
    let server = app
        .try_state::<ArtifactServer>()
        .ok_or_else(|| CommandError::Internal(SERVER_MISSING.to_owned()))?;
    Ok(server.proposal_file_url(id, &library_path))
}
