use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager};

use crate::db::Database;
use crate::db::cloud_costs::{self, CloudLimits};
use crate::db::cloud_report::{self, CloudReport, CloudScope};
use crate::providers::budget::BudgetError;
use crate::providers::{
    ModelProviders, ProviderCatalog, ProviderError, ProviderService, ProviderVerification,
    SaveProvider,
};

async fn run<T: Send + 'static>(
    app: AppHandle,
    action: impl FnOnce(&ProviderService, &Database) -> Result<T, ProviderError> + Send + 'static,
) -> Result<T, ProviderError> {
    tauri::async_runtime::spawn_blocking(move || {
        action(
            &app.state::<ProviderService>(),
            &app.state::<Arc<Database>>(),
        )
    })
    .await
    .map_err(|_| ProviderError::Access)?
}

#[tauri::command]
pub async fn providers_list(app: AppHandle) -> Result<ModelProviders, ProviderError> {
    run(app, ProviderService::list).await
}

#[tauri::command]
pub async fn providers_models(
    app: AppHandle,
    id: String,
    refresh: bool,
) -> Result<ProviderCatalog, ProviderError> {
    let catalog = run(app.clone(), move |providers, database| {
        providers.models(database, &id, refresh)
    })
    .await?;
    if refresh {
        let _ = app.emit("providers://changed", ());
    }
    Ok(catalog)
}

#[tauri::command]
pub async fn providers_verify(
    app: AppHandle,
    id: String,
) -> Result<ProviderVerification, ProviderError> {
    run(app, move |providers, database| {
        providers.verify(database, &id)
    })
    .await
}

#[tauri::command]
pub async fn providers_save(
    app: AppHandle,
    id: Option<String>,
    expected_revision: Option<u32>,
    name: String,
    base_url: String,
    new_key: Option<String>,
) -> Result<(), ProviderError> {
    // Der Schlüssel bleibt ein Eingabeparameter. Keine Ausgabe und kein Diagnosekontext darüber.
    let change = SaveProvider {
        id,
        expected_revision,
        name,
        base_url,
        new_key,
    };
    run(app.clone(), |providers, database| {
        providers.save(database, change)
    })
    .await?;
    let _ = app.emit("providers://changed", ());
    Ok(())
}

#[tauri::command]
pub async fn providers_delete(
    app: AppHandle,
    id: String,
    expected_revision: u32,
) -> Result<(), ProviderError> {
    run(app.clone(), move |providers, database| {
        providers.delete(database, &id, expected_revision)
    })
    .await?;
    let _ = app.emit("providers://changed", ());
    Ok(())
}

#[tauri::command]
pub async fn providers_set_default_model(
    app: AppHandle,
    id: String,
    model_id: Option<String>,
) -> Result<(), ProviderError> {
    run(app.clone(), move |providers, database| {
        providers.set_default_model(database, &id, model_id.as_deref())
    })
    .await?;
    let _ = app.emit("providers://changed", ());
    Ok(())
}

#[tauri::command]
pub async fn providers_recent_models(
    app: AppHandle,
    id: String,
) -> Result<Vec<String>, ProviderError> {
    run(app, move |providers, database| {
        providers.recent_models(database, &id)
    })
    .await
}

#[tauri::command]
pub async fn cloud_limits_get(app: AppHandle) -> Result<CloudLimits, BudgetError> {
    run_budget(app, cloud_costs::get).await
}

#[tauri::command]
pub async fn cloud_limits_set(
    app: AppHandle,
    day_usd: Option<String>,
    month_usd: Option<String>,
) -> Result<CloudLimits, BudgetError> {
    run_budget(app, move |connection| {
        cloud_costs::set(connection, day_usd.as_deref(), month_usd.as_deref())
    })
    .await
}

/// Verbrauch eines Ausschnitts aus dem Anfragejournal samt Restbeträgen.
#[tauri::command]
pub async fn cloud_report(app: AppHandle, scope: CloudScope) -> Result<CloudReport, BudgetError> {
    run_budget(app, move |connection| {
        cloud_report::report(connection, &scope)
    })
    .await
}

async fn run_budget<T: Send + 'static>(
    app: AppHandle,
    action: impl FnOnce(&mut rusqlite::Connection) -> Result<T, BudgetError> + Send + 'static,
) -> Result<T, BudgetError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Arc<Database>>()
            .with(|connection| Ok(action(connection)))
            .map_err(|_| BudgetError::Database)?
    })
    .await
    .map_err(|_| BudgetError::Database)?
}
