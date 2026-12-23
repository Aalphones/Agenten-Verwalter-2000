//! Legt eine Umsetzung (ADR 048) in einer **Kopie** der Datenbank an oder zeigt sie, ohne App und
//! ohne Registry. Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example implementation-probe -- <Datenbank-Kopie> create <Session-ID> <JSON-Datei>`
//! bzw. `… -- <Datenbank-Kopie> show <Umsetzungs-ID>`
//! bzw. `… -- <Datenbank-Kopie> report <Umsetzungs-ID>` (Lagebericht einer Rückfrage, mit „Ziel“)
//! bzw. `… -- <Datenbank-Kopie> complete <Umsetzungs-ID> <Station-ID> "<Ergebnis>" [--fix]`
//! (meldet die Station fertig, ohne etwas zu starten, und druckt, welche Stationen danach starten
//! dürfen).
//! bzw. `… -- <Datenbank-Kopie> set-phases <Umsetzungs-ID> <JSON-Datei>` (spielt eine
//! Plan-Änderung `{ "phases": [...] }` ein und druckt Unterschiede sowie die Stationen vorher und
//! nachher).
//! `--repo <Ordner>` (mehrfach) prüft bei `create` und `set-phases` die Pflicht-Werte aus den
//! Manifesten dieser Ordner wie die App (`required_vars`).
//! Die JSON-Datei hat die Form der Eingabe von `implementation_create` (`name`, `source`, `phases`).
//! Geprüft wird wie in der App: ob Codex bzw. Gemini nutzbar ist, und — nennt eine Station ein
//! Modell einer dieser Betriebsarten — gegen deren Modellliste. `create` druckt zusätzlich
//! Betriebsart und Modell je Station.
//! Druckt den Lagebericht; Stationen gelten als nicht gestartet, weil keine Session läuft. Fehler
//! als `FEHLER: <Satz>`.
use std::collections::{BTreeSet, HashMap};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Deserialize;
use verwalter_lib::agents::availability::{is_codex_account_usable, is_gemini_account_usable};
use verwalter_lib::codex::models::CodexService;
use verwalter_lib::codex_account::CodexAccountService;
use verwalter_lib::db::Database;
use verwalter_lib::db::implementations::{self, StoredImplementation};
use verwalter_lib::db::sessions::{self, SessionRow};
use verwalter_lib::error::CommandError;
use verwalter_lib::file_links::LinkRoots;
use verwalter_lib::gemini::models::GeminiService;
use verwalter_lib::gemini_account::GeminiAccountService;
use verwalter_lib::implementation::model::{
    ImplementationView, PhaseView, StationState, StationView,
};
use verwalter_lib::implementation::model::{
    MAX_NAME_CHARS, MAX_SOURCE_CHARS, PhaseInput, StationCheckContext, check_length, check_vars,
    validate, vars_of,
};
use verwalter_lib::implementation::report::Extras;
use verwalter_lib::implementation::{
    build_view, changes, new_rows, now_ms, plan_completion, report, required_vars, tools,
};
use verwalter_lib::station_hooks::needs;

const USAGE: &str = "Aufruf: implementation-probe <Datenbank-Kopie> create <Session-ID> <JSON-Datei> | show <Umsetzungs-ID> | report <Umsetzungs-ID> | complete <Umsetzungs-ID> <Station-ID> \"<Ergebnis>\" [--fix] | set-phases <Umsetzungs-ID> <JSON-Datei>; bei create und set-phases dazu [--repo <Ordner> …]";

#[derive(Deserialize)]
struct CreateInput {
    #[serde(default)]
    name: String,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    phases: Vec<PhaseInput>,
    #[serde(default)]
    vars: Option<serde_json::Map<String, serde_json::Value>>,
}

#[derive(Deserialize)]
struct SetPhasesInput {
    #[serde(default)]
    phases: Vec<PhaseInput>,
}

