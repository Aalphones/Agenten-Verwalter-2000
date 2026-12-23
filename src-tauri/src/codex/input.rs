//! Die Eingabe eines Turns in der Schreibweise von `turn/start` und die Befehle, die der
//! Übersetzer selbst umsetzt.
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::translator::input::{self, Attachment, Part};

/// Codex nimmt nur Bilder an; die PDF-Blöcke des Verwalters würden sonst stumm verschwinden.
const DOCUMENT_NOTE: &str = "[PDF-Anhang nicht übertragen: Codex nimmt nur Bilder an.]";

/// Befehle, die der Übersetzer selbst umsetzt, statt sie als Text an das Modell zu schicken.
const COMPACT_COMMAND: &str = "/compact";
const REVIEW_COMMAND: &str = "/codex-review";

/// Ein Befehl des Übersetzers aus dem ersten Text einer Nachricht.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Compact,
    /// Der Text nach `/codex-review`, leer ohne Zusatz.
    Review(String),
}

/// Erkennt `/compact` und `/codex-review` im ersten Textblock; alles andere (auch `/compactx`) ist
/// keiner und geht den üblichen Weg.
pub fn command(content: &Value) -> Option<Command> {
    let text = input::first_text(content)?;
    let first_text = text.trim_start();
    if input::after_command(first_text, COMPACT_COMMAND).is_some() {
        return Some(Command::Compact);
    }
    input::after_command(first_text, REVIEW_COMMAND)
        .map(|rest: &str| Command::Review(rest.trim().to_owned()))
}

/// Die Anweisung für `review/start`: Codex prüft per `target: custom`, weil der Arbeitsordner der
/// Session kein Git-Repository ist; die Repository-Ordner nennt die Anweisung selbst.
pub fn review_instructions(add_dirs: &[PathBuf], extra: &str) -> String {
    let folders: Vec<String> = add_dirs
        .iter()
        .map(|folder: &PathBuf| format!("- {}", folder.display()))
        .collect();
    let mut text = format!(
        "Prüfe die noch nicht committeten Änderungen (git status, git diff, neue Dateien) in diesen Ordnern:\n{}\nNenne Fehler, Risiken und Verbesserungen jeweils mit Datei und Zeile. Ändere nichts.",
        folders.join("\n")
    );
    if !extra.is_empty() {
        text.push_str("\n\nZusätzlich: ");
        text.push_str(extra);
    }
    text
}

/// Einträge für `turn/start`. Ein `/name …` steht darin als gerenderter Text: einen
/// `skill`-Eintrag schickt der Übersetzer nicht, Codex nimmt ihn nur aus seinem eigenen Katalog an
/// und verwirft jeden anderen Pfad ohne Meldung.
pub fn user_input(content: &Value, home: &Path, roots: &[(String, PathBuf)]) -> Vec<Value> {
    input::parts(content, home, roots)
        .into_iter()
        .map(entry)
        .collect()
}

fn entry(part: Part) -> Value {
    match part {
        Part::Text(text) => text_entry(&text),
        Part::Image(Attachment { media_type, data }) => {
            json!({ "type": "image", "url": format!("data:{media_type};base64,{data}") })
        }
        Part::Document(_) => text_entry(DOCUMENT_NOTE),
    }
}

fn text_entry(text: &str) -> Value {
    json!({ "type": "text", "text": text })
}
