use crate::error::CommandError;
use crate::gemini_update::GeminiUpdateService;
use crate::gemini_update::model::GeminiVersionStatus;

// `async`, damit das Warten auf das Manifest nicht den Haupt-Thread blockiert.

/// Liest installierte und neueste Version von `agy` neu und wartet dafür bis zu 25 s.
#[tauri::command]
pub async fn gemini_update_load(
    service: tauri::State<'_, GeminiUpdateService>,
) -> Result<GeminiVersionStatus, CommandError> {
    Ok(service.load())
}

/// Startet `agy update`; Start und Ende melden `gemini-update://changed`.
#[tauri::command]
pub async fn gemini_update_run(
    app: tauri::AppHandle,
    service: tauri::State<'_, GeminiUpdateService>,
) -> Result<(), CommandError> {
    service.update(&app);
    Ok(())
}
