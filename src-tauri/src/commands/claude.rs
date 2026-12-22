use crate::agents::claude::models::{self, ClaudeModel};
use crate::filesystem::workspace::data_dir;

#[tauri::command]
pub async fn claude_models(app: tauri::AppHandle) -> Result<Vec<ClaudeModel>, String> {
    let cwd = data_dir(&app).map_err(|error| error.to_string())?;
    tauri::async_runtime::spawn_blocking(move || models::load(&cwd))
        .await
        .map_err(|error| error.to_string())?
}
