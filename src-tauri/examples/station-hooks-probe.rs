//! Prüfprogramm für die Stations-Skripte eines Repositories (`.verwalter/stationen.json`).
//!
//! Aufruf:
//!   station-hooks-probe <Repo-Ordner> <start|gate|abschluss> [--stage <Stufe>] [--var k=v …]
//!     [--source <Quelle>] [--result <Text>] [--bericht-datei <Datei>] [--dry] [--nur <Schrittname>]
//!
//! Druckt den Ausgabe-Block und `failed=<bool>`. `--dry` druckt je Schritt den aufgelösten Aufruf
//! (argv bzw. `server.tool` mit Argumenten), ohne etwas auszuführen. Ohne `--dry` laufen die
//! Programme und rufen echte MCP-Server — Schreib-Werkzeuge nur mit `--dry`.
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use verwalter_lib::db::{Database, station_hook_runs};
use verwalter_lib::implementation::now_ms;
use verwalter_lib::station_hooks::{self, HookContext, HookPoint, RunOptions, needs};

const MS_PER_DAY: f64 = 86_400_000.0;

struct Arguments {
    folder: PathBuf,
    point: HookPoint,
    stage: String,
    source: String,
    vars: BTreeMap<String, String>,
    result: Option<String>,
    bericht: Option<String>,
    options: RunOptions,
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.first().map(String::as_str) == Some("stats") {
        return print_stats(&raw[1..]);
    }
    let arguments = match parse(raw) {
        Ok(arguments) => arguments,
        Err(message) => {
            eprintln!("{message}");
            eprintln!(
                "Aufruf: station-hooks-probe <Repo-Ordner> <start|gate|abschluss> [--stage <s>] \
                 [--var k=v …] [--source <s>] [--result <Text>] [--bericht-datei <Datei>] \
                 [--dry] [--nur <Schrittname>]"
            );
            return ExitCode::FAILURE;
        }
    };
    let repo_name = arguments.folder.file_name().map_or_else(
        || "repo".to_owned(),
        |name| name.to_string_lossy().into_owned(),
    );
    let context = HookContext {
        repos: vec![(repo_name, arguments.folder.clone())],
        workspace: arguments.folder.clone(),
        source: arguments.source,
        implementation: "probe".to_owned(),
        phase_key: "phase-1".to_owned(),
        phase_title: "Probe".to_owned(),
        stage: arguments.stage,
        vars: arguments.vars,
        result: arguments.result,
        bericht: arguments.bericht,
    };
    let report = station_hooks::run_hook_with(arguments.point, &context, &arguments.options);
    if report.text.is_empty() {
        println!("(kein Schritt)");
    } else {
        println!("{}", report.text);
    }
    println!("failed={}", report.failed);
    let required = needs::required_vars(&needs::manifests_of(std::slice::from_ref(
        &arguments.folder,
    )));
    if !required.is_empty() {
        let names: Vec<String> = required.into_iter().collect();
        println!("required_vars={}", names.join(", "));
    }
    if !report.bericht_steps.is_empty() {
        println!("bericht_steps={}", report.bericht_steps.join(", "));
    }
    for run in &report.runs {
        println!(
            "# {} · {}: {:?} {} ms, {} Zeichen{}",
            run.repo,
            run.step,
            run.outcome,
            run.duration_ms,
            run.output_chars,
            run.reason
                .as_ref()
                .map_or_else(String::new, |reason: &String| format!(", {reason}"))
        );
    }
    ExitCode::SUCCESS
}

/// `stats <Datenbank-Kopie> [--tage <n>]`: das Laufprotokoll je Repo · Hook · Schritt. Öffnet die
/// Datei wie die App (inklusive Migrationen) — nur an einer Kopie benutzen.
fn print_stats(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("Aufruf: station-hooks-probe stats <Datenbank-Kopie> [--tage <n>]");
        return ExitCode::FAILURE;
    };
    let mut days: f64 = 0.0;
    if args.get(1).map(String::as_str) == Some("--tage") {
        match args
            .get(2)
            .and_then(|text: &String| text.parse::<f64>().ok())
        {
            Some(value) => days = value,
            None => {
                eprintln!("--tage braucht eine Zahl");
                return ExitCode::FAILURE;
            }
        }
    }
    let since_ms = if days > 0.0 {
        now_ms() - days * MS_PER_DAY
    } else {
        0.0
    };
    let database = match Database::open(&PathBuf::from(path)) {
        Ok(database) => database,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let stats = match database.with(|connection| station_hook_runs::stats(connection, since_ms)) {
        Ok(stats) => stats,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if stats.is_empty() {
        println!("(keine Läufe)");
    }
    for entry in stats {
        println!(
            "{} · {} · {}: {} Läufe, {} gescheitert, {} übersprungen, Median {} ms, letzter Lauf {:.0}",
            entry.repo,
            entry.hook,
            entry.step,
            entry.runs,
            entry.failed,
            entry.skipped,
            entry.median_ms,
            entry.last_at
        );
    }
    ExitCode::SUCCESS
}

fn parse(mut args: Vec<String>) -> Result<Arguments, String> {
    if args.len() < 2 {
        return Err("Repo-Ordner und Hook-Punkt fehlen".to_owned());
    }
    let rest = args.split_off(2);
    let folder = PathBuf::from(&args[0]);
    let point = HookPoint::parse(&args[1]).ok_or_else(|| {
        format!(
            "Unbekannter Hook-Punkt: {} (start, gate, abschluss)",
            args[1]
        )
    })?;
    let mut arguments = Arguments {
        folder,
        point,
        stage: "Umsetzung".to_owned(),
        source: "probe".to_owned(),
        vars: BTreeMap::new(),
        result: None,
        bericht: None,
        options: RunOptions::default(),
    };
    let mut iterator = rest.into_iter();
    while let Some(flag) = iterator.next() {
        let mut value = |name: &str| -> Result<String, String> {
            iterator
                .next()
                .ok_or_else(|| format!("{name} braucht einen Wert"))
        };
        match flag.as_str() {
            "--dry" => arguments.options.dry = true,
            "--stage" => arguments.stage = value("--stage")?,
            "--source" => arguments.source = value("--source")?,
            "--result" => arguments.result = Some(value("--result")?),
            "--nur" => arguments.options.only = Some(value("--nur")?),
            "--var" => {
                let pair = value("--var")?;
                let (key, text) = pair
                    .split_once('=')
                    .ok_or_else(|| format!("--var erwartet k=v, nicht {pair}"))?;
                arguments.vars.insert(key.to_owned(), text.to_owned());
            }
            "--bericht-datei" => {
                let path = value("--bericht-datei")?;
                let text = fs::read_to_string(&path).map_err(|error| format!("{path}: {error}"))?;
                arguments.bericht = Some(text);
            }
            other => return Err(format!("Unbekannte Option: {other}")),
        }
    }
    Ok(arguments)
}