fn main() -> ExitCode {
    let mut arguments: Vec<String> = env::args().skip(1).collect();
    let repos: Vec<PathBuf> = take_repos(&mut arguments);
    let required: BTreeSet<String> = needs::required_vars(&needs::manifests_of(&repos));
    let Some(database_path) = arguments.first().map(PathBuf::from) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    // `Database::open` führt Migrationen aus: gegen die Datenbank der App liefe das neben ihr her.
    if is_app_database(&database_path) {
        eprintln!(
            "Nur gegen eine Kopie: {} ist die Datenbank der App.",
            database_path.display()
        );
        return ExitCode::from(2);
    }
    let outcome = match (
        arguments.get(1).map(String::as_str),
        arguments.get(2),
        arguments.get(3),
    ) {
        (Some("complete"), Some(implementation_id), Some(station_id)) => {
            let Some(result) = arguments.get(4) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            let fix_needed: bool = arguments
                .get(5)
                .is_some_and(|flag: &String| flag == "--fix");
            complete(
                &database_path,
                implementation_id,
                station_id,
                result,
                fix_needed,
            )
        }
        (Some("create"), Some(session_id), Some(json_file)) => {
            create(&database_path, session_id, Path::new(json_file), &required)
        }
        (Some("show"), Some(implementation_id), None) => show(&database_path, implementation_id),
        (Some("report"), Some(implementation_id), None) => {
            inquiry_report(&database_path, implementation_id)
        }
        (Some("set-phases"), Some(implementation_id), Some(json_file)) => set_phases(
            &database_path,
            implementation_id,
            Path::new(json_file),
            &required,
        ),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match outcome {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            println!("FEHLER: {message}");
            ExitCode::from(1)
        }
    }
}

/// Nimmt alle `--repo <Ordner>` aus den Argumenten und gibt die Ordner zurück.
fn take_repos(arguments: &mut Vec<String>) -> Vec<PathBuf> {
    let mut repos: Vec<PathBuf> = Vec::new();
    while let Some(position) = arguments
        .iter()
        .position(|argument: &String| argument == "--repo")
    {
        arguments.remove(position);
        if position < arguments.len() {
            repos.push(PathBuf::from(arguments.remove(position)));
        }
    }
    repos
}

fn create(
    database_path: &Path,
    session_id: &str,
    json_file: &Path,
    required: &BTreeSet<String>,
) -> Result<String, String> {
    let json = fs::read_to_string(json_file)
        .map_err(|error| format!("{} nicht lesbar: {error}", json_file.display()))?;
    let input: CreateInput =
        serde_json::from_str(&json).map_err(|error| format!("Eingabe nicht lesbar: {error}"))?;
    check_length("name", input.name.trim(), 1, MAX_NAME_CHARS)?;
    let source = input.source.unwrap_or_default();
    check_length("source", source.trim(), 0, MAX_SOURCE_CHARS)?;
    if let Some(vars) = &input.vars {
        check_vars("vars", vars)?;
    }
    validate(&input.phases, &[], &check_context(&input.phases))?;
    required_vars::check(None, &vars_of(input.vars.as_ref()), &input.phases, required)?;
    let database = Database::open(database_path).map_err(|error| error.to_string())?;
    let id = database
        .with(|connection| {
            let Some(row) = sessions::load_active(connection)?
                .into_iter()
                .find(|row: &SessionRow| row.id == session_id)
            else {
                return Err(CommandError::Implementation(format!(
                    "Session {session_id} ist nicht aktiv oder unbekannt"
                )));
            };
            if let Some((_, running)) =
                implementations::unfinished_of_project(connection, &row.project_id)?
            {
                return Err(CommandError::Implementation(format!(
                    "Im Vorhaben läuft schon die Umsetzung „{running}“."
                )));
            }
            let (implementation, phases, stations) = new_rows(
                &row.project_id,
                session_id,
                &input.name,
                &source,
                &input.phases,
                vars_of(input.vars.as_ref()),
                now_ms(),
            );
            implementations::insert(connection, &implementation, &phases, &stations)?;
            Ok(implementation.id)
        })
        .map_err(|error| error.to_string())?;
    let view = view_of(&database, &id)?;
    let text = report::text(&view, now_ms(), false);
    Ok(format!(
        "Umsetzung {id} angelegt.\n\nPlan je Station:\n{}\n\nVars:\n{}\n\n{text}",
        station_plans(&view),
        vars_text(&view)
    ))
}

/// Was `validate` vom Rechner wissen muss; die App liest die Verfügbarkeit aus ihrem
/// Zwischenspeicher, das Prüfprogramm fragt direkt.
fn check_context(phases: &[PhaseInput]) -> StationCheckContext {
    let codex_available: bool = is_codex_account_usable(&CodexAccountService::new().load());
    let gemini_available: bool = is_gemini_account_usable(&GeminiAccountService::new().load());
    tools::check_context(
        phases,
        codex_available,
        &CodexService::new(),
        gemini_available,
        &GeminiService::new(),
    )
}

