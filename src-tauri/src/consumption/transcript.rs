//! Liest das Transkript der Claude-Kommandozeile (`<Ordner>/<Session-ID>.jsonl`) in Aufrufe und
//! Blöcke. Ein Block ist ein Stück Kontext, das Kosten verursacht: Systemprompt, Anhang,
//! Werkzeug-Aufruf, Werkzeug-Ergebnis, Nachricht.
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use chrono::DateTime;
use regex::Regex;
use serde_json::Value;

use super::classify::{
    self, Classification, THEME_BASE, THEME_RULES, THEME_SHOTS, THEME_SUMMARY, THEME_SYSTEM,
    THEME_TALK, THEME_THINK, classify_tool, file_name, json_chars, text_of, truncate_chars,
};
use super::model::Compaction;
use super::weights::Usage;

const SYNTHETIC_MODEL: &str = "<synthetic>";
const SUMMARY_PREFIX: &str = "This session is being continued";
const NAME_PREVIEW_CHARS: usize = 60;
const SYSTEM_PREVIEW_CHARS: usize = 80;

static SKILL_BASE_DIRECTORY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Base directory for this skill: (\S+)").expect("gültiger regulärer Ausdruck")
});

/// Wer den Block erzeugt hat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Ausgabe des Aufrufs mit diesem Index (Text, Denken, Werkzeug-Aufruf).
    Output(usize),
    /// Ergebnis eines Werkzeugs: zählt nicht als eigener Aufruf.
    Result,
    Other,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub theme: String,
    pub sub: String,
    pub label: String,
    pub detail: String,
    pub chars: usize,
    pub is_image: bool,
    /// Steht schon vor dem ersten Aufruf im Fenster und überlebt jede Zusammenfassung.
    pub is_base: bool,
    pub origin: Origin,
    pub at_call: usize,
    pub epoch: usize,
    pub tokens: f64,
    pub write_units: f64,
    pub read_units: f64,
    pub output_units: f64,
}

impl Block {
    fn new(
        theme: &str,
        sub: impl Into<String>,
        label: impl Into<String>,
        detail: impl Into<String>,
        chars: usize,
    ) -> Block {
        Block {
            theme: theme.to_string(),
            sub: sub.into(),
            label: label.into(),
            detail: detail.into(),
            chars,
            is_image: false,
            is_base: false,
            origin: Origin::Other,
            at_call: 0,
            epoch: 0,
            tokens: 0.0,
            write_units: 0.0,
            read_units: 0.0,
            output_units: 0.0,
        }
    }

    fn classified(classification: Classification, chars: usize) -> Block {
        Block {
            theme: classification.theme,
            sub: classification.sub,
            label: classification.label,
            detail: classification.detail,
            ..Block::new("", "", "", "", chars)
        }
    }

    fn base(mut self, is_base: bool) -> Block {
        self.is_base = is_base;
        self
    }

    fn image(mut self) -> Block {
        self.is_image = true;
        self
    }

    fn origin(mut self, origin: Origin) -> Block {
        self.origin = origin;
        self
    }

    /// Kosten des Blocks in Gewichts-Einheiten: Schreiben, Lesen und eigene Ausgabe.
    pub fn units(&self) -> f64 {
        self.write_units + self.read_units + self.output_units
    }
}

/// Ein API-Aufruf: mehrere Zeilen derselben `message.id` sind einer.
#[derive(Debug, Clone)]
pub struct Call {
    pub index: usize,
    pub model: String,
    pub usage: Usage,
    pub context: f64,
    pub epoch: usize,
    pub gap_minutes: Option<f64>,
    /// Zeitpunkt des Aufrufs, Millisekunden seit 1970; 0 ohne Zeitstempel.
    pub at: f64,
}

#[derive(Debug, Default)]
pub struct Parsed {
    pub calls: Vec<Call>,
    pub blocks: Vec<Block>,
    /// Dollar je Gewichts-Token je Modell aus dem letzten `cost-state`.
    pub factors: HashMap<String, f64>,
    pub compactions: Vec<Compaction>,
    pub first_at: Option<f64>,
}

/// Liest die Datei zeilenweise; unlesbare Zeilen werden übersprungen.
pub fn parse(path: &Path) -> io::Result<Parsed> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut parser = Parser::default();
    let mut line: Vec<u8> = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if let Ok(entry) = serde_json::from_slice::<Value>(&line) {
            parser.handle_entry(&entry);
        }
    }
    Ok(parser.finish())
}

