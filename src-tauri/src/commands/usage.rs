use crate::agents::availability::AvailabilityService;
use crate::error::CommandError;
use crate::usage::UsageService;
use crate::usage::model::{UsageOverview, UsageProvider};

// `async`, damit der Zugriff auf den Zwischenspeicher nicht auf dem Haupt-Thread läuft.

/// Die Zwischenspeicher, ohne einen Abruf zu starten.
#[tauri::command]
pub async fn usage_load(
    service: tauri::State<'_, UsageService>,
    availability: tauri::State<'_, AvailabilityService>,
) -> Result<UsageOverview, CommandError> {
    Ok(service.overview(
        availability.is_codex_usable(),
        availability.is_gemini_usable(),
    ))
}

/// Startet einen Abruf des Abos `provider` im Hintergrund; das Ergebnis meldet `usage://changed`.
#[tauri::command]
pub async fn usage_refresh(
    app: tauri::AppHandle,
    service: tauri::State<'_, UsageService>,
    force: bool,
    provider: UsageProvider,
) -> Result<(), CommandError> {
    service.refresh(&app, provider, force);
    Ok(())
}
