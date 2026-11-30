//! Output-Styles: der, den der Benutzer in den Einstellungen gewählt hat (`outputStyle`), oder
//! einer, den der Aufrufer beim Namen nennt.
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::settings;
use crate::skills::frontmatter;

const STYLE_KEY: &str = "outputStyle";
const STYLES_DIR: &str = "output-styles";
const STYLE_EXTENSION: &str = "md";
const DEFAULT_STYLE: &str = "default";

/// Name und Inhalt (ohne Kopfdaten). Den Namen nennt die zuletzt gelesene Einstellungsdatei mit
/// dem Schlüssel; die Datei liegt zuerst im Arbeitsordner, dann beim Benutzer. `default` oder eine
/// fehlende Datei ergeben nichts.
pub fn load(home: &Path, cwd: &Path, add_dirs: &[PathBuf]) -> Option<(String, String)> {
    let name = settings::files(home, cwd, add_dirs)
        .iter()
        .filter_map(|file: &PathBuf| settings::read(file))
        .filter_map(|content: Value| content.get(STYLE_KEY)?.as_str().map(str::to_owned))
        .next_back()?;
    read_style(&[cwd, home], &name)
}

/// Wie `load`, aber für den genannten Stil des Benutzers statt für den aus den Einstellungen.
pub fn load_named(home: &Path, name: &str) -> Option<(String, String)> {
    read_style(&[home], name)
}

/// Der Stil `name` aus dem ersten Ordner, der ihn hat.
fn read_style(roots: &[&Path], name: &str) -> Option<(String, String)> {
    if name == DEFAULT_STYLE || !is_plain_name(name) {
        return None;
    }
    let file_name = format!("{name}.{STYLE_EXTENSION}");
    roots
        .iter()
        .map(|root: &&Path| {
            root.join(settings::CLAUDE_DIR)
                .join(STYLES_DIR)
                .join(&file_name)
        })
        .find_map(|file: PathBuf| fs::read_to_string(file).ok())
        .map(|text: String| {
            let (_, body) = frontmatter::parse(&text);
            (name.to_owned(), body.trim().to_owned())
        })
}

/// Der Name wird Teil eines Dateipfads — nichts, womit er aus dem Ordner herausläuft.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', ':', '\0'])
}