#[derive(Default)]
struct Parser {
    calls: Vec<Call>,
    blocks: Vec<Block>,
    /// Blöcke, die zum nächsten Aufruf gehören.
    pending: Vec<Block>,
    tool_uses: HashMap<String, (String, Value)>,
    by_message_id: HashMap<String, usize>,
    epoch: usize,
    shape_done: bool,
    factors: HashMap<String, f64>,
    compactions: Vec<Compaction>,
    last_at: Option<f64>,
    first_at: Option<f64>,
}

impl Parser {
    fn finish(self) -> Parsed {
        Parsed {
            calls: self.calls,
            blocks: self.blocks,
            factors: self.factors,
            compactions: self.compactions,
            first_at: self.first_at,
        }
    }

    fn handle_entry(&mut self, entry: &Value) {
        let timestamp = entry
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(parse_millis);
        if self.first_at.is_none() {
            self.first_at = timestamp;
        }
        let kind = entry.get("type").and_then(Value::as_str).unwrap_or("");
        match kind {
            "api-request-shape" => self.handle_shape(entry),
            "cost-state" => self.handle_cost_state(entry),
            "system" => self.handle_system(entry),
            "attachment" => self.handle_attachment(entry),
            "assistant" => self.handle_assistant(entry, timestamp),
            "user" => self.handle_user(entry),
            _ => {}
        }
    }

    fn handle_shape(&mut self, entry: &Value) {
        if self.shape_done {
            return;
        }
        self.shape_done = true;
        let Some(shape) = entry.get("shape") else {
            return;
        };
        for (position, part) in array_of(shape, "system").iter().enumerate() {
            let text = text_of(part.get("text"));
            self.pending.push(
                Block::new(
                    THEME_BASE,
                    "Systemprompt",
                    format!("Teil {}", position + 1),
                    truncate_chars(&text, SYSTEM_PREVIEW_CHARS),
                    text.chars().count(),
                )
                .base(true),
            );
        }
        for tool in array_of(shape, "tools") {
            let name = tool.get("name").and_then(Value::as_str).unwrap_or("?");
            let size = json_chars(tool);
            let block = if name.starts_with("mcp__") {
                let parts: Vec<&str> = name.split("__").collect();
                let label = format!(
                    "{} · {}",
                    parts.get(1).unwrap_or(&""),
                    parts.get(2).unwrap_or(&name)
                );
                Block::new(THEME_BASE, "MCP-Werkzeuge", label, name, size)
            } else {
                Block::new(THEME_BASE, "Systemwerkzeuge", name, "", size)
            };
            self.pending.push(block.base(true));
        }
    }

    /// Der Stand gilt für den ganzen Prozess und wächst mit jeder Fortsetzung: der letzte gewinnt,
    /// nie addieren.
    fn handle_cost_state(&mut self, entry: &Value) {
        let Some(usage_by_model) = entry.get("modelUsage").and_then(Value::as_object) else {
            return;
        };
        for (model, usage) in usage_by_model {
            let counted = Usage {
                input: number(usage, "inputTokens"),
                write_1h: number(usage, "cacheCreationEphemeral1hInputTokens"),
                write_5m: number(usage, "cacheCreationEphemeral5mInputTokens"),
                read: number(usage, "cacheReadInputTokens"),
                output: number(usage, "outputTokens"),
                thinking: 0.0,
            };
            let weighted = counted.weighted_units();
            let dollars = number(usage, "costUSD");
            if weighted > 0.0 && dollars != 0.0 {
                self.factors.insert(model.clone(), dollars / weighted);
            }
        }
    }

    fn handle_system(&mut self, entry: &Value) {
        if entry.get("subtype").and_then(Value::as_str) != Some("compact_boundary") {
            return;
        }
        let metadata = entry
            .get("compactMetadata")
            .or_else(|| entry.get("compact_metadata"));
        let pre_tokens = metadata
            .and_then(|value: &Value| value.get("preTokens").or_else(|| value.get("pre_tokens")))
            .and_then(Value::as_u64);
        let trigger = metadata
            .and_then(|value: &Value| value.get("trigger"))
            .and_then(Value::as_str)
            .map(str::to_string);
        self.compactions.push(Compaction {
            at_call: to_u32(self.calls.len()),
            pre_tokens: pre_tokens.map(|tokens: u64| u32::try_from(tokens).unwrap_or(u32::MAX)),
            trigger,
        });
        self.epoch += 1;
        // Nach der Zusammenfassung zählt nur noch die Grundlast als mitgeschleppt.
        self.pending.retain(|block: &Block| block.is_base);
    }

