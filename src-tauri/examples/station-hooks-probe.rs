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

use verwalter_lib::station_hooks::{self, HookContext, HookPoint, RunOptions};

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
    let arguments = match parse(std::env::args().skip(1).collect()) {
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
