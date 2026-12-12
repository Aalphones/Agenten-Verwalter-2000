use crate::codex_update::CodexUpdateService;
use crate::codex_update::model::CodexVersionStatus;
use crate::error::CommandError;

// `async`, damit das Warten auf den Marketplace nicht den Haupt-Thread blockiert.

/// Liest installierte und jüngste Version von Codex neu und wartet dafür bis zu 25 s.
#[tauri::command]
pub async fn codex_update_load(
    service: tauri::State<'_, CodexUpdateService>,
) -> Result<CodexVersionStatus, CommandError> {
    Ok(service.load())
}

/// Aktualisiert die Codex-Erweiterung über VS Code; Start und Ende melden `codex-update://changed`.
#[tauri::command]
pub async fn codex_update_run(
    app: tauri::AppHandle,
    service: tauri::State<'_, CodexUpdateService>,
) -> Result<(), CommandError> {
    service.update(&app);
    Ok(())
}