    fn handle_attachment(&mut self, entry: &Value) {
        let Some(attachment) = entry.get("attachment") else {
            return;
        };
        let kind = attachment
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("?");
        let before_first_call = self.calls.is_empty();
        match kind {
            "instructions" | "nested_memory" => {
                let files = attachment
                    .get("files")
                    .and_then(Value::as_array)
                    .filter(|files: &&Vec<Value>| !files.is_empty());
                let single = [attachment.clone()];
                for file in files.map_or(&single[..], Vec::as_slice) {
                    let path = text_or(file.get("path"), "?");
                    let chars = text_of(file.get("content")).chars().count();
                    let (theme, sub) = if before_first_call {
                        (THEME_BASE, "Anweisungen")
                    } else {
                        (THEME_RULES, "Anweisungen nachgeladen")
                    };
                    self.pending.push(
                        Block::new(theme, sub, file_name(&path), path, chars)
                            .base(before_first_call),
                    );
                }
            }
            "mcp_instructions_delta" => {
                let names = array_of(attachment, "addedNames");
                let blocks = array_of(attachment, "addedBlocks");
                let theme = if before_first_call {
                    THEME_BASE
                } else {
                    THEME_SYSTEM
                };
                for (name, block) in names.iter().zip(blocks.iter()) {
                    let chars = text_of(Some(block)).chars().count();
                    self.pending.push(
                        Block::new(theme, "MCP-Anweisungen", text_of(Some(name)), "", chars)
                            .base(before_first_call),
                    );
                }
            }
            _ => {
                let (theme, sub) = if before_first_call {
                    (THEME_BASE, classify::base_attachment_sub(kind).to_string())
                } else {
                    (THEME_SYSTEM, classify::system_attachment_sub(kind))
                };
                self.pending.push(
                    Block::new(theme, sub, kind, "", json_chars(attachment))
                        .base(before_first_call),
                );
            }
        }
    }

    fn handle_assistant(&mut self, entry: &Value, timestamp: Option<f64>) {
        let message = entry.get("message").unwrap_or(&Value::Null);
        // Fehler- oder Abbruchmeldung der Kommandozeile, kein Aufruf an die API; ohne diese Regel
        // entsteht ein Sprung von 0 auf den vollen Kontext.
        if message.get("model").and_then(Value::as_str) == Some(SYNTHETIC_MODEL) {
            return;
        }
        let usage = Usage::from_value(message.get("usage").unwrap_or(&Value::Null));
        let message_id = text_of(message.get("id"));
        if let Some(&index) = self.by_message_id.get(&message_id) {
            // Jede Zeile trägt die Nutzung des Aufrufs; die Ausgabe-Tokens wachsen von Zeile zu Zeile.
            let call = &mut self.calls[index];
            if usage.output > call.usage.output {
                call.usage.output = usage.output;
                call.usage.thinking = usage.thinking;
            }
        } else {
            self.start_call(message, &message_id, usage, timestamp);
        }
        self.last_at = timestamp.or(self.last_at);
        let call_index = self.by_message_id[&message_id];
        for part in array_of(message, "content") {
            if let Some(block) = self.output_block(part, call_index) {
                self.pending.push(block);
            }
        }
    }

    fn start_call(
        &mut self,
        message: &Value,
        message_id: &str,
        usage: Usage,
        timestamp: Option<f64>,
    ) {
        let index = self.calls.len();
        let gap_minutes = match (self.last_at, timestamp) {
            (Some(last), Some(now)) => Some((now - last) / 60_000.0),
            _ => None,
        };
        for mut block in std::mem::take(&mut self.pending) {
            block.at_call = index;
            block.epoch = self.epoch;
            self.blocks.push(block);
        }
        self.by_message_id.insert(message_id.to_string(), index);
        self.calls.push(Call {
            index,
            model: text_or(message.get("model"), "?"),
            context: usage.context(),
            usage,
            epoch: self.epoch,
            gap_minutes,
            at: timestamp.unwrap_or(0.0),
        });
    }

