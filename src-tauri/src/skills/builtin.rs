//! Mitgelieferte Befehle der Betriebsart fürs `/`-Menü (ADR 034); Quelle für Claude ist
//! `system/init`, für Autark und Codex der Verwalter selbst.
use std::path::{Path, PathBuf};

use super::bundled;
use super::model::{SkillInfo, SkillKind, SkillOrigin};
use crate::db::{self, Database};
use crate::error::CommandError;
use crate::settings::model::OperatingMode;

const SETTINGS_KEY: &str = "claude_slash_commands";

/// Was der Verwalter in Autark selbst umsetzt.
const STANDALONE_COMMANDS: [&str; 1] = ["compact"];
/// Was der Verwalter in Codex selbst umsetzt.
const CODEX_COMMANDS: [&str; 2] = ["codex-review", "compact"];
const GEMINI_COMMANDS: [&str; 1] = ["compact"];

/// Namen aus der Liste der Kommandozeile, die das Menü nie zeigt.
const HIDDEN: [&str; 11] = [
    // Der Verwalter hat dafür eigene Einträge.
    "model",
    "effort",
    "mcp",
    "rename",
    "chrome",
    // Setzt den Kontext des Agenten zurück, der Verlauf im Verwalter bliebe stehen („Neue Session“).
    "clear",
    // Antwortet nur „wizard has been removed“.
    "agents",
    // Bedienung des Terminals bzw. intern.
    "heapdump",
    "color",
    "focus",
    "workflow-launch-exec",
];
/// Interne Namen der Kommandozeile.
const HIDDEN_PREFIX: &str = "__";

/// Deutsche Beschreibungen der heute bekannten Namen; alle anderen bleiben ohne.
const DESCRIPTIONS: [(&str, &str); 34] = [
    (
        "compact",
        "Verlauf zusammenfassen, um Platz im Kontext zu schaffen",
    ),
    (
        "codex-review",
        "Codex prüft die offenen Änderungen der Repositories",
    ),
    ("context", "Belegung des Kontexts als Tabelle"),
    ("usage", "Kontingent und Verbrauch des Abos"),
    (
        "config",
        "Einstellung der Kommandozeile setzen: /config schlüssel=wert",
    ),
    ("output-style", "Ausgabestil anzeigen oder wechseln"),
    ("advisor", "Berater-Modell ein- oder ausschalten"),
    ("goal", "Ziel setzen, an dem der Agent weiterarbeitet"),
    ("fast", "Schnellmodus umschalten"),
    ("autocompact", "Automatisches Zusammenfassen umschalten"),
    ("reload-skills", "Skills neu einlesen"),
    ("reload-plugins", "Plugins neu einlesen"),
    ("list-agents", "Andere laufende Claude-Sessions anzeigen"),
    ("skill-doctor", "Geladene Skills mit Verbrauch prüfen"),
    ("init", "CLAUDE.md für das Projekt anlegen"),
    ("doctor", "Installation prüfen – startet einen Agenten-Lauf"),
    ("insights", "Auswertung der eigenen Nutzung"),
    ("recap", "Kurzfassung der Session"),
    (
        "security-review",
        "Sicherheits-Review der offenen Änderungen",
    ),
    (
        "ultrareview",
        "Gründliches Review mit mehreren Agenten in der Cloud, kostenpflichtig",
    ),
    ("code-review", "Änderungen auf Fehler prüfen"),
    ("simplify", "Geänderten Code vereinfachen und aufräumen"),
    ("loop", "Befehl in Abständen wiederholen: /loop 5m /befehl"),
    (
        "schedule",
        "Geplante Agenten in der Cloud anlegen und verwalten",
    ),
    ("run", "App starten und eine Änderung live ansehen"),
    ("claude-api", "Nachschlagen zur Claude-API und den SDKs"),
    ("update-config", "Einstellungen von Claude Code ändern"),
    (
        "fewer-permission-prompts",
        "Häufige Rechte-Abfragen als Freigaben eintragen",
    ),
    ("dataviz", "Diagramme und Dashboards gestalten"),
    ("anthropic-skills:pdf", "PDF-Dateien lesen und erzeugen"),
    ("anthropic-skills:docx", "Word-Dateien lesen und erzeugen"),
    ("anthropic-skills:xlsx", "Excel-Dateien lesen und erzeugen"),
    (
        "anthropic-skills:pptx",
        "PowerPoint-Dateien lesen und erzeugen",
    ),
    (
        "anthropic-skills:deep-research",
        "Recherche über viele Quellen mit Bericht",
    ),
];

