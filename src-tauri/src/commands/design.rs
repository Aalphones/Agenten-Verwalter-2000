//! Vorübergehender Debug-Befehl der Probe zur Prüf-Ansicht (ADR 090); bleibt bis Phase 7 des Plans
//! „Design-Baukasten“. Aufruf aus den Entwicklerwerkzeugen:
//! `await window.__TAURI_INTERNALS__.invoke('design_render_probe', { outDir: '<Ordner>' })`.
//! Ohne Fenster läuft dieselbe Probe über `cargo run --example design-probe`.
use std::path::{Path, PathBuf};

use tauri::AppHandle;

use crate::design::probe;
use crate::error::CommandError;
use crate::vault;

/// Läuft alle Probe-Läufe (beide Wege) und schreibt Bilder und `probe.jsonl` nach `out_dir`.
#[tauri::command]
pub async fn design_render_probe(app: AppHandle, out_dir: String) -> Result<String, CommandError> {
    let status = vault::status(&app);
    let dir = status
        .dir
        .ok_or_else(|| CommandError::Internal("Keine Bibliothek eingerichtet".to_owned()))?;
    let design = design_dir(Path::new(&dir))
        .ok_or_else(|| CommandError::Internal("Kein Ordner design in der Bibliothek".to_owned()))?;
    let out = PathBuf::from(out_dir);
    tauri::async_runtime::spawn_blocking(move || probe::run(&app, &design, &out))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
        .map_err(CommandError::Internal)
}

/// `<Bibliothek>/_vault/design`, bei einem reinen Vault `<Ordner>/design`.
fn design_dir(library: &Path) -> Option<PathBuf> {
    [
        library.join("_vault").join("design"),
        library.join("design"),
    ]
    .into_iter()
    .find(|candidate| candidate.is_dir())
}
