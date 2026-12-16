use crate::changes::{
    self,
    model::{ChangeScope, ChangesReach, FileDiff, FileLines, SessionChanges},
};
use crate::error::CommandError;
use crate::git;
use crate::sessions::registry::SessionRegistry;

// Die Commands sind `async`, damit die Git-Aufrufe nicht auf dem Haupt-Thread laufen.

/// Die Changes der Reichweite (ADR 014): nur die Session oder das ganze Vorhaben. Scheiterte
/// währenddessen ein Git-Start, ist die Liste unvollständig und wird nicht geliefert (ADR 097).
#[tauri::command]
pub async fn changes_load(
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    reach: ChangesReach,
) -> Result<SessionChanges, CommandError> {
    let before = git::start_failures();
    let input = registry.changes_input(&session_id, reach)?;
    let changes = changes::load(&input);
    git::ensure_no_start_failure_since(before, "Die Änderungsliste")?;
    Ok(changes)
}

/// `key` wie in `RepositoryChanges`: `"<Position>"`, `"<Position>/<Ordner>"` oder
/// `"<Position>:<Ordner>"` (ADR 020). Der Schlüssel kommt aus der Oberfläche; `sources::find`
/// nimmt nur einen, den die Changes derselben Reichweite selbst gebaut haben, bevor irgendetwas
/// ihn als Pfad benutzt.
#[tauri::command]
pub async fn changes_file_diff(
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    reach: ChangesReach,
    key: String,
    path: String,
    scope: ChangeScope,
) -> Result<FileDiff, CommandError> {
    let input = registry.changes_input(&session_id, reach)?;
    let source = changes::sources::find(&input, &key)?;
    changes::file_diff(&source, &path, scope, &input.own)
}

/// Die Zeilen `from..=to` der neuen Fassung einer Datei, für die unveränderten Stellen zwischen den
/// Änderungen (ADR 043). `key` und `path` wie bei `changes_file_diff`.
// Die Parameter sind die Aufrufform der Oberfläche (`loadFileLines`); einer davon stellt Tauri selbst.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn changes_file_lines(
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    reach: ChangesReach,
    key: String,
    path: String,
    scope: ChangeScope,
    from: u32,
    to: u32,
) -> Result<FileLines, CommandError> {
    changes::check_line_range(from, to)?;
    let input = registry.changes_input(&session_id, reach)?;
    let source = changes::sources::find(&input, &key)?;
    changes::file_lines(&source, &path, scope, &input.own, from, to)
}
