//! Das Manifest `<Haupt-Checkout>/.verwalter/stationen.json`: lesen und gegen den Kontrakt prüfen.
use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Map, Value};

use super::HookPoint;
use super::placeholders;

const MANIFEST_FOLDER: &str = ".verwalter";
const MANIFEST_FILE: &str = "stationen.json";
const SUPPORTED_VERSION: u64 = 1;
const MAX_STEPS: usize = 12;
const MAX_NAME_CHARS: usize = 60;
const MAX_ARGV: usize = 40;
const DEFAULT_TIMEOUT_SECONDS: u64 = 60;
const MAX_TIMEOUT_SECONDS: u64 = 600;
const DEFAULT_MAX_CHARS: usize = 4000;
const MIN_MAX_CHARS: usize = 100;
const MAX_MAX_CHARS: usize = 20_000;
const BYTE_ORDER_MARK: char = '\u{feff}';

pub struct Manifest {
    /// Werte, die jede Phase einer Umsetzung tragen muss (ADR 101).
    pub required_vars: Vec<String>,
    pub start: Vec<Step>,
    pub gate: Vec<Step>,
    pub abschluss: Vec<Step>,
}

impl Manifest {
    pub fn steps(&self, point: HookPoint) -> &[Step] {
        match point {
            HookPoint::Start => &self.start,
            HookPoint::Gate => &self.gate,
            HookPoint::Abschluss => &self.abschluss,
        }
    }
}

pub struct Step {
    pub name: String,
    pub action: Action,
    /// Leer = jede Stufe; sonst kleingeschrieben.
    pub stages: Vec<String>,
    pub timeout: Duration,
    pub max_chars: usize,
}

pub enum Action {
    /// Programm, dann Argumente — mit Platzhaltern, noch nicht ersetzt.
    Run(Vec<String>),
    Mcp {
        server: String,
        tool: String,
        arguments: Value,
    },
}

impl Step {
    pub fn applies_to(&self, stage: &str) -> bool {
        self.stages.is_empty() || self.stages.contains(&stage.to_lowercase())
    }

