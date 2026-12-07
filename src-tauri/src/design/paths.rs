//! Schreibgrenze der `design_`-Werkzeuge: erlaubt sind nur Pfade in den Repositories des Vorhabens
//! der Session und in dessen Artefakte-Ordner. Der Agent nennt `artefakte/<name>` oder
//! `<Repository>/<Pfad>`; alles andere (`..`, absolut, Laufwerk, Verknüpfung nach außen) lehnt der
//! Löser mit einem Satz ab.
use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::sessions::registry::SessionRegistry;

/// Erstes Segment für den Artefakte-Ordner des Vorhabens.
pub const ARTIFACTS: &str = "artefakte";
const OUTSIDE: &str =
    "Der Pfad liegt außerhalb der Repositories und des Artefakte-Ordners dieses Vorhabens.";

/// Die Wurzeln, in denen ein Aufruf schreiben und lesen darf.
pub struct Roots {
    pub artifacts: PathBuf,
    /// Workspace der Session; hier liegt ihr Scratchpad.
    pub workspace: PathBuf,
    /// Name und Arbeitsordner je Repository der Session.
    pub repositories: Vec<(String, PathBuf)>,
}

/// Ein geprüfter Pfad samt der Wurzel, in der er liegt.
pub struct Target {
    pub root: PathBuf,
    pub path: PathBuf,
}

/// Die Wurzeln der Session aus der Registry.
pub fn roots(app: &AppHandle, session_id: &str) -> Result<Roots, String> {
    let registry = app
        .try_state::<SessionRegistry>()
        .ok_or("Sessions nicht bereit.")?;
    let (workspace, repositories) = registry
        .repositories_of(session_id)
        .map_err(|error| error.to_string())?;
    let artifacts = registry
        .artifacts_dir(session_id)
        .map_err(|error| error.to_string())?;
    Ok(Roots {
        artifacts,
        repositories: repositories
            .iter()
            .map(|repository| (repository.name.clone(), repository.working_dir(&workspace)))
            .collect(),
        workspace,
    })
}

/// Löst die Eingabe des Agenten auf einen Pfad innerhalb der erlaubten Wurzeln auf.
pub fn allowed_target(app: &AppHandle, session_id: &str, input: &str) -> Result<PathBuf, String> {
    Ok(resolve_target(input, &roots(app, session_id)?)?.path)
}

/// Wie `allowed_target`, aber mit der Wurzel; ohne Registry zu prüfen.
pub fn resolve_target(input: &str, roots: &Roots) -> Result<Target, String> {
    let cleaned = input.trim().replace('\\', "/");
    if cleaned.starts_with('/') {
        return Err(OUTSIDE.to_owned());
    }
    let mut parts: Vec<&str> = cleaned
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if parts.is_empty() {
        return Err("Der Pfad fehlt.".to_owned());
    }
    if parts.iter().any(|part| *part == ".." || part.contains(':')) {
        return Err(OUTSIDE.to_owned());
    }
    let first = parts.remove(0);
    let root = if first.eq_ignore_ascii_case(ARTIFACTS) {
        roots.artifacts.clone()
    } else {
        roots
            .repositories
            .iter()
            .find(|(name, dir)| {
                first.eq_ignore_ascii_case(name)
                    || dir
                        .file_name()
                        .is_some_and(|folder| first.eq_ignore_ascii_case(&folder.to_string_lossy()))
            })
            .map(|(_, dir)| dir.clone())
            .ok_or_else(|| {
                format!(
                    "„{first}“ ist kein Repository dieses Vorhabens; erlaubt: artefakte{}.",
                    roots
                        .repositories
                        .iter()
                        .map(|(name, _)| format!(", {name}"))
                        .collect::<String>()
                )
            })?
    };
    let path = parts
        .iter()
        .fold(root.clone(), |path, part| path.join(part));
    ensure_inside(&root, &path)?;
    Ok(Target { root, path })
}

/// Der tiefste vorhandene Ordner über `path` liegt nach dem Auflösen von Verknüpfungen in `root`.
/// Fehlt `root` selbst, gibt es auch nichts darunter, das hinausführen könnte.
fn ensure_inside(root: &Path, path: &Path) -> Result<(), String> {
    let Ok(real_root) = fs::canonicalize(root) else {
        return Ok(());
    };
    let existing = path
        .ancestors()
        .find(|candidate| candidate.exists())
        .unwrap_or(root);
    let real = fs::canonicalize(existing).map_err(|error| format!("Pfad nicht lesbar: {error}"))?;
    if real.starts_with(&real_root) {
        Ok(())
    } else {
        Err(OUTSIDE.to_owned())
    }
}

/// `<Bibliothek>/_vault/design`, bei einem reinen Vault `<Ordner>/design`.
pub fn design_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let status = crate::vault::status(app);
    let library = status
        .dir
        .ok_or("Keine Bibliothek eingerichtet (Einstellungen → Skills & Umgebung → Bibliothek).")?;
    let library = PathBuf::from(library);
    [
        library.join("_vault").join("design"),
        library.join("design"),
    ]
    .into_iter()
    .find(|candidate| candidate.is_dir())
    .ok_or_else(|| "Die Bibliothek hat keinen Ordner design.".to_owned())
}
