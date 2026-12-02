//! Ordnet jeden Teil eines Transkripts einem Thema und einer Untergruppe zu. Die Themen heißen
//! überall gleich (Oberfläche, MCP-Werkzeuge, Retro-Dateien), deshalb stehen die Namen nur hier.
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

pub const THEME_BASE: &str = "Grundlast";
pub const THEME_RULES: &str = "Anweisungen & Skills";
pub const THEME_MANAGER: &str = "Manager";
pub const THEME_REPORT: &str = "Review-Bericht";
pub const THEME_SHOTS: &str = "Screenshots & Bilder";
pub const THEME_READ: &str = "Code lesen & suchen";
pub const THEME_WRITE: &str = "Dateien schreiben";
pub const THEME_COMMANDS: &str = "Befehle";
pub const THEME_AGENTS: &str = "Unteragenten";
pub const THEME_IMPLEMENTATION: &str = "Umsetzung & Stationen";
pub const THEME_VERWALTER: &str = "Verwalter";
pub const THEME_OWN_RUNS: &str = "Läufe des Verwalters";
pub const THEME_WEB: &str = "Web";
pub const THEME_TALK: &str = "Gespräch";
pub const THEME_THINK: &str = "Denken";
pub const THEME_SYSTEM: &str = "Hinweise des Systems";
pub const THEME_REWRITE: &str = "Cache neu geschrieben";
pub const THEME_SUMMARY: &str = "Zusammenfassung";
pub const THEME_OTHER_TOOLS: &str = "Sonstige Werkzeuge";
pub const THEME_UNASSIGNED: &str = "Nicht zugeordnet";

pub const SUB_THINK: &str = "Denken";
pub const SUB_SKILL_PREFIX: &str = "Skill ";
pub const SUB_SEARCH: &str = "Suche";
pub const SUB_AGENT_OWN_CALLS: &str = "eigene Aufrufe";

const IMAGE_EXTENSIONS: [&str; 5] = [".png", ".jpg", ".jpeg", ".gif", ".webp"];
/// Werkzeuge des Managers, die nur lesen; alles andere ändert etwas.
const MANAGER_READ_PREFIXES: [&str; 7] = [
    "get_",
    "list_",
    "search",
    "read_",
    "my_",
    "check_",
    "aggregate_",
];
const REFERENCE_KEYS: [&str; 10] = [
    "ref",
    "item",
    "work_item",
    "id",
    "page",
    "title",
    "project",
    "query",
    "name",
    "skill",
];

static GIT_COMMAND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(^|[;&|\s])git\s").expect("gültiger regulärer Ausdruck"));
static CHECK_COMMAND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"check\.ps1|pnpm (check|test|lint)|cargo (test|clippy|check|build)|pytest|gradle|npm (run )?test|vitest",
    )
    .expect("gültiger regulärer Ausdruck")
});
static PROBE_COMMAND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"probe|\.py\b|python").expect("gültiger regulärer Ausdruck"));
static SKILL_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\\/]skills[\\/]([^\\/]+)[\\/]").expect("gültiger regulärer Ausdruck")
});

/// Thema, Untergruppe, Beschriftung und Einzelheit eines Blocks.
#[derive(Debug, Clone)]
pub struct Classification {
    pub theme: String,
    pub sub: String,
    pub label: String,
    pub detail: String,
}

impl Classification {
    fn new(
        theme: &str,
        sub: impl Into<String>,
        label: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Classification {
            theme: theme.to_string(),
            sub: sub.into(),
            label: label.into(),
            detail: detail.into(),
        }
    }
}

/// Letzter Pfadteil; ein Pfad aus nur Trennern bleibt unverändert.
pub fn file_name(path: &str) -> String {
    let trimmed = path.trim_end_matches(['\\', '/']);
    let last = trimmed.rsplit(['\\', '/']).next().unwrap_or("");
    if last.is_empty() {
        return path.to_string();
    }
    last.to_string()
}

pub fn is_rule_path(path: &str) -> bool {
    let lower = path.to_lowercase().replace('\\', "/");
    lower.contains("/.claude/")
        || lower.contains("/u104_agents/")
        || lower.ends_with("/agents.md")
        || lower.ends_with("/claude.md")
        || lower.contains("/docs/conventions/")
}