    fn output_block(&mut self, part: &Value, call_index: usize) -> Option<Block> {
        let block = match part.get("type").and_then(Value::as_str)? {
            "tool_use" => {
                let name = text_or(part.get("name"), "?");
                let input = part.get("input").cloned().unwrap_or(Value::Null);
                let size = json_chars(&input);
                let classification = classify_tool(&name, &input, false);
                self.tool_uses
                    .insert(text_of(part.get("id")), (name, input));
                Block::classified(classification, size)
            }
            "text" => {
                let text = text_of(part.get("text"));
                Block::new(
                    THEME_TALK,
                    "Antworttext",
                    truncate_chars(&text, NAME_PREVIEW_CHARS).replace('\n', " "),
                    "",
                    text.chars().count(),
                )
            }
            "thinking" => Block::new(
                THEME_THINK,
                classify::SUB_THINK,
                "Denken",
                "",
                text_of(part.get("thinking")).chars().count(),
            ),
            _ => return None,
        };
        Some(block.origin(Origin::Output(call_index)))
    }

    fn handle_user(&mut self, entry: &Value) {
        let content = entry
            .get("message")
            .and_then(|message: &Value| message.get("content"));
        match content {
            Some(Value::String(text)) => self.pending.push(user_text_block(text, true)),
            Some(Value::Array(parts)) => {
                for part in parts {
                    if let Some(block) = self.user_part_block(part) {
                        self.pending.push(block);
                    }
                }
            }
            _ => {}
        }
    }

    fn user_part_block(&self, part: &Value) -> Option<Block> {
        match part.get("type").and_then(Value::as_str)? {
            "tool_result" => Some(self.tool_result_block(part)),
            "image" => Some(Block::new(THEME_SHOTS, "Bild im Auftrag", "Bild", "", 0).image()),
            "text" => Some(user_part_text_block(&text_of(part.get("text")))),
            _ => None,
        }
    }

    fn tool_result_block(&self, part: &Value) -> Block {
        let (name, input) = part
            .get("tool_use_id")
            .and_then(Value::as_str)
            .and_then(|id: &str| self.tool_uses.get(id))
            .map_or_else(
                || ("?".to_string(), Value::Null),
                |(name, input): &(String, Value)| (name.clone(), input.clone()),
            );
        let content = part.get("content");
        let parts = content.and_then(Value::as_array);
        let has_image = parts.is_some_and(|items: &Vec<Value>| {
            items
                .iter()
                .any(|item: &Value| item.get("type").and_then(Value::as_str) == Some("image"))
        });
        let chars = match parts {
            Some(items) => items
                .iter()
                .filter(|item: &&Value| item.get("type").and_then(Value::as_str) == Some("text"))
                .map(|item: &Value| text_of(item.get("text")).chars().count())
                .sum(),
            None => text_of(content).chars().count(),
        };
        let block = Block::classified(classify_tool(&name, &input, has_image), chars)
            .origin(Origin::Result);
        if has_image { block.image() } else { block }
    }
}

fn user_text_block(text: &str, is_message: bool) -> Block {
    let chars = text.chars().count();
    if text.starts_with(SUMMARY_PREFIX) {
        return Block::new(
            THEME_SUMMARY,
            "Text der Zusammenfassung",
            "Zusammenfassung",
            "",
            chars,
        );
    }
    if is_message && (text.contains("<command-name>") || text.contains("<local-command")) {
        return Block::new(
            THEME_TALK,
            "Befehle des Nutzers",
            truncate_chars(text, NAME_PREVIEW_CHARS),
            "",
            chars,
        );
    }
    Block::new(
        THEME_TALK,
        "Nachrichten des Nutzers",
        truncate_chars(text, NAME_PREVIEW_CHARS).replace('\n', " "),
        "",
        chars,
    )
}

/// Ein Textblock in einer Nachricht aus Blöcken: ein geladener Skill, eine Zusammenfassung oder Text.
fn user_part_text_block(text: &str) -> Block {
    if let Some(captures) = SKILL_BASE_DIRECTORY.captures(text) {
        let directory = captures[1].trim().to_string();
        return Block::new(
            THEME_RULES,
            format!("{}{}", classify::SUB_SKILL_PREFIX, file_name(&directory)),
            "SKILL.md",
            directory,
            text.chars().count(),
        );
    }
    user_text_block(text, false)
}

fn parse_millis(timestamp: &str) -> Option<f64> {
    DateTime::parse_from_rfc3339(timestamp)
        .ok()
        .map(|moment: DateTime<chrono::FixedOffset>| moment.timestamp_millis() as f64)
}

fn array_of<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn number(value: &Value, key: &str) -> f64 {
    value.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn text_or(value: Option<&Value>, default: &str) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        _ => default.to_string(),
    }
}

fn to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
