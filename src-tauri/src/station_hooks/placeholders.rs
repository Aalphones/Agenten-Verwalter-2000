//! Platzhalter in `run`-Argumenten und `mcp.arguments`: Prüfung beim Laden des Manifests,
//! Ersetzung beim Lauf. Ersetzt wird nur innerhalb eines Strings, nie über eine Shell.
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::HookPoint;

const SKILLS_DIR: [&str; 2] = [".claude", "skills"];
const MAX_VAR_KEY_CHARS: usize = 32;
const MAX_SKILL_NAME_CHARS: usize = 64;

/// Ein Teil eines Strings: Text oder Platzhalter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Literal(String),
    Placeholder(Placeholder),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placeholder {
    Source,
    Implementation,
    PhaseKey,
    PhaseTitle,
    Stage,
    Repo,
    Workspace,
    Var(String),
    Skill(String),
    Result,
    Bericht,
}

/// Warum ein Platzhalter beim Lauf nicht ersetzt werden kann.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unresolved {
    /// Wert nicht gesetzt oder leer: der Schritt wird übersprungen.
    Missing(String),
    /// Skill-Ordner nicht gefunden: der Schritt scheitert.
    SkillNotFound(String),
}

/// Werte, mit denen ein Schritt eines Repositories aufgelöst wird.
pub struct Values<'a> {
    pub source: &'a str,
    pub implementation: &'a str,
    pub phase_key: &'a str,
    pub phase_title: &'a str,
    pub stage: &'a str,
    pub repo: &'a Path,
    pub workspace: &'a Path,
    pub vars: &'a std::collections::BTreeMap<String, String>,
    pub result: Option<&'a str>,
    pub bericht: Option<&'a str>,
    pub home: Option<&'a Path>,
}

/// Zerlegt einen Text in Segmente; `{{` und `}}` werden zu wörtlichen Klammern.
pub fn parse(text: &str) -> Result<Vec<Segment>, String> {
    let mut segments: Vec<Segment> = Vec::new();
    let mut literal = String::new();
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                literal.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                literal.push('}');
            }
            '{' => {
                let mut name = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(inner) => name.push(inner),
                        None => return Err(format!("`{{` ohne schließende Klammer in „{text}“")),
                    }
                }
                if !literal.is_empty() {
                    segments.push(Segment::Literal(std::mem::take(&mut literal)));
                }
                segments.push(Segment::Placeholder(parse_name(&name)?));
            }
            '}' => return Err(format!("einzelne `}}` in „{text}“ (wörtlich: `}}}}`)")),
            other => literal.push(other),
        }
    }
    if !literal.is_empty() {
        segments.push(Segment::Literal(literal));
    }
    Ok(segments)
}

fn parse_name(name: &str) -> Result<Placeholder, String> {
    let placeholder = match name {
        "source" => Placeholder::Source,
        "implementation" => Placeholder::Implementation,
        "phase.key" => Placeholder::PhaseKey,
        "phase.title" => Placeholder::PhaseTitle,
        "stage" => Placeholder::Stage,
        "repo" => Placeholder::Repo,
        "workspace" => Placeholder::Workspace,
        "result" => Placeholder::Result,
        "bericht" => Placeholder::Bericht,
        _ => return parse_parameterised(name),
    };
    Ok(placeholder)
}

fn parse_parameterised(name: &str) -> Result<Placeholder, String> {
    if let Some(key) = name.strip_prefix("vars.") {
        if !is_var_key(key) {
            return Err(format!(
                "Platzhalter {{{name}}}: Schlüssel muss ^[a-z][a-z0-9_]{{0,31}}$ entsprechen"
            ));
        }
        return Ok(Placeholder::Var(key.to_owned()));
    }
    if let Some(skill) = name.strip_prefix("skill:") {
        if !is_skill_name(skill) {
            return Err(format!(
                "Platzhalter {{{name}}}: Skill-Name muss ^[a-z0-9][a-z0-9-]{{0,63}}$ entsprechen"
            ));
        }
        return Ok(Placeholder::Skill(skill.to_owned()));
    }
    Err(format!("Unbekannter Platzhalter {{{name}}}"))
}

pub(super) fn is_var_key(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|first: char| first.is_ascii_lowercase())
        && key.chars().count() <= MAX_VAR_KEY_CHARS
        && chars.all(|character: char| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
}

fn is_skill_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first: char| first.is_ascii_lowercase() || first.is_ascii_digit())
        && name.chars().count() <= MAX_SKILL_NAME_CHARS
        && chars.all(|character: char| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}

