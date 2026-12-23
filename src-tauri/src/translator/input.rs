//! Die Eingabe eines Turns: zerlegt `message.content` der `user`-Zeile in Text, Bilder und
//! Dokumente und löst `/name`-Aufrufe von Skills und Befehlen zu Text auf. Welche Einträge ein
//! Agent daraus bekommt, legt sein Übersetzer fest.
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::skills;
use crate::skills::model::SkillInfo;
use crate::standalone::invocation;

const TEXT_BLOCK: &str = "text";
const IMAGE_BLOCK: &str = "image";
const DOCUMENT_BLOCK: &str = "document";

/// Der Inhalt eines Anhangs, `data` in Base64.
pub struct Attachment {
    pub media_type: String,
    pub data: String,
}

pub enum Part {
    Text(String),
    Image(Attachment),
    /// `None`, wenn der Block keinen Inhalt trägt.
    Document(Option<Attachment>),
}

/// Die Teile der Nachricht in ihrer Reihenfolge. Ist der erste Text ein `/name …`, tritt an seine
/// Stelle der gerenderte Text des Skills bzw. Befehls samt Argumenten. Leere Textblöcke und Bilder
/// ohne Inhalt entfallen.
pub fn parts(content: &Value, home: &Path, roots: &[(String, PathBuf)]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    let mut is_first_text = true;
    for block in blocks_of(content) {
        match block.get("type").and_then(Value::as_str) {
            Some(TEXT_BLOCK) => {
                let text = block
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let rendered = is_first_text
                    .then(|| rendered_invocation(text, home, roots))
                    .flatten();
                is_first_text = false;
                match rendered {
                    Some(rendered) => parts.push(Part::Text(rendered)),
                    None if !text.trim().is_empty() => parts.push(Part::Text(text.to_owned())),
                    None => {}
                }
            }
            Some(IMAGE_BLOCK) => parts.extend(attachment(&block).map(Part::Image)),
            Some(DOCUMENT_BLOCK) => parts.push(Part::Document(attachment(&block))),
            _ => {}
        }
    }
    parts
}

/// Der Text des ersten Textblocks; an ihm erkennt ein Übersetzer seine Befehle.
pub fn first_text(content: &Value) -> Option<String> {
    blocks_of(content)
        .iter()
        .find(|block: &&Value| block.get("type").and_then(Value::as_str) == Some(TEXT_BLOCK))?
        .get("text")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// Der Rest nach `name`, wenn der Text genau mit dem Befehl beginnt: danach Ende oder Leerraum.
pub fn after_command<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(name)?;
    if rest.is_empty() || rest.starts_with(char::is_whitespace) {
        return Some(rest);
    }
    None
}

/// Die Blöcke der Nachricht; eine einfache Zeichenkette gilt als ein Textblock.
fn blocks_of(content: &Value) -> Vec<Value> {
    match content {
        Value::String(text) => vec![json!({ "type": TEXT_BLOCK, "text": text })],
        Value::Array(blocks) => blocks.clone(),
        _ => Vec::new(),
    }
}

fn attachment(block: &Value) -> Option<Attachment> {
    let source = block.get("source")?;
    Some(Attachment {
        media_type: source.get("media_type").and_then(Value::as_str)?.to_owned(),
        data: source.get("data").and_then(Value::as_str)?.to_owned(),
    })
}

/// `None`, wenn der Text kein bekannter Aufruf ist oder seine Datei sich nicht laden lässt.
fn rendered_invocation(text: &str, home: &Path, roots: &[(String, PathBuf)]) -> Option<String> {
    if !text.trim_start().starts_with('/') {
        return None;
    }
    let known: Vec<SkillInfo> = skills::collect(home, roots);
    let invoked = skills::match_invocation(text, &known)?;
    let (kind, file) = skills::find_file(home, roots, &invoked.name)?;
    let args = text
        .trim_start()
        .strip_prefix('/')
        .and_then(|invocation: &str| invocation.strip_prefix(invoked.name.as_str()))
        .unwrap_or_default();
    match invocation::render(kind, &file, args) {
        Ok(rendered) => Some(rendered),
        Err(error) => {
            eprintln!("{} nicht geladen: {error}", invoked.name);
            None
        }
    }
}