/// Merkt die Befehlsliste der Kommandozeile für das Menü; schreibt nur, wenn sie sich geändert hat.
pub fn remember_claude_commands(database: &Database, names: &[String]) -> Result<(), CommandError> {
    let json: String = serde_json::to_string(names)
        .map_err(|error: serde_json::Error| CommandError::Internal(error.to_string()))?;
    let stored = database.with(|connection| db::settings::read_all(connection))?;
    if stored.get(SETTINGS_KEY) == Some(&json) {
        return Ok(());
    }
    database.with(|connection| db::settings::write(connection, SETTINGS_KEY, &json))
}

/// Die mitgelieferten Befehle der Betriebsart; ohne gespeicherte Liste (Claude) eine leere.
fn names_for(database: &Database, mode: OperatingMode) -> Vec<String> {
    match mode {
        OperatingMode::Claude | OperatingMode::ClaudeCodeLocal => {
            let stored = database
                .with(|connection| db::settings::read_all(connection))
                .unwrap_or_default();
            let names: Vec<String> = stored
                .get(SETTINGS_KEY)
                .and_then(|json: &String| serde_json::from_str::<Vec<String>>(json).ok())
                .unwrap_or_default();
            names
                .into_iter()
                .filter(|name: &String| {
                    !HIDDEN.contains(&name.as_str()) && !name.starts_with(HIDDEN_PREFIX)
                })
                .collect()
        }
        OperatingMode::Standalone => owned(&STANDALONE_COMMANDS),
        OperatingMode::Codex => owned(&CODEX_COMMANDS),
        OperatingMode::Gemini => owned(&GEMINI_COMMANDS),
    }
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name: &&str| (*name).to_owned()).collect()
}

/// Die Einträge des `/`-Menüs: erst die Dateien, dann die mitgelieferten Skills und die Befehle der
/// Betriebsart `mode`, gemeinsam nach Name sortiert.
pub fn menu_entries(
    database: &Database,
    home: &Path,
    roots: &[(String, PathBuf)],
    mode: OperatingMode,
) -> Vec<SkillInfo> {
    let mut files: Vec<SkillInfo> = if mode == OperatingMode::Standalone {
        super::portable::invocation_catalog(home, roots)
            .into_iter()
            .map(|(skill, _)| skill)
            .collect()
    } else {
        super::collect(home, roots)
    };
    let mut delivered: Vec<SkillInfo> = bundled::missing(&files);
    let mut builtins: Vec<String> = names_for(database, mode);
    match mode {
        // Die Kommandozeile kennt die Datei-Einträge selbst: sie behalten Beschreibung und Herkunft.
        OperatingMode::Claude | OperatingMode::ClaudeCodeLocal => builtins
            .retain(|name: &String| !files.iter().any(|file: &SkillInfo| &file.name == name)),
        // Der Verwalter fängt den Befehl vor der Suche in den Dateien ab; die Datei würde nie erreicht.
        OperatingMode::Standalone | OperatingMode::Codex | OperatingMode::Gemini => {
            files.retain(|file: &SkillInfo| !builtins.contains(&file.name))
        }
    }
    // Die gespeicherte Liste der Kommandozeile kann abgelegte Skills des Verwalters enthalten.
    builtins.retain(|name: &String| {
        !delivered
            .iter()
            .any(|skill: &SkillInfo| &skill.name == name)
    });
    delivered.extend(builtins.into_iter().map(|name: String| SkillInfo {
        description: describe(&name),
        name,
        kind: SkillKind::Command,
        origin: SkillOrigin::Builtin,
    }));
    delivered.sort_by_key(|skill: &SkillInfo| skill.name.to_lowercase());
    files.extend(delivered);
    files
}

fn describe(name: &str) -> String {
    DESCRIPTIONS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, description)| (*description).to_owned())
        .unwrap_or_default()
}
