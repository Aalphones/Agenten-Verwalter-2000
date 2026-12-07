//! Projekteigene Stations-Skripte: was ein Repository beim Start einer Station, vor ihrer
//! Fertigmeldung (Gate) und danach (Abschluss) ausführen lässt — Programme und MCP-Aufrufe aus
//! `.verwalter/stationen.json`. Der Verwalter bleibt projektunabhängig; Projektwissen steht im
//! Manifest.
pub mod manifest;
pub mod mcp_step;
pub mod needs;
pub mod placeholders;
pub mod run;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use manifest::{Action, Manifest, Step};
use mcp_step::McpSession;
use placeholders::{Unresolved, Values};
use serde_json::Value;

const MAX_BLOCK_CHARS: usize = 30_000;
const MAX_REASON_CHARS: usize = 200;
const TRUNCATION_MARKER: &str = "… gekürzt";
const EMPTY_ERROR_REASON: &str = "Fehler ohne Text";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookPoint {
    Start,
    Gate,
    Abschluss,
}

impl HookPoint {
    pub fn name(self) -> &'static str {
        match self {
            HookPoint::Start => "start",
            HookPoint::Gate => "gate",
            HookPoint::Abschluss => "abschluss",
        }
    }

    pub fn parse(text: &str) -> Option<HookPoint> {
        [HookPoint::Start, HookPoint::Gate, HookPoint::Abschluss]
            .into_iter()
            .find(|point: &HookPoint| point.name() == text)
    }
}

pub struct HookContext {
    /// Name und Haupt-Checkout je Repository, in der Reihenfolge der Repository-Liste.
    pub repos: Vec<(String, PathBuf)>,
    pub workspace: PathBuf,
    pub source: String,
    pub implementation: String,
    pub phase_key: String,
    pub phase_title: String,
    pub stage: String,
    /// Vars der Phase über denen der Umsetzung.
    pub vars: BTreeMap<String, String>,
    pub result: Option<String>,
    pub bericht: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Ok,
    Failed,
    Skipped,
}

/// Ein ausgeführter oder übersprungener Schritt — eine Zeile des Laufprotokolls.
#[derive(Debug, Clone)]
pub struct StepRun {
    pub repo: String,
    pub step: String,
    pub outcome: StepOutcome,
    pub reason: Option<String>,
    pub duration_ms: u64,
    pub output_chars: usize,
}

pub struct HookReport {
    /// Ausgabe-Block; leer, wenn kein Schritt lief und kein Manifest ungültig war.
    pub text: String,
    pub failed: bool,
    /// Namen der Abschluss-Schritte, die `{bericht}` verwenden und zur Stufe passen.
    pub bericht_steps: Vec<String>,
    pub runs: Vec<StepRun>,
}

#[derive(Default)]
pub struct RunOptions {
    /// Schritte nur auflösen und beschreiben, nichts ausführen.
    pub dry: bool,
    /// Nur der Schritt dieses Namens.
    pub only: Option<String>,
}

/// Fehlschlag eines Schritts: der Grund fürs Protokoll, der Rest (stderr, Servertext) für den Block.
pub struct Failure {
    pub reason: String,
    pub detail: String,
}

enum Executed {
    Output(String),
    Failed(Failure),
    Skipped(String),
}

pub fn run_hook(point: HookPoint, context: &HookContext) -> HookReport {
    run_hook_with(point, context, &RunOptions::default())
}

