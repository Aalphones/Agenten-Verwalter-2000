use std::path::{Path, PathBuf};
use std::sync::Arc;

use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

use crate::artifacts::server::{ArtifactServer, SERVER_MISSING};
use crate::db::Database;
use crate::environment::{self, EnvironmentService, mirror, model::EnvironmentStatus};
use crate::error::CommandError;
use crate::filesystem::native_path;
use crate::filesystem::workspace::data_dir;
use crate::vault::{
    self, edit,
    library::VaultLayout,
    model::{
        VaultDeleted, VaultMirror, VaultRestoreOutcome, VaultState, VaultStatus, VaultText,
        VaultTree, VaultWrite, VaultWriteOutcome,
    },
    resolve,
    search::{self, VaultQuery, VaultSearchResult},
    skeleton,
};

// `async`, damit das Prüfen und Beschreiben des Ordners nicht auf dem Haupt-Thread läuft.

#[tauri::command]
pub async fn vault_status(app: tauri::AppHandle) -> Result<VaultStatus, CommandError> {
    Ok(vault::status(&app))
}

/// Gleicht den Index im Hintergrund mit dem Ordner ab; kehrt sofort zurück.
#[tauri::command]
pub async fn vault_rescan(app: tauri::AppHandle) -> Result<(), CommandError> {
    vault::spawn_scan(&app);
    Ok(())
}

/// Schreibt das Grundgerüst in den leeren Vault-Ordner bzw. nach `_vault` der Bibliothek;
/// `skeleton::create` prüft, dass das Ziel leer ist.
#[tauri::command]
pub async fn vault_create_skeleton(app: tauri::AppHandle) -> Result<VaultStatus, CommandError> {
    let current: VaultStatus = vault::status(&app);
    let Some(dir) = current
        .dir
        .as_deref()
        .filter(|_| current.state == VaultState::Ready)
    else {
        return Err(CommandError::Internal(
            "Der Vault ist nicht bereit.".to_owned(),
        ));
    };
    skeleton::create(Path::new(dir))?;
    vault::announce(&app);
    Ok(vault::status(&app))
}

/// Sucht im Vault für das Suchfeld der Bibliothek; zieht den Index bei Bedarf nach, ohne zu warten.
#[tauri::command]
pub async fn vault_find(
    app: tauri::AppHandle,
    query: VaultQuery,
) -> Result<VaultSearchResult, CommandError> {
    vault::search::search(&app, &query)
}

/// Öffnet eine eingelesene Datei oder einen Ordner mit dem Standardprogramm, mit `reveal` zeigt
/// sie den Eintrag im Explorer. Nur Pfade, die auch `vault_get` liest.
#[tauri::command]
pub async fn vault_open(
    app: tauri::AppHandle,
    path: String,
    reveal: bool,
) -> Result<(), CommandError> {
    let target: PathBuf = vault::resolve(&app, &path).map_err(CommandError::Internal)?;
    if reveal {
        app.opener()
            .reveal_item_in_dir(&target)
            .map_err(|error| CommandError::Io(error.to_string()))
    } else {
        app.opener()
            .open_path(target.to_string_lossy(), None::<&str>)
            .map_err(|error| CommandError::Io(error.to_string()))
    }
}

/// Der Baum der Bibliothek aus dem Index.
#[tauri::command]
pub async fn vault_tree(app: tauri::AppHandle) -> Result<VaultTree, CommandError> {
    let (root, _) = library_folder(&app)?;
    let index = vault::index(&app)?;
    edit::tree(&root, &index)
}

#[tauri::command]
pub async fn vault_read_text(
    app: tauri::AppHandle,
    path: String,
) -> Result<VaultText, CommandError> {
    let (root, layout) = library_folder(&app)?;
    edit::read_text(&root, layout, &path)
}

/// Speichert oder legt an, zieht den Index nach und spiegelt eine gespiegelte Datei sofort.
#[tauri::command]
pub async fn vault_write_text(
    app: tauri::AppHandle,
    database: tauri::State<'_, Arc<Database>>,
    environment: tauri::State<'_, EnvironmentService>,
    request: VaultWrite,
) -> Result<VaultWriteOutcome, CommandError> {
    let (root, layout) = library_folder(&app)?;
    let mut outcome: VaultWriteOutcome = edit::write_text(&root, layout, &request)?;
    if let VaultWriteOutcome::Saved {
        mirror,
        environment: mirrored_status,
        ..
    } = &mut outcome
    {
        vault::spawn_scan(&app);
        let saved = SavedFile {
            root: &root,
            layout,
            path: &request.path,
        };
        (*mirror, *mirrored_status) = mirror_saved(&app, &database, &environment, &saved);
    }
    Ok(outcome)
}

/// Verschiebt eine Datei in den Papierkorb und nimmt die gleiche Kopie unter `~\.claude` mit.
#[tauri::command]
pub async fn vault_delete_file(
    app: tauri::AppHandle,
    path: String,
) -> Result<VaultDeleted, CommandError> {
    let (root, layout) = library_folder(&app)?;
    let deleted: VaultDeleted = edit::delete_file(
        &root,
        layout,
        &path,
        &edit::trash_root(&data_dir(&app)?),
        &environment::claude_dir(&app)?,
    )?;
    vault::spawn_scan(&app);
    Ok(deleted)
}

