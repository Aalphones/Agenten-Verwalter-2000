use std::env;
use std::path::PathBuf;

use crate::filesystem::{is_plain_id, remove_path};

const PATH_OVERRIDE_VAR: &str = "VERWALTER_CLAUDE_PATH";
const CONFIG_DIR_VAR: &str = "CLAUDE_CONFIG_DIR";
const TRANSCRIPT_EXTENSION: &str = "jsonl";
#[cfg(windows)]
const EXE_NAME: &str = "claude.exe";
#[cfg(not(windows))]
const EXE_NAME: &str = "claude";

/// Sucht die Claude-Kommandozeile in der Reihenfolge aus ADR 003; die erste existierende Datei gewinnt.
pub fn find_claude() -> Option<PathBuf> {
    candidates()
        .into_iter()
        .find(|path: &PathBuf| path.is_file())
}

fn candidates() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    if let Some(explicit) = env::var_os(PATH_OVERRIDE_VAR) {
        paths.push(PathBuf::from(explicit));
    }
    paths.extend(install_locations());
    if let Some(search_path) = env::var_os("PATH") {
        paths.extend(env::split_paths(&search_path).map(|dir: PathBuf| dir.join(EXE_NAME)));
    }
    paths
}

#[cfg(windows)]
fn install_locations() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    if let Some(app_data) = env::var_os("APPDATA") {
        paths.push(
            PathBuf::from(app_data)
                .join("npm")
                .join("node_modules")
                .join("@anthropic-ai")
                .join("claude-code")
                .join("bin")
                .join(EXE_NAME),
        );
    }
    if let Some(profile) = env::var_os("USERPROFILE") {
        paths.push(
            PathBuf::from(profile)
                .join(".local")
                .join("bin")
                .join(EXE_NAME),
        );
    }
    paths
}

/// Feste Orte vor dem `PATH`: unter macOS erbt ein aus Finder oder Dock gestartetes Programm
/// nicht den `PATH` der Shell, sondern nur `/usr/bin:/bin:/usr/sbin:/sbin`.
#[cfg(not(windows))]
fn install_locations() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    if let Some(home) = env::var_os("HOME") {
        paths.push(
            PathBuf::from(home)
                .join(".local")
                .join("bin")
                .join(EXE_NAME),
        );
    }
    paths.push(PathBuf::from("/opt/homebrew/bin").join(EXE_NAME));
    paths.push(PathBuf::from("/usr/local/bin").join(EXE_NAME));
    paths
}

/// Ob die Claude-Kommandozeile ein Transkript dieser Session hat: `<Basis>\projects\<Ordner>\<id>.jsonl`,
/// Basis `CLAUDE_CONFIG_DIR` oder `<Benutzerordner>\.claude`. Ist `projects` nicht lesbar, gilt die
/// Session als bekannt — dann setzt der Start sie wie bisher fort.
pub fn has_transcript(session_id: &str) -> bool {
    let Some(base) = config_dir() else {
        return true;
    };
    let Ok(entries) = std::fs::read_dir(base.join("projects")) else {
        return true;
    };
    let file_name = format!("{session_id}.{TRANSCRIPT_EXTENSION}");
    entries
        .filter_map(Result::ok)
        .any(|entry: std::fs::DirEntry| entry.path().join(&file_name).is_file())
}

/// Was die Kommandozeile unter `<Basis>\projects` zu dieser Session abgelegt hat: je Projektordner
/// die Datei `<id>.jsonl` und der Ordner `<id>`, nur Vorhandenes. Eine ID, die kein einzelner
/// Pfadteil ist, ergibt nichts.
pub fn transcript_paths(session_id: &str) -> Vec<PathBuf> {
    if !is_plain_id(session_id) {
        return Vec::new();
    }
    let Some(base) = config_dir() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(base.join("projects")) else {
        return Vec::new();
    };
    let file_name = format!("{session_id}.{TRANSCRIPT_EXTENSION}");
    entries
        .filter_map(Result::ok)
        .flat_map(|entry: std::fs::DirEntry| {
            let folder = entry.path();
            [folder.join(&file_name), folder.join(session_id)]
        })
        .filter(|path: &PathBuf| std::fs::symlink_metadata(path).is_ok())
        .collect()
}

/// Löscht `transcript_paths` und danach jeden dadurch leer gewordenen Projektordner. Ein Ordner mit
/// anderem Inhalt (etwa `memory`) bleibt.
pub fn remove_transcript(session_id: &str) {
    for path in transcript_paths(session_id) {
        remove_path(&path);
        if let Some(folder) = path.parent() {
            // `remove_dir` scheitert an einem nicht leeren Ordner — genau das soll er.
            let _ = std::fs::remove_dir(folder);
        }
    }
}

/// Liegt der schlanke Ausgabestil `station` im Konfigurationsordner? Die Datei ist der Schalter.
pub fn station_style_installed() -> bool {
    config_dir().is_some_and(|dir: PathBuf| dir.join("output-styles").join("station.md").is_file())
}

pub(crate) fn config_dir() -> Option<PathBuf> {
    if let Some(explicit) = env::var_os(CONFIG_DIR_VAR) {
        return Some(PathBuf::from(explicit));
    }
    let home = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(".claude"))
}