pub fn run_hook_with(point: HookPoint, context: &HookContext, options: &RunOptions) -> HookReport {
    let home = crate::standalone::home_dir();
    let cancel = AtomicBool::new(false);
    let mut sections: Vec<String> = Vec::new();
    let mut report = HookReport {
        text: String::new(),
        failed: false,
        bericht_steps: Vec::new(),
        runs: Vec::new(),
    };
    for (repo_name, repo_folder) in &context.repos {
        let folder = std::path::absolute(repo_folder).unwrap_or_else(|_| repo_folder.clone());
        let manifest = match manifest::load(&folder) {
            Ok(Some(manifest)) => manifest,
            Ok(None) => continue,
            // Ein unlesbares Manifest blockiert nie: es wird als Hinweis gemeldet.
            Err(message) => {
                sections.push(format!("## {repo_name} — Manifest ungültig: {message}"));
                continue;
            }
        };
        report
            .bericht_steps
            .extend(steps_using_bericht(&manifest, &context.stage));
        let values = Values {
            source: &context.source,
            implementation: &context.implementation,
            phase_key: &context.phase_key,
            phase_title: &context.phase_title,
            stage: &context.stage,
            repo: &folder,
            workspace: &context.workspace,
            vars: &context.vars,
            result: context.result.as_deref(),
            bericht: context.bericht.as_deref(),
            home: home.as_deref(),
        };
        let environment = environment_of(point, context);
        let mut session = McpSession::new(home.as_deref(), &folder);
        for step in manifest.steps(point) {
            let is_selected = options
                .only
                .as_ref()
                .is_none_or(|name: &String| *name == step.name);
            if !step.applies_to(&context.stage) || !is_selected {
                continue;
            }
            let started = Instant::now();
            let executed = if options.dry {
                describe(step, &values)
            } else {
                execute(step, &values, &folder, &environment, &mut session, &cancel)
            };
            let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
            let (section, run) = record(repo_name, step, executed, duration_ms);
            report.failed |= run.outcome == StepOutcome::Failed;
            sections.push(section);
            report.runs.push(run);
        }
        session.close();
    }
    if !sections.is_empty() {
        let block = format!(
            "Stations-Skripte ({}):\n{}",
            point.name(),
            sections.join("\n")
        );
        report.text = shorten(&block, MAX_BLOCK_CHARS);
    }
    report
}

fn steps_using_bericht(manifest: &Manifest, stage: &str) -> Vec<String> {
    manifest
        .abschluss
        .iter()
        .filter(|step: &&Step| step.applies_to(stage))
        .filter(|step: &&Step| step.templates().into_iter().any(placeholders::uses_bericht))
        .map(|step: &Step| step.name.clone())
        .collect()
}

fn environment_of(point: HookPoint, context: &HookContext) -> Vec<(String, String)> {
    let mut environment: Vec<(String, String)> = vec![
        ("VERWALTER_HOOK".to_owned(), point.name().to_owned()),
        ("VERWALTER_SOURCE".to_owned(), context.source.clone()),
        ("VERWALTER_STAGE".to_owned(), context.stage.clone()),
        ("VERWALTER_PHASE_KEY".to_owned(), context.phase_key.clone()),
        (
            "VERWALTER_PHASE_TITLE".to_owned(),
            context.phase_title.clone(),
        ),
        (
            "VERWALTER_WORKSPACE".to_owned(),
            context.workspace.to_string_lossy().into_owned(),
        ),
        ("PYTHONUTF8".to_owned(), "1".to_owned()),
        ("PYTHONIOENCODING".to_owned(), "utf-8".to_owned()),
    ];
    for (key, value) in &context.vars {
        environment.push((
            format!("VERWALTER_VAR_{}", key.to_uppercase()),
            value.clone(),
        ));
    }
    environment
}

fn execute(
    step: &Step,
    values: &Values,
    folder: &Path,
    environment: &[(String, String)],
    session: &mut McpSession,
    cancel: &AtomicBool,
) -> Executed {
    match &step.action {
        Action::Run(argv) => {
            let argv = match render_all(argv, values) {
                Ok(argv) => argv,
                Err(unresolved) => return unresolved_executed(unresolved),
            };
            into_executed(run::run_program(
                &argv,
                folder,
                environment,
                step.timeout,
                cancel,
            ))
        }
        Action::Mcp {
            server,
            tool,
            arguments,
        } => match placeholders::render_value(arguments, values) {
            Ok(arguments) => into_executed(session.call(server, tool, &arguments, cancel)),
            Err(unresolved) => unresolved_executed(unresolved),
        },
    }
}