/// Holt eine gelöschte Datei zurück und spiegelt sie wie nach dem Speichern.
#[tauri::command]
pub async fn vault_restore_file(
    app: tauri::AppHandle,
    database: tauri::State<'_, Arc<Database>>,
    environment: tauri::State<'_, EnvironmentService>,
    trash_id: String,
) -> Result<VaultRestoreOutcome, CommandError> {
    let (root, _) = library_folder(&app)?;
    let mut outcome: VaultRestoreOutcome =
        edit::restore_file(&root, &edit::trash_root(&data_dir(&app)?), &trash_id)?;
    if let VaultRestoreOutcome::Restored {
        path,
        mirror,
        environment: mirrored_status,
    } = &mut outcome
    {
        vault::spawn_scan(&app);
        let saved = SavedFile {
            root: &root,
            // Neu bestimmt: erst die zurückgeholte Datei kann den Ordner wieder zur Bibliothek machen.
            layout: vault::library::layout(&root),
            path,
        };
        (*mirror, *mirrored_status) = mirror_saved(&app, &database, &environment, &saved);
    }
    Ok(outcome)
}

/// Die Adresse einer Datei der Bibliothek im Artefakt-Server; ohne `?view=1` liefert er darunter
/// die Datei selbst. Ob es sie gibt, prüft erst die Anfrage.
#[tauri::command]
pub async fn vault_preview_url(
    app: tauri::AppHandle,
    path: String,
) -> Result<String, CommandError> {
    let (root, layout) = library_folder(&app)?;
    edit::path_allowed(&root, layout, &path).map_err(CommandError::Internal)?;
    let server = app
        .try_state::<ArtifactServer>()
        .ok_or_else(|| CommandError::Internal(SERVER_MISSING.to_owned()))?;
    Ok(server.library_file_url(&path))
}

/// Die Adresse der Seite, die den `block`-ten `html`-Block (ab 0) einer Markdown-Datei der
/// Bibliothek lebend zeigt; `theme` ist `hell` oder `dunkel`, `candidate` die Kennung eines
/// Design-Vorschlags, dessen Operationen schon gelten sollen. Ob es Datei und Block gibt, prüft
/// erst die Anfrage.
#[tauri::command]
pub async fn vault_example_url(
    app: tauri::AppHandle,
    path: String,
    block: u32,
    theme: String,
    candidate: Option<i64>,
) -> Result<String, CommandError> {
    let dark = match theme.as_str() {
        "dunkel" => true,
        "hell" => false,
        other => {
            return Err(CommandError::Internal(format!(
                "Unbekanntes Thema „{other}“ (hell oder dunkel)."
            )));
        }
    };
    let (root, layout) = library_folder(&app)?;
    edit::path_allowed(&root, layout, &path).map_err(CommandError::Internal)?;
    let server = app
        .try_state::<ArtifactServer>()
        .ok_or_else(|| CommandError::Internal(SERVER_MISSING.to_owned()))?;
    Ok(server.example_url(&path, block as usize, dark, candidate))
}

/// Ordner der Bibliothek und sein Aufbau, wie er jetzt auf der Platte liegt. Bewusst nicht aus
/// dem Index: vor dem ersten Abgleich gälte jeder Ordner als reiner Vault, und damit alles darin
/// als beschreibbar.
fn library_folder(app: &tauri::AppHandle) -> Result<(PathBuf, VaultLayout), CommandError> {
    let status: VaultStatus = vault::status(app);
    match (status.dir, status.layout) {
        (Some(dir), Some(layout)) => Ok((PathBuf::from(dir), layout)),
        _ => Err(CommandError::Internal(
            status
                .message
                .unwrap_or_else(|| search::NOT_SET_UP.to_owned()),
        )),
    }
}

/// Eine gerade geschriebene Datei der Bibliothek.
struct SavedFile<'a> {
    root: &'a Path,
    layout: VaultLayout,
    path: &'a str,
}

/// Spiegelt, wenn die Datei zum Abgleich gehört. Ein Fehler dabei ist keiner des Speicherns und
/// steht in `Failed`.
fn mirror_saved(
    app: &tauri::AppHandle,
    database: &Database,
    service: &EnvironmentService,
    saved: &SavedFile,
) -> (VaultMirror, Option<EnvironmentStatus>) {
    let entry = mirror::entry_of(saved.path).filter(|_| saved.layout == VaultLayout::Library);
    let Some((kind, name)) = entry else {
        return (VaultMirror::NotMirrored, None);
    };
    let outcome = environment::claude_dir(app).and_then(|claude_dir: PathBuf| {
        let status: EnvironmentStatus = environment::run_mirror(app, database, service)?;
        Ok((claude_dir, status))
    });
    match outcome {
        Err(error) => (
            VaultMirror::Failed {
                message: resolve::sentence(error),
            },
            None,
        ),
        Ok((claude_dir, status)) => {
            let relative: PathBuf = native_path(saved.path);
            let state: VaultMirror = edit::mirror_state(
                &status,
                kind,
                &name,
                &saved.root.join(&relative),
                &claude_dir.join(&relative),
            );
            (state, Some(status))
        }
    }
}
