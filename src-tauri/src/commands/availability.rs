use tauri::Manager;

use crate::agents::availability::{AgentAvailability, AvailabilityService};
use crate::error::CommandError;

/// Welche Betriebsarten gerade wählbar sind; mit `refresh` fragt der Core LM Studio sofort neu.
/// Änderungen meldet `availability://changed`.
#[tauri::command]
pub async fn agents_availability(
    app: tauri::AppHandle,
    refresh: bool,
) -> Result<AgentAvailability, CommandError> {
    // Die Frage an LM Studio wartet bis zu 3 s — nicht auf dem Thread der übrigen Befehle.
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<AvailabilityService>().snapshot(&app, refresh)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))
}
