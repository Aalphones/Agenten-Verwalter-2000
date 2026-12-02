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

/// Beendet eine verwaiste Agenten-Kommandozeile samt Hilfsprozessen. Der Schnappschuss wird hier
/// frisch genommen: PID und Startzeit müssen noch zu einer Waise passen, sonst träfe der Abschuss
/// ein Programm, das die PID inzwischen übernommen hat.
#[tauri::command]
pub async fn memory_kill_orphan(pid: u32, started_at: f64) -> Result<(), CommandError> {
    if !crate::memory::is_current_orphan(pid, started_at) {
        return Err(CommandError::Invalid(
            "Prozess ist keine Waise mehr — Liste neu laden".to_owned(),
        ));
    }
    crate::processes::kill_process_tree(pid);
    Ok(())
}
