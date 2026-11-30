use std::sync::Arc;

use crate::db::Database;
use crate::error::CommandError;
use crate::lmstudio::{self, model::LocalModels};
use crate::settings::{
    self,
    model::{Settings, SettingsChange, SettingsOverview},
};
use crate::skins;
use crate::vault;

// `async`, damit Datenbank und Skill-Ordner nicht auf dem Haupt-Thread gelesen werden.

#[tauri::command]
pub async fn settings_load(
    app: tauri::AppHandle,
    database: tauri::State<'_, Arc<Database>>,
) -> Result<SettingsOverview, CommandError> {
    settings::overview(&app, &database)
}

#[tauri::command]
pub async fn settings_update(
    app: tauri::AppHandle,
    database: tauri::State<'_, Arc<Database>>,
    change: SettingsChange,
) -> Result<Settings, CommandError> {
    let changes_skin_style = matches!(change, SettingsChange::SkinStyle { .. });
    let changes_vault = matches!(
        change,
        SettingsChange::LibraryDir { .. } | SettingsChange::VaultEnabled { .. }
    );
    let updated = settings::update(&database, change)?;
    if changes_skin_style {
        skins::icon::apply_with(&app, &database);
    }
    if changes_vault {
        vault::announce(&app);
        vault::spawn_scan(&app);
    }
    Ok(updated)
}

/// Die Modelle aus LM Studio; ein nicht erreichbarer Server steht in `error`, kein Fehler.
#[tauri::command]
pub async fn settings_local_models() -> Result<LocalModels, CommandError> {
    Ok(lmstudio::list())
}
