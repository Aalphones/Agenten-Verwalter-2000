use std::collections::HashSet;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::NaiveDate;
use tauri::Manager;

use crate::consumption;
use crate::consumption::backfill;
use crate::consumption::cache::ConsumptionCache;
use crate::consumption::compare;
use crate::consumption::implementation::implementation_receipt;
use crate::consumption::model::{
    CompareFilter, CompareView, ConsumptionReceipt, ImplementationConsumption,
};
use crate::consumption::overview::{self, SessionOverview};
use crate::db::{Database, consumption as rows};
use crate::error::CommandError;
use crate::memory::AgentRoot;
use crate::sessions::registry::SessionRegistry;

const DATE_FORMAT: &str = "%Y-%m-%d";
const USER_CREATED_MARK: &str = "user";

/// Rechnet den Beleg einer Session auf einem Arbeitsthread; unveränderte Transkripte kommen aus dem Cache.
#[tauri::command]
pub async fn consumption_session(
    app: tauri::AppHandle,
    session_id: String,
) -> Result<ConsumptionReceipt, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let database = Arc::clone(&app.state::<Arc<Database>>());
        let cache = Arc::clone(&app.state::<Arc<ConsumptionCache>>());
        consumption::receipt_for_session_cached(&database, &session_id, &cache)
            .map_err(CommandError::Internal)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Kosten, Tempo und Kontingent-Anteil je Session samt Prognose bis zum Reset, auf einem Arbeitsthread.
#[tauri::command]
pub async fn session_overview(app: tauri::AppHandle) -> Result<SessionOverview, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let database = Arc::clone(&app.state::<Arc<Database>>());
        let cache = Arc::clone(&app.state::<Arc<ConsumptionCache>>());
        let live_ids: HashSet<String> = app
            .state::<SessionRegistry>()
            .agent_roots()
            .into_iter()
            .map(|root: AgentRoot| root.session_id)
            .collect();
        overview::session_overview(&database, &cache, &live_ids, now_millis())
            .map_err(CommandError::Internal)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Rechnet den Beleg der Stationen einer Umsetzung auf einem Arbeitsthread.
#[tauri::command]
pub async fn consumption_implementation(
    app: tauri::AppHandle,
    implementation_id: String,
) -> Result<ImplementationConsumption, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let database = Arc::clone(&app.state::<Arc<Database>>());
        implementation_receipt(&database, &implementation_id).map_err(CommandError::Internal)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Liefert Vergleichswerte und startet das Nachrechnen, solange Zusammenfassungen fehlen.
#[tauri::command]
pub async fn consumption_compare(
    app: tauri::AppHandle,
    filter: CompareFilter,
) -> Result<CompareView, CommandError> {
    tauri::async_runtime::spawn_blocking(move || compare_for_app(&app, &filter))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

pub fn compare_for_app(
    app: &tauri::AppHandle,
    filter: &CompareFilter,
) -> Result<CompareView, CommandError> {
    let database = Arc::clone(&app.state::<Arc<Database>>());
    let (summaries, marks, expected) = database.with(|connection| {
        let summaries = rows::load_summaries(connection)?;
        let marks = rows::list_marks(connection)?;
        let expected = rows::claude_session_ids(connection)?.len();
        Ok((summaries, marks, expected))
    })?;
    let backfill = if summaries.len() < expected {
        backfill::start_backfill(app)
    } else {
        backfill::current()
    };
    let now = now_millis();
    let mut view = compare::compare(&summaries, &marks, filter, now);
    view.backfill = backfill;
    Ok(view)
}

/// Startet das Nachrechnen aller Claude-Verläufe; Fortschritt kommt über `consumption://backfill`.
#[tauri::command]
pub async fn consumption_backfill(app: tauri::AppHandle) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        backfill::start_backfill(&app);
        Ok(())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Setzt eine Verbrauchsmarke für ein Datum im ISO-Format.
#[tauri::command]
pub async fn consumption_mark_add(
    app: tauri::AppHandle,
    date: String,
    label: String,
) -> Result<i64, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        validate_mark_date(&date)?;
        if label.trim().is_empty() {
            return Err(CommandError::Internal(
                "Die Marke braucht einen Namen".to_owned(),
            ));
        }
        let database = Arc::clone(&app.state::<Arc<Database>>());
        database.with(|connection| {
            rows::add_mark(
                connection,
                &date,
                label.trim(),
                USER_CREATED_MARK,
                now_millis(),
            )
        })
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Entfernt eine Verbrauchsmarke.
#[tauri::command]
pub async fn consumption_mark_remove(app: tauri::AppHandle, id: i64) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let database = Arc::clone(&app.state::<Arc<Database>>());
        database.with(|connection| rows::remove_mark(connection, id))
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

pub fn validate_mark_date(date: &str) -> Result<(), CommandError> {
    NaiveDate::parse_from_str(date, DATE_FORMAT)
        .ok()
        .filter(|parsed| parsed.format(DATE_FORMAT).to_string() == date)
        .map(|_| ())
        .ok_or_else(|| CommandError::Internal("Datum muss YYYY-MM-DD sein".to_owned()))
}

pub fn now_millis() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_millis() as f64)
}