/// „Phase · Stufe · Betriebsart · Modell“ je Station; „erbt“ steht für keinen Plan-Wert.
fn station_plans(view: &ImplementationView) -> String {
    view.phases
        .iter()
        .flat_map(|phase: &PhaseView| {
            phase.stations.iter().map(move |station: &StationView| {
                let mode: String = station
                    .operating_mode
                    .map_or_else(|| "erbt".to_owned(), |mode| format!("{mode:?}"));
                let model: String = station
                    .model
                    .as_ref()
                    .map(|model| model.cli_id().to_owned())
                    .or_else(|| station.agent_model.clone())
                    .or_else(|| station.local_model.clone())
                    .unwrap_or_else(|| "erbt".to_owned());
                format!(
                    "  Phase {} · {} · Betriebsart {mode} · Modell {model}",
                    phase.key, station.stage
                )
            })
        })
        .collect::<Vec<String>>()
        .join("\n")
}

fn complete(
    database_path: &Path,
    implementation_id: &str,
    station_id: &str,
    result: &str,
    fix_needed: bool,
) -> Result<String, String> {
    let database = Database::open(database_path).map_err(|error| error.to_string())?;
    let before = view_of(&database, implementation_id)?;
    let (followups, hint) = plan_completion(&before, station_id, fix_needed)?;
    database
        .with(|connection| {
            implementations::complete_station_with_followups(
                connection,
                station_id,
                now_ms(),
                result,
                None,
                &followups,
            )
        })
        .map_err(|error| error.to_string())?;
    let after = view_of(&database, implementation_id)?;
    let startable: Vec<String> = after
        .phases
        .iter()
        .flat_map(|phase| phase.stations.iter().map(move |station| (phase, station)))
        .filter(|(_, station)| station.state == StationState::Ready)
        .map(|(phase, station)| format!("  Phase {} · {}", phase.key, station.stage))
        .collect();
    let hint_line = hint
        .map(|text: String| {
            format!(
                "
Hinweis: {text}"
            )
        })
        .unwrap_or_default();
    let next = if startable.is_empty() {
        "  (keine)".to_owned()
    } else {
        startable.join(
            "
",
        )
    };
    Ok(format!(
        "VORHER
{}

NACHHER
{}

Darf starten:
{next}{hint_line}",
        report::text(&before, now_ms(), false),
        report::text(&after, now_ms(), false),
    ))
}

/// Spielt eine Plan-Änderung gegen die Kopie ein und druckt Unterschiede sowie den Stand vorher
/// und nachher. Startet nichts.
fn set_phases(
    database_path: &Path,
    implementation_id: &str,
    json_file: &Path,
    required: &BTreeSet<String>,
) -> Result<String, String> {
    let json = fs::read_to_string(json_file)
        .map_err(|error| format!("{} nicht lesbar: {error}", json_file.display()))?;
    let input: SetPhasesInput =
        serde_json::from_str(&json).map_err(|error| format!("Eingabe nicht lesbar: {error}"))?;
    let database = Database::open(database_path).map_err(|error| error.to_string())?;
    let before = view_of(&database, implementation_id)?;
    validate(
        &input.phases,
        &changes::begun_keys(&before),
        &check_context(&input.phases),
    )?;
    let summary = changes::diff(&before, &input.phases)?;
    required_vars::check(Some(&before), &before.vars, &input.phases, required)?;
    let is_proposal: bool = before.phases.iter().any(changes::is_begun);
    let record = is_proposal.then(|| changes::Record {
        session_id: PROBE_SESSION.to_owned(),
        summary: summary.clone(),
    });
    let plan = changes::plan_change(&before, &input.phases, record.as_ref(), required);
    database
        .with(|connection| {
            implementations::replace_upcoming_phases(
                connection,
                implementation_id,
                &plan.removed_phase_ids,
                &plan.begun,
                &plan.phases,
                &plan.stations,
                plan.change.as_ref(),
            )
        })
        .map_err(|error| error.to_string())?;
    let after = view_of(&database, implementation_id)?;
    let effect = if is_proposal {
        "gilt sofort, vermerkt als „Plan geändert“"
    } else {
        "gilt sofort (noch keine Station gestartet), ohne Vermerk"
    };
    let counted_after = plan
        .change
        .as_ref()
        .map(|change| change.stations_after.to_string())
        .unwrap_or_else(|| "ohne Vermerk".to_owned());
    Ok(format!(
        "Neu: {}\nVorgezogen: {}\nEntfallen: {}\nGeändert: {}\nWirkung: {effect}\n\
         Stationen {} → {counted_after} (vermerkt), {} (gezählt)\n\nVORHER\n{}\n\nNACHHER\n{}",
        list_or_nothing(&summary.added),
        list_or_nothing(&summary.moved),
        list_or_nothing(&summary.removed),
        list_or_nothing(&summary.changed),
        before.stations_total,
        after.stations_total,
        plan_text(&before),
        plan_text(&after),
    ))
}

