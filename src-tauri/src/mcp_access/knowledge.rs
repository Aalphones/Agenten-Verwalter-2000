//! Liest bei Bedarf Topics, die der Benutzer in seiner globalen CLAUDE.md nennt.
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use serde_json::json;
use tauri::AppHandle;

use super::tools::{ToolCall, ToolResult, ToolSet, ToolSpec};
use crate::filesystem::workspace::home_dir;

const TOOL: &str = "knowledge_topic";
const TOPICS: &str = "knowledge/topics/";
const MAX_BYTES: u64 = 32 * 1024;

pub struct KnowledgeTopics;

impl ToolSet for KnowledgeTopics {
    fn tools(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: TOOL,
            description: "Liest ein in der globalen CLAUDE.md benanntes Wissens-Topic.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "file": { "type": "string", "description": "Dateiname aus knowledge/topics, mit .md." },
                },
                "required": ["file"],
                "additionalProperties": false,
            }),
        }]
    }

    fn offered(&self, app: &AppHandle) -> bool {
        home_dir(app).is_ok_and(|home| home.join(".claude/CLAUDE.md").is_file())
    }

    fn call(&self, call: &ToolCall) -> ToolResult {
        let Some(file) = call
            .arguments
            .get("file")
            .and_then(serde_json::Value::as_str)
        else {
            return ToolResult::Err("Dateiname fehlt.".to_owned());
        };
        let result = home_dir(call.app)
            .map_err(|error| error.to_string())
            .and_then(|home| read_topic(&home.join(".claude"), file));
        match result {
            Ok(text) => ToolResult::Ok {
                text,
                structured: None,
            },
            Err(error) => ToolResult::Err(error),
        }
    }
}

fn read_topic(claude: &Path, file: &str) -> Result<String, String> {
    let allowed = |character: char| character.is_ascii_alphanumeric() || character == '-';
    let Some(stem) = file.strip_suffix(".md") else {
        return Err("Erwartet wird ein Topic-Dateiname mit .md.".to_owned());
    };
    if stem.is_empty() || !stem.chars().all(allowed) {
        return Err("Erwartet wird ein Topic-Dateiname ohne Ordner.".to_owned());
    }

    let rules = fs::read_to_string(claude.join("CLAUDE.md"))
        .map_err(|_| "Globale CLAUDE.md nicht lesbar.".to_owned())?;
    let reference = format!("{TOPICS}{file}");
    let referenced = rules
        .split(|character: char| !allowed(character) && !matches!(character, '.' | '/' | '_'))
        .any(|token| {
            let token = token.trim_end_matches('.');
            token == reference
                || token.strip_prefix("./") == Some(reference.as_str())
                || token.strip_prefix("/.claude/") == Some(reference.as_str())
        });
    if !referenced {
        return Err("Dieses Topic steht nicht in der globalen CLAUDE.md.".to_owned());
    }

    // Der Topic-Ordner darf eine Junction sein. Eine Datei darin darf nicht weiterleiten.
    let unavailable = || "Wissens-Topic nicht lesbar.".to_owned();
    let folder = fs::canonicalize(claude.join(TOPICS)).map_err(|_| unavailable())?;
    let path = folder.join(file);
    if fs::canonicalize(&path).map_err(|_| unavailable())? != path || !path.is_file() {
        return Err(unavailable());
    }
    let mut text = String::new();
    File::open(path)
        .and_then(|source| source.take(MAX_BYTES + 1).read_to_string(&mut text))
        .map_err(|_| unavailable())?;
    if text.len() as u64 > MAX_BYTES {
        return Err("Wissens-Topic überschreitet 32 KiB.".to_owned());
    }
    Ok(text)
}