/// Prüft einen String beim Laden: Syntax, Namen, und `{result}`/`{bericht}` nur im Abschluss.
pub fn validate(text: &str, point: HookPoint) -> Result<(), String> {
    for segment in parse(text)? {
        let Segment::Placeholder(placeholder) = segment else {
            continue;
        };
        let name = match placeholder {
            Placeholder::Result => "result",
            Placeholder::Bericht => "bericht",
            _ => continue,
        };
        if point != HookPoint::Abschluss {
            return Err(format!("{{{name}}} gibt es nur im Hook-Punkt abschluss"));
        }
    }
    Ok(())
}

/// Alle Strings eines JSON-Werts, rekursiv durch Objekte und Listen (Schlüssel bleiben wörtlich).
pub fn strings_of(value: &Value) -> Vec<&str> {
    match value {
        Value::String(text) => vec![text.as_str()],
        Value::Array(items) => items.iter().flat_map(strings_of).collect(),
        Value::Object(map) => map.values().flat_map(strings_of).collect(),
        _ => Vec::new(),
    }
}

/// Setzt die Werte in einen String ein.
pub fn render(text: &str, values: &Values) -> Result<String, Unresolved> {
    // Beim Laden geprüft; ein Fehler hier hieße, ein Text kam an der Prüfung vorbei.
    let segments = parse(text).map_err(Unresolved::Missing)?;
    let mut output = String::new();
    for segment in segments {
        match segment {
            Segment::Literal(literal) => output.push_str(&literal),
            Segment::Placeholder(placeholder) => output.push_str(&value_of(&placeholder, values)?),
        }
    }
    Ok(output)
}

/// Wie `render`, über jeden String eines JSON-Werts.
pub fn render_value(value: &Value, values: &Values) -> Result<Value, Unresolved> {
    Ok(match value {
        Value::String(text) => Value::String(render(text, values)?),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item: &Value| render_value(item, values))
                .collect::<Result<Vec<Value>, Unresolved>>()?,
        ),
        Value::Object(map) => {
            let mut rendered = serde_json::Map::new();
            for (key, inner) in map {
                rendered.insert(key.clone(), render_value(inner, values)?);
            }
            Value::Object(rendered)
        }
        other => other.clone(),
    })
}

fn value_of(placeholder: &Placeholder, values: &Values) -> Result<String, Unresolved> {
    match placeholder {
        Placeholder::Source => present("source", values.source),
        Placeholder::Implementation => present("implementation", values.implementation),
        Placeholder::PhaseKey => present("phase.key", values.phase_key),
        Placeholder::PhaseTitle => present("phase.title", values.phase_title),
        Placeholder::Stage => present("stage", values.stage),
        Placeholder::Repo => Ok(values.repo.to_string_lossy().into_owned()),
        Placeholder::Workspace => Ok(values.workspace.to_string_lossy().into_owned()),
        Placeholder::Var(key) => present(
            &format!("vars.{key}"),
            values.vars.get(key).map_or("", String::as_str),
        ),
        Placeholder::Result => present("result", values.result.unwrap_or_default()),
        Placeholder::Bericht => present("bericht", values.bericht.unwrap_or_default()),
        Placeholder::Skill(name) => skill_folder(name, values.repo, values.home)
            .map(|folder: PathBuf| folder.to_string_lossy().into_owned())
            .ok_or_else(|| Unresolved::SkillNotFound(name.clone())),
    }
}

fn present(name: &str, value: &str) -> Result<String, Unresolved> {
    if value.trim().is_empty() {
        Err(Unresolved::Missing(format!("{{{name}}}")))
    } else {
        Ok(value.to_owned())
    }
}

/// Repo-Skills vor Benutzer-Skills.
fn skill_folder(name: &str, repo: &Path, home: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = vec![skills_root(repo).join(name)];
    if let Some(home) = home {
        candidates.push(skills_root(home).join(name));
    }
    candidates
        .into_iter()
        .find(|folder: &PathBuf| folder.is_dir())
}

fn skills_root(base: &Path) -> PathBuf {
    SKILLS_DIR
        .iter()
        .fold(base.to_path_buf(), |path: PathBuf, part: &&str| {
            path.join(part)
        })
}

/// Enthält der String `{bericht}`? Für die Liste der Schritte, die der Agent nicht selbst fährt.
pub fn uses_bericht(text: &str) -> bool {
    parse(text).is_ok_and(|segments: Vec<Segment>| {
        segments.contains(&Segment::Placeholder(Placeholder::Bericht))
    })
}
