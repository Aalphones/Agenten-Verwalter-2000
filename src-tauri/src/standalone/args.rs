//! Argumente, mit denen der Verwalter die Claude-Kommandozeile startet (`process.rs`, `print.rs`) —
//! der Agent wertet aus, was er braucht, und überliest den Rest.
use std::path::PathBuf;

use serde_json::Value;

use super::llm::CloudReference;
use crate::agents::event::{Effort, Mode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
    New(String),
    Resume(String),
    /// Nur im Druckmodus: eine einzelne Antwort ohne Transkript.
    None,
}

#[derive(Debug, Clone)]
pub struct AgentArgs {
    /// Druckmodus für eine strukturierte Einmal-Antwort, erkannt an `--json-schema`. `-p` allein
    /// reicht nicht: der Verwalter startet auch Sessions mit `-p`.
    pub print: bool,
    pub model: String,
    pub(crate) cloud_target: Option<CloudReference>,
    pub mode: Mode,
    pub start: Start,
    pub add_dirs: Vec<PathBuf>,
    pub allowed_rules: Vec<String>,
    /// Dateien mit MCP-Servern; der Verwalter reicht darüber die `.mcp.json` der Repositories nach.
    pub mcp_configs: Vec<PathBuf>,
    pub system_prompt: Option<String>,
    /// Zusatz des Verwalters zum Systemprompt, z. B. die Vorgabe des Scratchpad-Ordners (ADR 022).
    pub append_system_prompt: Option<String>,
    pub json_schema: Option<String>,
    pub tools_disabled: bool,
    /// Nur der Übersetzer der Betriebsart Codex wertet ihn aus; der eigene Agent überliest ihn.
    pub effort: Option<Effort>,
    /// `outputStyle` aus `--settings`; gilt statt des Stils aus den Einstellungsdateien. Nur der
    /// Übersetzer der Betriebsart Codex wertet ihn aus.
    pub output_style: Option<String>,
}

const OPTION_PREFIX: &str = "--";
pub(crate) const CLOUD_TARGET_OPTION: &str = "--cloud-target";

pub fn parse(args: &[String]) -> Result<AgentArgs, String> {
    let mut model: Option<String> = None;
    let mut cloud_target = None;
    let mut mode = Mode::Manual;
    let mut start = Start::None;
    let mut add_dirs: Vec<PathBuf> = Vec::new();
    let mut allowed_rules: Vec<String> = Vec::new();
    let mut mcp_configs: Vec<PathBuf> = Vec::new();
    let mut system_prompt: Option<String> = None;
    let mut append_system_prompt: Option<String> = None;
    let mut json_schema: Option<String> = None;
    let mut tools_disabled = false;
    let mut effort: Option<Effort> = None;
    let mut output_style: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        let option = args[index].as_str();
        match option {
            "-p"
            | "--verbose"
            | "--safe-mode"
            | "--strict-mcp-config"
            | "--no-session-persistence"
            | "--chrome"
            | "--no-chrome" => {}
            "--input-format" | "--output-format" | "--permission-prompt-tool" => {
                value_of(args, &mut index)?;
            }
            "--effort" => effort = effort_from_cli(&value_of(args, &mut index)?),
            "--model" => model = Some(value_of(args, &mut index)?),
            CLOUD_TARGET_OPTION => {
                let target = value_of(args, &mut index)?;
                cloud_target = Some(
                    serde_json::from_str(&target)
                        .map_err(|_| "Die Cloud-Referenz ist ungültig.".to_owned())?,
                );
            }
            "--permission-mode" => mode = parse_mode(&value_of(args, &mut index)?)?,
            "--session-id" => start = Start::New(session_id(value_of(args, &mut index)?)?),
            "--resume" => start = Start::Resume(session_id(value_of(args, &mut index)?)?),
            "--add-dir" => add_dirs.push(PathBuf::from(value_of(args, &mut index)?)),
            "--allowedTools" => allowed_rules.extend(values_of(args, &mut index)),
            "--mcp-config" => mcp_configs.extend(values_of(args, &mut index).map(PathBuf::from)),
            "--system-prompt" => system_prompt = Some(value_of(args, &mut index)?),
            "--append-system-prompt" => append_system_prompt = Some(value_of(args, &mut index)?),
            "--json-schema" => json_schema = Some(value_of(args, &mut index)?),
            "--settings" => output_style = output_style_of(&value_of(args, &mut index)?),
            // Ein Wert: der leere schaltet alle Werkzeuge ab.
            "--tools" => tools_disabled = value_of(args, &mut index)?.is_empty(),
            unknown => eprintln!("Unbekanntes Argument, überlesen: {unknown}"),
        }
        index += 1;
    }
    let model = model.ok_or_else(|| "--model fehlt".to_owned())?;
    let print = json_schema.is_some();
    if !print && start == Start::None {
        return Err("--session-id oder --resume fehlt".to_owned());
    }
    Ok(AgentArgs {
        print,
        model,
        cloud_target,
        mode,
        start,
        add_dirs,
        allowed_rules,
        mcp_configs,
        system_prompt,
        append_system_prompt,
        json_schema,
        tools_disabled,
        effort,
        output_style,
    })
}

/// Unlesbares JSON oder ein fehlender Schlüssel ergibt `None` — kein Fehler, der den Start abbräche.
fn output_style_of(settings: &str) -> Option<String> {
    serde_json::from_str::<Value>(settings)
        .ok()?
        .get("outputStyle")?
        .as_str()
        .map(str::to_owned)
}

/// Gegenstück zu `Effort::cli_value`; ein unbekannter Wert gilt als nicht angegeben.
pub fn effort_from_cli(value: &str) -> Option<Effort> {
    match value {
        "low" => Some(Effort::Low),
        "medium" => Some(Effort::Medium),
        "high" => Some(Effort::High),
        "xhigh" => Some(Effort::Xhigh),
        "max" => Some(Effort::Max),
        _ => None,
    }
}

/// Der Wert nach der Option an `index`; rückt `index` auf ihn vor.
fn value_of(args: &[String], index: &mut usize) -> Result<String, String> {
    let option = &args[*index];
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{option} ohne Wert"))
}

/// Alle Werte nach der Option an `index` bis zur nächsten `--`-Option; rückt `index` auf den
/// letzten vor.
fn values_of<'a>(args: &'a [String], index: &mut usize) -> impl Iterator<Item = String> + 'a {
    let first = *index + 1;
    let count = args[first..]
        .iter()
        .take_while(|value: &&String| !value.starts_with(OPTION_PREFIX))
        .count();
    *index += count;
    args[first..first + count].iter().cloned()
}

/// Gegenstück zu `Mode::cli_value`; auch für `set_permission_mode`.
pub fn mode_from_cli(value: &str) -> Option<Mode> {
    match value {
        "default" => Some(Mode::Manual),
        "acceptEdits" => Some(Mode::Edit),
        "plan" => Some(Mode::Plan),
        "auto" => Some(Mode::Auto),
        _ => None,
    }
}

fn parse_mode(value: &str) -> Result<Mode, String> {
    mode_from_cli(value).ok_or_else(|| format!("Unbekannter --permission-mode: {value}"))
}

/// Die ID wird Teil eines Dateinamens — nur Buchstaben, Ziffern und Bindestriche.
fn session_id(value: String) -> Result<String, String> {
    let is_valid = !value.is_empty()
        && value
            .chars()
            .all(|character: char| character.is_ascii_alphanumeric() || character == '-');
    if is_valid {
        Ok(value)
    } else {
        Err(format!("Ungültige Session-ID: {value}"))
    }
}
