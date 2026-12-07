//! Entwürfe prüfen und ansehen (Plan „Design-Baukasten“, ADR 090): Entwurfsordner, die der
//! Artefakt-Server unter `~entwurf/<handle>/…` ausliefert, und die Prüf-Ansicht, die eine Seite
//! in einer festen Breite lädt, `pruefung.js` laufen lässt und ein Bild macht.
use std::collections::VecDeque;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub mod candidates;
pub mod check;
pub mod copy;
pub mod create;
pub mod paths;
pub mod probe;
pub mod render;
pub mod tools;

/// So viele Ordner bleiben erreichbar; danach fällt der älteste Handle weg.
const MAX_FOLDERS: usize = 64;

/// Handle und Ordner je registriertem Entwurfsordner, ältester vorn; als Tauri-State verwaltet.
#[derive(Default)]
pub struct DesignFolders(Mutex<VecDeque<(String, PathBuf)>>);

impl DesignFolders {
    /// Der Handle des Ordners `folder` (er muss existieren); derselbe Ordner behält ihn.
    pub fn register(&self, folder: &Path) -> Result<String, String> {
        let real = fs::canonicalize(folder)
            .map_err(|error| format!("Ordner nicht lesbar ({}): {error}", folder.display()))?;
        if !real.is_dir() {
            return Err(format!("Kein Ordner: {}", folder.display()));
        }
        let mut entries = self.entries();
        if let Some((handle, _)) = entries
            .iter()
            .find(|(_, known): &&(String, PathBuf)| *known == real)
        {
            return Ok(handle.clone());
        }
        let handle: String = uuid::Uuid::new_v4().simple().to_string();
        entries.push_back((handle.clone(), real));
        if entries.len() > MAX_FOLDERS {
            entries.pop_front();
        }
        Ok(handle)
    }

    /// Die Datei `relative` unterhalb des Ordners hinter `handle`; `None`, wenn der Handle
    /// unbekannt ist, der Pfad hinausführt (`..`, absolut, Verknüpfung nach draußen) oder keine
    /// Datei dort liegt.
    pub fn resolve(&self, handle: &str, relative: &str) -> Option<PathBuf> {
        let root = self
            .entries()
            .iter()
            .find(|(known, _): &&(String, PathBuf)| known == handle)
            .map(|(_, path): &(String, PathBuf)| path.clone())?;
        resolve_inside(&root, relative)
    }

    /// Nach einem Panic eines anderen Threads bleibt die Liste brauchbar.
    fn entries(&self) -> MutexGuard<'_, VecDeque<(String, PathBuf)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `relative` besteht nur aus normalen Namen (Trenner `/`), und die kanonische Datei liegt in
/// `root`; ein Ordner-Ziel (`…/`) ist seine `index.html`.
fn resolve_inside(root: &Path, relative: &str) -> Option<PathBuf> {
    let mut path = root.to_path_buf();
    for part in relative.split('/').filter(|part| !part.is_empty()) {
        let mut components = Path::new(part).components();
        match (components.next(), components.next()) {
            (Some(Component::Normal(_)), None) => path.push(part),
            _ => return None,
        }
    }
    if relative.is_empty() || relative.ends_with('/') {
        path.push("index.html");
    }
    let real = fs::canonicalize(&path).ok()?;
    (real.starts_with(root) && real.is_file()).then_some(real)
}