pub fn skill_of_path(path: &str) -> Option<String> {
    SKILL_PATH
        .captures(path)
        .and_then(|captures: regex::Captures| captures.get(1))
        .map(|name: regex::Match| name.as_str().to_string())
}

/// Wert wie Pythons `str()`: Text unverändert, alles andere als JSON, fehlend leer.
pub fn text_of(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
    }
}

fn is_present(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Number(number)) => number.as_f64().is_some_and(|float: f64| float != 0.0),
        Some(Value::Array(items)) => !items.is_empty(),
        Some(Value::Object(entries)) => !entries.is_empty(),
    }
}

pub fn truncate_chars(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

/// Länge in Zeichen der JSON-Fassung; Grundlage für die Verteilung nach Größe.
pub fn json_chars(value: &Value) -> usize {
    value.to_string().chars().count()
}

fn reference_of(input: &Value) -> String {
    for key in REFERENCE_KEYS {
        let value = input.get(key);
        if is_present(value) {
            return truncate_chars(&text_of(value), 40);
        }
    }
    String::new()
}

fn first_present(input: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key: &&str| {
        let value = input.get(*key);
        is_present(value).then(|| text_of(value))
    })
}

/// Thema eines Werkzeug-Aufrufs; Aufruf (Argumente) und Ergebnis bekommen dasselbe.
pub fn classify_tool(name: &str, input: &Value, has_image: bool) -> Classification {
    if name == "Read" {
        return classify_read(input, has_image);
    }
    if name.starts_with("mcp__") {
        return classify_mcp(name, input, has_image);
    }
    if has_image {
        return Classification::new(THEME_SHOTS, format!("Screenshot · {name}"), name, "");
    }
    match name {
        "Bash" | "PowerShell" => classify_command(input),
        "Grep" | "Glob" => Classification::new(
            THEME_READ,
            SUB_SEARCH,
            truncate_chars(&text_of(input.get("pattern")), 60),
            text_of(input.get("path")),
        ),
        "Agent" => Classification::new(
            THEME_AGENTS,
            "Auftrag und Ergebnis",
            input.get("description").map_or_else(
                || "Unteragent".to_string(),
                |value: &Value| text_of(Some(value)),
            ),
            text_of(input.get("subagent_type")),
        ),
        "Skill" => Classification::new(
            THEME_RULES,
            format!(
                "{SUB_SKILL_PREFIX}{}",
                input
                    .get("skill")
                    .map_or_else(|| "?".to_string(), |value: &Value| text_of(Some(value)))
            ),
            "Aufruf",
            "",
        ),
        "WebFetch" | "WebSearch" => Classification::new(
            THEME_WEB,
            name,
            truncate_chars(
                &first_present(input, &["url"]).unwrap_or_else(|| text_of(input.get("query"))),
                60,
            ),
            "",
        ),
        "Edit" | "Write" | "NotebookEdit" | "MultiEdit" => {
            let path = text_of(input.get("file_path"));
            Classification::new(THEME_WRITE, name, file_name(&path), path)
        }
        "AskUserQuestion" => Classification::new(THEME_TALK, "Rückfragen", "AskUserQuestion", ""),
        "ToolSearch" => Classification::new(THEME_SYSTEM, "Werkzeuge nachladen", name, ""),
        _ => Classification::new(
            THEME_OTHER_TOOLS,
            name,
            name,
            truncate_chars(&input.to_string(), 120),
        ),
    }
}

fn classify_read(input: &Value, has_image: bool) -> Classification {
    let path = text_of(input.get("file_path"));
    let lower = path.to_lowercase();
    if let Some(skill) = skill_of_path(&path) {
        return Classification::new(
            THEME_RULES,
            format!("{SUB_SKILL_PREFIX}{skill}"),
            file_name(&path),
            path,
        );
    }
    if has_image
        || IMAGE_EXTENSIONS
            .iter()
            .any(|extension: &&str| lower.ends_with(extension))
    {
        return Classification::new(THEME_SHOTS, "Bild gelesen", file_name(&path), path);
    }
    if is_rule_path(&path) {
        return Classification::new(
            THEME_RULES,
            "Anweisungen nachgelesen",
            file_name(&path),
            path,
        );
    }
    let sub = if lower.ends_with(".pdf") {
        "PDF gelesen"
    } else {
        "Datei gelesen"
    };
    Classification::new(THEME_READ, sub, file_name(&path), path)
}

