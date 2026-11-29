//! Das Scratchpad eines Workspace ausdünnen: Bau-Ordner und schwere Binärdateien löschen,
//! alles andere bleibt (ADR 078).
use std::fs::{self, Metadata};
use std::io;
use std::path::Path;

use super::model::TrimStats;
use crate::background::scratchpad::WORKSPACE_FOLDER;

/// Ordner, die als Ganzes gelöscht werden (Groß/Klein egal).
const REMOVED_DIRS: [&str; 10] = [
    "node_modules",
    "target",
    ".git",
    "dist",
    "build",
    ".venv",
    "__pycache__",
    ".next",
    ".gradle",
    ".pnpm-store",
];
/// Endungen, deren Dateien in jeder Größe gelöscht werden (Groß/Klein egal).
const REMOVED_EXTENSIONS: [&str; 25] = [
    "db",
    "sqlite",
    "sqlite3",
    "db-wal",
    "db-shm",
    "sqlite-wal",
    "sqlite-shm",
    "onnx",
    "tflite",
    "gguf",
    "safetensors",
    "apk",
    "aab",
    "so",
    "node",
    "dll",
    "exe",
    "pdb",
    "lib",
    "rlib",
    "zip",
    "7z",
    "tar",
    "gz",
    "bin",
];
/// Ab dieser Größe wird jede Datei gelöscht.
const LARGE_FILE_BYTES: u64 = 50 * 1024 * 1024;

/// Arbeitet ausschließlich in `<Workspace>\.scratchpad`. Ein Fehler an einem Eintrag geht ins
/// Protokoll, der Durchlauf geht weiter.
pub fn trim_scratchpad(workspace: &Path) -> TrimStats {
    let mut stats = TrimStats::default();
    let root = workspace.join(WORKSPACE_FOLDER);
    // Auch der Ordner selbst darf keine Verknüpfung sein: dahinter läge Fremdes.
    match fs::symlink_metadata(&root) {
        Ok(metadata) if !is_link(&metadata) && metadata.is_dir() => trim_folder(&root, &mut stats),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => report(&root, &error),
    }
    stats
}

fn trim_folder(folder: &Path, stats: &mut TrimStats) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => return report(folder, &error),
    };
    for entry in entries {
        match entry {
            Ok(entry) => trim_entry(&entry.path(), stats),
            Err(error) => report(folder, &error),
        }
    }
}

fn trim_entry(path: &Path, stats: &mut TrimStats) {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => return report(path, &error),
    };
    // Vor jeder anderen Regel: das Ziel einer Verknüpfung gehört nicht zum Scratchpad.
    if is_link(&metadata) {
        return;
    }
    if metadata.is_dir() {
        if is_removed_dir(path) {
            remove_folder(path, stats);
        } else {
            trim_folder(path, stats);
        }
    } else if metadata.len() >= LARGE_FILE_BYTES || has_removed_extension(path) {
        match fs::remove_file(path) {
            Ok(()) => {
                stats.files += 1;
                stats.bytes += metadata.len();
            }
            Err(error) => report(path, &error),
        }
    }
}

/// Löscht den ganzen Ordner. `remove_dir_all` folgt dabei keiner Verknüpfung. Bleibt ein Rest
/// (gesperrte Datei), zählt nur, was wirklich weg ist.
fn remove_folder(path: &Path, stats: &mut TrimStats) {
    let before = measure(path);
    let remaining = match fs::remove_dir_all(path) {
        Ok(()) => TrimStats::default(),
        Err(error) => {
            report(path, &error);
            measure(path)
        }
    };
    stats.files += before.files.saturating_sub(remaining.files);
    stats.bytes += before.bytes.saturating_sub(remaining.bytes);
}

/// Dateien und Bytes unter `folder`, ohne Verknüpfungen. Nicht Lesbares zählt nicht mit.
fn measure(folder: &Path) -> TrimStats {
    let mut total = TrimStats::default();
    let Ok(entries) = fs::read_dir(folder) else {
        return total;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if is_link(&metadata) {
            continue;
        }
        if metadata.is_dir() {
            let inner = measure(&path);
            total.files += inner.files;
            total.bytes += inner.bytes;
        } else {
            total.files += 1;
            total.bytes += metadata.len();
        }
    }
    total
}

/// Symlink oder Junction; unter Windows zählt jeder Reparse Point.
pub(super) fn is_link(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    metadata.file_type().is_symlink()
}

fn is_removed_dir(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        REMOVED_DIRS
            .iter()
            .any(|removed: &&str| name.eq_ignore_ascii_case(removed))
    })
}

fn has_removed_extension(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        REMOVED_EXTENSIONS
            .iter()
            .any(|removed: &&str| extension.eq_ignore_ascii_case(removed))
    })
}

fn report(path: &Path, error: &io::Error) {
    eprintln!("Nicht ausgedünnt: {}: {error}", path.display());
}