const PROBE_SESSION: &str = "implementation-probe";

fn list_or_nothing(keys: &[String]) -> String {
    if keys.is_empty() {
        return "nichts".to_owned();
    }
    keys.join(", ")
}

/// Je Station (ID, „Phase · Stufe · Zustand · ID-Anfang“) in Plan-Reihenfolge; der Zustand folgt
/// aus den Zeilen, weil ohne App keine Session lebt.
fn station_lines(view: &ImplementationView) -> Vec<(String, String)> {
    view.phases
        .iter()
        .flat_map(|phase: &PhaseView| {
            phase.stations.iter().map(move |station: &StationView| {
                let state = if station.completed_at.is_some() {
                    "fertig"
                } else if station.session_id.is_some() {
                    "begonnen"
                } else {
                    "offen"
                };
                let short_id: String = station.id.chars().take(8).collect();
                (
                    station.id.clone(),
                    format!(
                        "Phase {} · {} · {state} · {short_id}",
                        phase.key, station.stage
                    ),
                )
            })
        })
        .collect()
}

fn plan_text(view: &ImplementationView) -> String {
    station_lines(view)
        .into_iter()
        .map(|(_, line): (String, String)| format!("  {line}"))
        .collect::<Vec<String>>()
        .join("\n")
}

fn view_of(database: &Database, implementation_id: &str) -> Result<ImplementationView, String> {
    let stored: StoredImplementation = database
        .with(|connection| implementations::load(connection, implementation_id))
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("Umsetzung nicht gefunden: {implementation_id}"))?;
    Ok(build_view(
        &stored,
        &HashMap::new(),
        &HashMap::new(),
        &HashMap::new(),
        &HashMap::new(),
    ))
}

fn show(database_path: &Path, implementation_id: &str) -> Result<String, String> {
    let database = Database::open(database_path).map_err(|error| error.to_string())?;
    report_of(&database, implementation_id)
}

/// Der Lagebericht einer Rückfrage, wie die App ihn anhängt: „Ziel“ aus der README der Quelle,
/// relativ zum aktuellen Ordner; die Zahl der geänderten Dateien kennt nur die App.
fn inquiry_report(database_path: &Path, implementation_id: &str) -> Result<String, String> {
    let database = Database::open(database_path).map_err(|error| error.to_string())?;
    let view = view_of(&database, implementation_id)?;
    let folder = env::current_dir().map_err(|error| error.to_string())?;
    let roots = LinkRoots {
        relative_bases: vec![folder.clone()],
        allowed: vec![folder],
    };
    let extras = Extras {
        goal: report::goal_of(&view.source, &roots),
        changed_files: None,
    };
    Ok(report::text_with(&view, now_ms(), true, &extras))
}

fn report_of(database: &Database, implementation_id: &str) -> Result<String, String> {
    let view = view_of(database, implementation_id)?;
    Ok(format!(
        "{}\n\nVars:\n{}",
        report::text(&view, now_ms(), false),
        vars_text(&view)
    ))
}

/// Die Werte für die Stations-Skripte: je Zeile Umsetzung oder Phase, Schlüssel, Wert.
fn vars_text(view: &ImplementationView) -> String {
    let mut lines: Vec<String> = view
        .vars
        .iter()
        .map(|(key, value): (&String, &String)| format!("  Umsetzung · {key} = {value}"))
        .collect();
    for phase in &view.phases {
        lines.extend(phase.vars.iter().map(|(key, value): (&String, &String)| {
            format!("  Phase {} · {key} = {value}", phase.key)
        }));
    }
    if lines.is_empty() {
        return "  (leer)".to_owned();
    }
    lines.join("\n")
}

fn is_app_database(path: &Path) -> bool {
    let Some(profile) = env::var_os("USERPROFILE") else {
        return false;
    };
    let app_database = Path::new(&profile).join(".verwalter").join("verwalter.db");
    match (fs::canonicalize(path), fs::canonicalize(app_database)) {
        (Ok(given), Ok(app)) => given == app,
        _ => false,
    }
}