fn classify_mcp(name: &str, input: &Value, has_image: bool) -> Classification {
    let parts: Vec<&str> = name.split("__").collect();
    let server = parts.get(1).copied().unwrap_or("");
    let tool = parts.get(2).copied().unwrap_or(name);
    if has_image {
        return Classification::new(THEME_SHOTS, format!("Screenshot · {server}"), tool, "");
    }
    let reference = reference_of(input);
    match server {
        "manager" => {
            if tool == "use_skill" || tool == "get_help" {
                let label = if reference.is_empty() {
                    tool.to_string()
                } else {
                    reference
                };
                return Classification::new(THEME_MANAGER, "Anleitungen (use_skill)", label, tool);
            }
            let reads = MANAGER_READ_PREFIXES
                .iter()
                .any(|prefix: &&str| tool.starts_with(prefix));
            if reads {
                return Classification::new(THEME_MANAGER, "Tickets & Wiki lesen", tool, reference);
            }
            Classification::new(
                THEME_MANAGER,
                "Pflegen (Kommentar, Zeit, Status)",
                tool,
                reference,
            )
        }
        "verwalter" => classify_verwalter(tool, reference),
        _ => Classification::new(&format!("MCP · {server}"), tool, tool, reference),
    }
}

fn classify_verwalter(tool: &str, reference: String) -> Classification {
    let report_sub = match tool {
        "report_note" => Some("Notizen"),
        "report_figure" => Some("Schaubilder"),
        "report_screen" => Some("Bildschirme"),
        _ => None,
    };
    if let Some(sub) = report_sub {
        return Classification::new(THEME_REPORT, sub, tool, "");
    }
    if tool.starts_with("implementation_") {
        return Classification::new(THEME_IMPLEMENTATION, tool, tool, "");
    }
    if tool.starts_with("vault_") {
        let label = if reference.is_empty() {
            tool.to_string()
        } else {
            reference
        };
        return Classification::new(THEME_RULES, "Bibliothek (vault)", label, tool);
    }
    Classification::new(THEME_VERWALTER, tool, tool, "")
}

fn classify_command(input: &Value) -> Classification {
    let command = text_of(input.get("command")).replace('\n', " ");
    let lower = command.to_lowercase();
    let sub = if GIT_COMMAND.is_match(&lower) {
        "Git"
    } else if CHECK_COMMAND.is_match(&lower) {
        "Prüfkette & Tests"
    } else if PROBE_COMMAND.is_match(&lower) {
        "Proben & Skripte"
    } else {
        "Sonstige Befehle"
    };
    let label =
        first_present(input, &["description"]).unwrap_or_else(|| truncate_chars(&command, 60));
    Classification::new(THEME_COMMANDS, sub, label, truncate_chars(&command, 200))
}

/// Untergruppe eines Anhangs vor dem ersten Aufruf (gehört zur Grundlast); alles Unbekannte ist „Sonstiges“.
pub fn base_attachment_sub(kind: &str) -> &'static str {
    match kind {
        "skill_listing" => "Skill-Liste",
        "deferred_tools_record" | "deferred_tools_delta" | "agent_listing_delta" => {
            "Werkzeug-Listen"
        }
        "output_style" | "output_style_instructions" => "Ausgabestil",
        "mcp_instructions_delta" => "MCP-Anweisungen",
        _ => "Sonstiges",
    }
}

/// Untergruppe eines Anhangs nach dem ersten Aufruf (Thema „Hinweise des Systems“); unbekannte
/// Anhänge heißen nach ihrem Typ.
pub fn system_attachment_sub(kind: &str) -> String {
    let known = match kind {
        "prompt_snapshot" => "Prompt-Schnappschuss",
        "environment" => "Umgebung",
        "hook_success" | "hook_additional_context" => "Hook-Ausgabe",
        "invoked_skills" => "Aufgerufene Skills",
        "edited_text_file" => "Datei geändert",
        "todo_reminder" => "Aufgaben-Erinnerung",
        "output_style" => "Erinnerung Ausgabestil",
        "mcp_instructions_delta" => "MCP-Anweisungen",
        _ => kind,
    };
    known.to_string()
}
