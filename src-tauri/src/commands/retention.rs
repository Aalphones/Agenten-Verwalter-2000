use std::sync::Arc;

use crate::db::Database;
use crate::error::CommandError;
use crate::retention::model::RetentionPreview;
use crate::retention::purge;

/// Wie viele Vorhaben und Sessions der nächste Lauf bei einer Frist von `days` Tagen löschen würde;
/// ändert nichts und gilt auch bei ausgeschaltetem Löschen.
#[tauri::command]
pub async fn retention_preview(
    database: tauri::State<'_, Arc<Database>>,
    days: u32,
) -> Result<RetentionPreview, CommandError> {
    purge::preview(&database, days)
}