    /// Alle Strings, in denen Platzhalter stehen.
    pub fn templates(&self) -> Vec<&str> {
        match &self.action {
            Action::Run(argv) => argv.iter().map(String::as_str).collect(),
            Action::Mcp { arguments, .. } => placeholders::strings_of(arguments),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    version: u64,
    #[serde(default)]
    required_vars: Vec<String>,
    start: Option<Vec<Value>>,
    gate: Option<Vec<Value>>,
    abschluss: Option<Vec<Value>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStep {
    name: Option<String>,
    run: Option<Vec<String>>,
    mcp: Option<RawMcp>,
    stages: Option<Vec<String>>,
    timeout_s: Option<u64>,
    max_chars: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMcp {
    server: Option<String>,
    tool: Option<String>,
    arguments: Option<Value>,
}

/// Keine Datei → `Ok(None)`; sonst das geprüfte Manifest oder ein Fehlersatz mit Hook-Punkt,
/// Schritt und Feld.
pub fn load(repo: &Path) -> Result<Option<Manifest>, String> {
    let path = repo.join(MANIFEST_FOLDER).join(MANIFEST_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "{MANIFEST_FOLDER}/{MANIFEST_FILE} nicht lesbar: {error}"
            ));
        }
    };
    parse(text.trim_start_matches(BYTE_ORDER_MARK))
        .map(Some)
        .map_err(|message: String| format!("{MANIFEST_FOLDER}/{MANIFEST_FILE}: {message}"))
}

fn parse(text: &str) -> Result<Manifest, String> {
    let raw: RawManifest = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if raw.version != SUPPORTED_VERSION {
        return Err(format!(
            "Feld version: {} nicht unterstützt, erwartet {SUPPORTED_VERSION}",
            raw.version
        ));
    }
    Ok(Manifest {
        required_vars: checked_required_vars(raw.required_vars)?,
        start: steps_of(HookPoint::Start, raw.start)?,
        gate: steps_of(HookPoint::Gate, raw.gate)?,
        abschluss: steps_of(HookPoint::Abschluss, raw.abschluss)?,
    })
}

fn checked_required_vars(names: Vec<String>) -> Result<Vec<String>, String> {
    if let Some(name) = names
        .iter()
        .find(|name: &&String| !placeholders::is_var_key(name))
    {
        return Err(format!(
            "Feld required_vars: „{name}“ muss ^[a-z][a-z0-9_]{{0,31}}$ entsprechen"
        ));
    }
    Ok(names)
}

fn steps_of(point: HookPoint, raw: Option<Vec<Value>>) -> Result<Vec<Step>, String> {
    let entries = raw.unwrap_or_default();
    if entries.len() > MAX_STEPS {
        return Err(format!(
            "{}: höchstens {MAX_STEPS} Schritte, gefunden {}",
            point.name(),
            entries.len()
        ));
    }
    let mut steps: Vec<Step> = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    for (index, entry) in entries.into_iter().enumerate() {
        let label = step_label(point, index, &entry);
        let step =
            step_of(point, entry).map_err(|message: String| format!("{label}: {message}"))?;
        if !names.insert(step.name.clone()) {
            return Err(format!(
                "{label}: Feld name: „{}“ kommt doppelt vor",
                step.name
            ));
        }
        steps.push(step);
    }
    Ok(steps)
}

/// `start · Schritt 2 („Ticket“)` — der Name nur, wenn er lesbar ist.
fn step_label(point: HookPoint, index: usize, entry: &Value) -> String {
    let number = index + 1;
    match entry.get("name").and_then(Value::as_str) {
        Some(name) => format!("{} · Schritt {number} („{name}“)", point.name()),
        None => format!("{} · Schritt {number}", point.name()),
    }
}

fn step_of(point: HookPoint, entry: Value) -> Result<Step, String> {
    let raw: RawStep = serde_json::from_value(entry).map_err(|error| error.to_string())?;
    let name = checked_name(raw.name)?;
    let action = match (raw.run, raw.mcp) {
        (Some(argv), None) => run_action(argv)?,
        (None, Some(mcp)) => mcp_action(mcp)?,
        _ => return Err("genau eins von Feld run und Feld mcp ist Pflicht".to_owned()),
    };
    let is_run = matches!(action, Action::Run(_));
    if raw.timeout_s.is_some() && !is_run {
        return Err("Feld timeout_s gilt nur für run".to_owned());
    }
    let step = Step {
        name,
        action,
        stages: checked_stages(raw.stages)?,
        timeout: Duration::from_secs(checked_timeout(raw.timeout_s)?),
        max_chars: checked_max_chars(raw.max_chars)?,
    };
    for text in step.templates() {
        placeholders::validate(text, point).map_err(|message: String| {
            let field = if is_run { "run" } else { "mcp.arguments" };
            format!("Feld {field}: {message}")
        })?;
    }
    Ok(step)
}

fn checked_name(name: Option<String>) -> Result<String, String> {
    let name = name.ok_or("Feld name fehlt")?;
    let length = name.chars().count();
    if length == 0 || length > MAX_NAME_CHARS {
        return Err(format!(
            "Feld name: 1 bis {MAX_NAME_CHARS} Zeichen, gefunden {length}"
        ));
    }
    Ok(name)
}

fn run_action(argv: Vec<String>) -> Result<Action, String> {
    if argv.is_empty() || argv.len() > MAX_ARGV {
        return Err(format!(
            "Feld run: 1 bis {MAX_ARGV} Einträge, gefunden {}",
            argv.len()
        ));
    }
    if argv[0].trim().is_empty() {
        return Err("Feld run: das Programm (erster Eintrag) ist leer".to_owned());
    }
    Ok(Action::Run(argv))
}

fn mcp_action(mcp: RawMcp) -> Result<Action, String> {
    let server = mcp.server.filter(|value: &String| !value.trim().is_empty());
    let tool = mcp.tool.filter(|value: &String| !value.trim().is_empty());
    let (Some(server), Some(tool)) = (server, tool) else {
        return Err("Feld mcp: server und tool sind Pflicht und nicht leer".to_owned());
    };
    let arguments = mcp.arguments.unwrap_or_else(|| Value::Object(Map::new()));
    if !arguments.is_object() {
        return Err("Feld mcp.arguments: muss ein Objekt sein".to_owned());
    }
    Ok(Action::Mcp {
        server,
        tool,
        arguments,
    })
}

fn checked_stages(stages: Option<Vec<String>>) -> Result<Vec<String>, String> {
    let stages = stages.unwrap_or_default();
    if stages.iter().any(|stage: &String| stage.trim().is_empty()) {
        return Err("Feld stages: leerer Stufenname".to_owned());
    }
    Ok(stages
        .iter()
        .map(|stage: &String| stage.to_lowercase())
        .collect())
}

fn checked_timeout(timeout_s: Option<u64>) -> Result<u64, String> {
    let seconds = timeout_s.unwrap_or(DEFAULT_TIMEOUT_SECONDS);
    if seconds == 0 || seconds > MAX_TIMEOUT_SECONDS {
        return Err(format!(
            "Feld timeout_s: 1 bis {MAX_TIMEOUT_SECONDS}, gefunden {seconds}"
        ));
    }
    Ok(seconds)
}

fn checked_max_chars(max_chars: Option<usize>) -> Result<usize, String> {
    let limit = max_chars.unwrap_or(DEFAULT_MAX_CHARS);
    if !(MIN_MAX_CHARS..=MAX_MAX_CHARS).contains(&limit) {
        return Err(format!(
            "Feld max_chars: {MIN_MAX_CHARS} bis {MAX_MAX_CHARS}, gefunden {limit}"
        ));
    }
    Ok(limit)
}
