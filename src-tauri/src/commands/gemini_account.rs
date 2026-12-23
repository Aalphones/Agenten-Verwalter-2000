use tauri::Manager;

use crate::account::model::AccountStatus;
use crate::agents::availability::AvailabilityService;
use crate::error::CommandError;
use crate::gemini_account::GeminiAccountService;

// `async`, damit das Warten auf `agy` nicht den Haupt-Thread blockiert.

/// Liest das Google-Konto neu und wartet dafür bis zu 15 s auf `agy login --status`.
#[tauri::command]
pub async fn gemini_account_load(
    app: tauri::AppHandle,
    service: tauri::State<'_, GeminiAccountService>,
) -> Result<AccountStatus, CommandError> {
    let account: AccountStatus = service.load();
    // Auch eine Anmeldung außerhalb des Verwalters zählt, sobald er sie gelesen hat.
    app.state::<AvailabilityService>()
        .apply_gemini_account(&app, &account);
    Ok(account)
}

/// Startet die Anmeldung in einem eigenen Fenster; eine bestehende wird vorher abgemeldet. Start
/// und Ende melden `gemini-account://changed`.
#[tauri::command]
pub async fn gemini_account_login(
    app: tauri::AppHandle,
    service: tauri::State<'_, GeminiAccountService>,
) -> Result<(), CommandError> {
    service.login(&app);
    Ok(())
}