/// `--dry`: der aufgelöste Aufruf als Ausgabe des Schritts.
fn describe(step: &Step, values: &Values) -> Executed {
    match &step.action {
        Action::Run(argv) => match render_all(argv, values) {
            Ok(argv) => Executed::Output(Value::from(argv).to_string()),
            Err(unresolved) => unresolved_executed(unresolved),
        },
        Action::Mcp {
            server,
            tool,
            arguments,
        } => match placeholders::render_value(arguments, values) {
            Ok(arguments) => Executed::Output(format!("{server}.{tool} {arguments}")),
            Err(unresolved) => unresolved_executed(unresolved),
        },
    }
}

fn render_all(templates: &[String], values: &Values) -> Result<Vec<String>, Unresolved> {
    templates
        .iter()
        .map(|template: &String| placeholders::render(template, values))
        .collect()
}

fn unresolved_executed(unresolved: Unresolved) -> Executed {
    match unresolved {
        Unresolved::Missing(name) => Executed::Skipped(format!("{name} fehlt")),
        Unresolved::SkillNotFound(name) => Executed::Failed(Failure {
            reason: format!("Skill {name} nicht gefunden"),
            detail: String::new(),
        }),
    }
}

fn into_executed(result: Result<String, Failure>) -> Executed {
    match result {
        Ok(output) => Executed::Output(output),
        Err(failure) => Executed::Failed(failure),
    }
}

/// Abschnitt des Ausgabe-Blocks und Zeile des Laufprotokolls zu einem Schritt.
fn record(repo: &str, step: &Step, executed: Executed, duration_ms: u64) -> (String, StepRun) {
    let heading = format!("## {repo} · {}", step.name);
    let (section, outcome, reason, output_chars) = match executed {
        Executed::Output(output) => {
            let output_chars = output.chars().count();
            let body = shorten(output.trim_end(), step.max_chars);
            (
                with_body(heading, &body),
                StepOutcome::Ok,
                None,
                output_chars,
            )
        }
        Executed::Failed(failure) => {
            let reason = capped_reason(&failure.reason);
            let output_chars = failure.detail.chars().count();
            let body = shorten(failure.detail.trim_end(), step.max_chars);
            let heading = format!("{heading} — gescheitert: {reason}");
            (
                with_body(heading, &body),
                StepOutcome::Failed,
                Some(reason),
                output_chars,
            )
        }
        Executed::Skipped(reason) => {
            let reason = capped_reason(&reason);
            let heading = format!("{heading} — übersprungen: {reason}");
            (heading, StepOutcome::Skipped, Some(reason), 0)
        }
    };
    let run = StepRun {
        repo: repo.to_owned(),
        step: step.name.clone(),
        outcome,
        reason,
        duration_ms,
        output_chars,
    };
    (section, run)
}

fn with_body(heading: String, body: &str) -> String {
    if body.is_empty() {
        heading
    } else {
        format!("{heading}\n{body}")
    }
}

fn capped_reason(reason: &str) -> String {
    let trimmed = reason.trim();
    if trimmed.is_empty() {
        return EMPTY_ERROR_REASON.to_owned();
    }
    trimmed.chars().take(MAX_REASON_CHARS).collect()
}

/// Kürzt auf `limit` Zeichen (an einer Zeichengrenze) und hängt die Kürzungszeile an.
fn shorten(text: &str, limit: usize) -> String {
    let total = text.chars().count();
    if total <= limit {
        return text.to_owned();
    }
    let kept: String = text.chars().take(limit).collect();
    format!("{kept}\n{TRUNCATION_MARKER} ({} Zeichen)", total - limit)
}
