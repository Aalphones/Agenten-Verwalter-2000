use crate::error::CommandError;
use crate::memory::MemoryService;
use crate::memory::model::{MemoryDetails, MemorySnapshot};
use crate::sessions::registry::SessionRegistry;

/// Letzter Messwert, ohne eine neue Abfrage zu starten.
#[tauri::command]
pub async fn memory_load(
    service: tauri::State<'_, MemoryService>,
) -> Result<Option<MemorySnapshot>, CommandError> {
    Ok(service.load())
}

/// Prozessliste nur auf Abruf; sie wird mit dem letzten System-Messwert verbunden.
#[tauri::command]
pub async fn memory_details(
    service: tauri::State<'_, MemoryService>,
    registry: tauri::State<'_, SessionRegistry>,
) -> Result<MemoryDetails, CommandError> {
    let snapshot = service
        .load()
        .ok_or_else(|| CommandError::Internal("Speichermessung nicht verfügbar".to_owned()))?;
    crate::memory::details(snapshot, registry.agent_roots()).map_err(CommandError::Internal)
}
