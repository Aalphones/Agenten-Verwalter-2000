//! Rechnet den Verbrauchsbeleg einer Transkript-Datei und zeigt ihn an: Kopfzeile, eine Zeile je Thema,
//! auf Wunsch Markdown oder JSON. Aufruf: `cargo run --example consumption-probe -- <Transkript.jsonl> [--md kurz|voll] [--json]`.
//! Die Rechendauer in Millisekunden steht auf stderr.
use std::env;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use verwalter_lib::agents::claude::locate::find_claude;
use verwalter_lib::agents::claude::print::{
    OWN_RUN_TOOL_RETRO, OwnRun, PrintRequest, record_own_run, run_print,
};
use verwalter_lib::agents::event::ModelId;
use verwalter_lib::consumption::backfill::backfill_all;
use verwalter_lib::consumption::cache::ConsumptionCache;
use verwalter_lib::consumption::compare::compare;
use verwalter_lib::consumption::implementation::implementation_receipt;
use verwalter_lib::consumption::model::CompareFilter;
use verwalter_lib::consumption::receipt::receipt_from_transcript_with_own_runs;
use verwalter_lib::consumption::receipt_from_transcript;
use verwalter_lib::consumption::render::{
    Detail, format_percent, head_line, render_markdown, share_of, theme_line,
};
use verwalter_lib::consumption::summarize;
use verwalter_lib::db::Database;
use verwalter_lib::db::consumption::{list_marks, load_summaries};

const THEME_SUBS_SHOWN: usize = 4;

fn main() -> ExitCode {
    let mut path: Option<PathBuf> = None;
    let mut database_path: Option<PathBuf> = None;
    let mut session_id: Option<String> = None;
    let mut own_run = false;
    let mut cache_mode = false;
    let mut database_mode: Option<String> = None;
    let mut stage = "all".to_owned();
    let mut metric = "usd".to_owned();
    let mut markdown: Option<Detail> = None;
    let mut json = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "cache" => {
                cache_mode = true;
                path = args.next().map(PathBuf::from);
            }
            "own-run" => {
                own_run = true;
                database_path = args.next().map(PathBuf::from);
            }
            "backfill" | "compare" | "implementation" => {
                database_mode = Some(arg.clone());
                database_path = args.next().map(PathBuf::from);
            }
            "--stage" => stage = args.next().unwrap_or(stage),
            "--metric" => metric = args.next().unwrap_or(metric),
            "--db" => database_path = args.next().map(PathBuf::from),
            "--session" => session_id = args.next(),
            "--md" => {
                markdown = Some(if args.next().as_deref() == Some("voll") {
                    Detail::Full
                } else {
                    Detail::Short
                });
            }
            "--json" => json = true,
            other => path = Some(PathBuf::from(other)),
        }
    }
    if let Some(mode) = database_mode {
        let Some(database_path) = database_path else {
            eprintln!("Aufruf: consumption-probe {mode} <Datenbank-Kopie>");
            return ExitCode::from(2);
        };
        return database_probe(&mode, &database_path, &stage, &metric, path.as_deref());
    }
    if own_run {
        let Some(database_path) = database_path else {
            eprintln!("Aufruf: consumption-probe own-run <Datenbank-Kopie>");
            return ExitCode::from(2);
        };
        return own_run_probe(&database_path);
    }
    if cache_mode {
        let Some(path) = path else {
            eprintln!("Aufruf: consumption-probe cache <Transkript.jsonl>");
            return ExitCode::from(2);
        };
        return cache_probe(&path);
    }
    let Some(path) = path else {
        eprintln!(
            "Aufruf: consumption-probe <Transkript.jsonl> [--db <Kopie> --session <ID>] [--md kurz|voll] [--json]"
        );
        return ExitCode::from(2);
    };
    let started = Instant::now();
    let receipt_result = match (database_path, session_id) {
        (Some(database_path), Some(session_id)) => {
            if is_app_database(&database_path) {
                eprintln!(
                    "Nur gegen eine Datenbank-Kopie: {}",
                    database_path.display()
                );
                return ExitCode::from(2);
            }
            match Database::open(&database_path) {
                Ok(database) => {
                    receipt_from_transcript_with_own_runs(&database, &path, &session_id)
                }
                Err(error) => Err(error.to_string()),
            }
        }
        (None, None) => receipt_from_transcript(&path),
        _ => {
            eprintln!("--db und --session müssen zusammen angegeben werden.");
            return ExitCode::from(2);
        }
    };
    let receipt = match receipt_result {
        Ok(receipt) => receipt,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    eprintln!("Dauer: {} ms", started.elapsed().as_millis());
    if json {
        match serde_json::to_string_pretty(&receipt) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("JSON nicht erzeugbar: {error}");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    if let Some(detail) = markdown {
        println!("{}", render_markdown(&receipt, detail));
        return ExitCode::SUCCESS;
    }
    println!("{}", head_line(&receipt));
    for theme in &receipt.themes {
        println!("{}", theme_line(theme, receipt.usd, THEME_SUBS_SHOWN));
    }
    let share: f64 = receipt
        .themes
        .iter()
        .map(|theme| share_of(theme.usd, receipt.usd))
        .sum();
    println!("Summe Themen: {}", format_percent(share));
    ExitCode::SUCCESS
}

fn cache_probe(path: &Path) -> ExitCode {
    let cache = ConsumptionCache::default();
    let key = path.to_string_lossy();
    for pass in 1..=2 {
        let started = Instant::now();
        let result = cache.get_or_compute(&key, path, || summarize(path, "Session"));
        let elapsed = started.elapsed();
        match result {
            Ok((receipt, _)) => {
                if pass == 1 {
                    println!("{}", head_line(&receipt));
                }
                eprintln!("{pass}: {:.2} ms", elapsed.as_secs_f64() * 1000.0);
            }
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}

/// `backfill`, `compare` und `implementation` gegen eine Datenbank-Kopie. Die Umsetzungs-ID steht
/// bei `implementation` als letztes Wort im Aufruf (`path`).
fn database_probe(
    mode: &str,
    database_path: &Path,
    stage: &str,
    metric: &str,
    extra: Option<&Path>,
) -> ExitCode {
    if is_app_database(database_path) {
        eprintln!(
            "Nur gegen eine Datenbank-Kopie: {}",
            database_path.display()
        );
        return ExitCode::from(2);
    }
    let database = match Database::open(database_path) {
        Ok(database) => database,
        Err(error) => {
            eprintln!("Datenbank nicht geöffnet: {error}");
            return ExitCode::FAILURE;
        }
    };
    let started = Instant::now();
    let result = match mode {
        "backfill" => backfill_probe(&database, started),
        "compare" => compare_probe(&database, stage, metric),
        _ => match extra.and_then(Path::to_str) {
            Some(id) => implementation_probe(&database, id),
            None => {
                Err("Aufruf: consumption-probe implementation <Kopie> <Umsetzungs-ID>".to_owned())
            }
        },
    };
    eprintln!("Dauer: {} ms", started.elapsed().as_millis());
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn backfill_probe(database: &Database, started: Instant) -> Result<(), String> {
    let mut step = |done: u32, total: u32, id: &str| {
        println!("[{done}/{total}] {id}");
        let _ = std::io::stdout().flush();
    };
    let report = backfill_all(database, &mut step)?;
    println!(
        "fertig: {} Sessions in {} s",
        report.with_transcript,
        started.elapsed().as_secs()
    );
    println!(
        "neu {} · übersprungen {}",
        report.recomputed, report.skipped
    );
    Ok(())
}

fn compare_probe(database: &Database, stage: &str, metric: &str) -> Result<(), String> {
    let (summaries, marks) = database
        .with(|connection| Ok((load_summaries(connection)?, list_marks(connection)?)))
        .map_err(|error| error.to_string())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_millis() as f64);
    let filter = CompareFilter {
        stage: stage.to_owned(),
        ..CompareFilter::default()
    };
    let view = compare(&summaries, &marks, &filter, now);
    println!(
        "Sessions {} von {} · Summe {:.2} $ · Median {:.2} $ · Median je Aufruf {:.4} $ · Start {:.0} · Opus {:.0} %",
        view.sessions,
        view.total_sessions,
        view.kpis.usd_sum,
        view.kpis.median_usd,
        view.kpis.median_usd_per_call,
        view.kpis.median_start,
        view.kpis.opus_share * 100.0
    );
    if let Some(series) = view.series.iter().find(|series| series.metric == metric) {
        println!("Wochen ({metric}): Woche · n · p25 · Median · p75");
        for point in &series.points {
            println!(
                "  {} · {} · {:.3} · {:.3} · {:.3}",
                point.week_start, point.n, point.p25, point.median, point.p75
            );
        }
    }
    println!("Marken:");
    for mark in &view.marks {
        let effect = mark.effects.iter().find(|effect| effect.metric == metric);
        let text = effect.map_or_else(String::new, |effect| {
            format!(
                "{} ({}) → {} ({}) · {}",
                effect.before_median,
                effect.before_n,
                effect.after_median,
                effect.after_n,
                effect.delta.map_or_else(
                    || "–".to_owned(),
                    |delta| format!("{:+.0} %", delta * 100.0)
                )
            )
        });
        println!("  {} · {} · {} · {text}", mark.date, mark.kind, mark.label);
    }
    println!("Skills:");
    for skill in &view.skills {
        println!(
            "  {} · {} Ladungen · jetzt {:?} · vorher {:?} · geändert {:?}",
            skill.name, skill.loads_since, skill.now_tokens, skill.before_tokens, skill.changed
        );
    }
    Ok(())
}

fn implementation_probe(database: &Database, id: &str) -> Result<(), String> {
    let result = implementation_receipt(database, id)?;
    println!(
        "Umsetzung {id}: {:.2} $ · {} Aufrufe · Opus {:.0} %",
        result.usd,
        result.calls,
        result.opus_share * 100.0
    );
    for station in &result.stations {
        println!(
            "  {} · {} · {} · {:.2} $ · {} Aufrufe · Start {} · Spitze {} · {} · gegen Stufe {}",
            station.phase_key,
            station.stage,
            station.state,
            station.usd,
            station.calls,
            station.start_context,
            station.peak_context,
            station.top_theme.as_deref().unwrap_or("–"),
            station.vs_stage.map_or_else(
                || "–".to_owned(),
                |value| format!(
                    "{:+.0} %{}",
                    value * 100.0,
                    if station.vs_stage_high { " hoch" } else { "" }
                )
            )
        );
    }
    for stage in &result.stages {
        println!(
            "  Stufe {} · {} Stationen · {} Aufrufe · {:.2} $",
            stage.stage, stage.stations, stage.calls, stage.usd
        );
    }
    for run in &result.own_runs {
        println!(
            "  Lauf {} · {} · {} Läufe · {:?} $",
            run.purpose, run.model, run.runs, run.usd
        );
    }
    Ok(())
}

fn own_run_probe(database_path: &Path) -> ExitCode {
    if is_app_database(database_path) {
        eprintln!(
            "Nur gegen eine Datenbank-Kopie: {}",
            database_path.display()
        );
        return ExitCode::from(2);
    }
    let database = match Database::open(database_path) {
        Ok(database) => database,
        Err(error) => {
            eprintln!("Datenbank nicht geöffnet: {error}");
            return ExitCode::FAILURE;
        }
    };
    let Some(exe) = find_claude() else {
        eprintln!("Claude nicht gefunden");
        return ExitCode::FAILURE;
    };
    let schema = r#"{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"],"additionalProperties":false}"#;
    let request = PrintRequest {
        model: ModelId::Haiku,
        system_prompt: "Antworte kurz im vorgegebenen JSON-Schema.",
        json_schema: schema,
        input: "Bestätige die Ausführung mit ok=true.",
        local: None,
        leading_args: &[],
        codex: None,
        cancel: None,
    };
    let started = Instant::now();
    let result = run_print(
        &exe,
        Path::new("."),
        &request,
        std::time::Duration::from_secs(90),
    );
    let usage = result
        .as_ref()
        .ok()
        .and_then(|answer| answer.usage.as_ref());
    let ok = result.as_ref().is_ok_and(|answer| answer.error.is_none());
    let model = usage.map_or_else(
        || ModelId::Haiku.cli_id().to_owned(),
        |usage| usage.model.clone(),
    );
    let input = usage.map_or(0, |usage| usage.input);
    let cache_write = usage.map_or(0, |usage| usage.cache_write);
    let cache_read = usage.map_or(0, |usage| usage.cache_read);
    let output = usage.map_or(0, |usage| usage.output);
    let usd = usage.and_then(|usage| usage.usd);
    let run = OwnRun {
        purpose: OWN_RUN_TOOL_RETRO,
        session_id: None,
        project_id: None,
        implementation_id: None,
        phase_key: None,
    };
    if let Err(error) = record_own_run(&database, &run, usage, ModelId::Haiku.cli_id(), ok, false) {
        eprintln!("Lauf nicht gespeichert: {error}");
        return ExitCode::FAILURE;
    }
    eprintln!("Dauer: {} ms", started.elapsed().as_millis());
    match result {
        Ok(answer) if answer.error.is_none() => {
            println!(
                "Lauf gespeichert · Modell {model} · Eingabe {input} · Cache schreiben {cache_write} · Cache lesen {cache_read} · Ausgabe {output} · Betrag {} · ok 1",
                usd.map_or_else(|| "keiner".to_owned(), |usd| format!("{usd:.6} $"))
            );
            println!("Antwort: {}", answer.structured);
            ExitCode::SUCCESS
        }
        Ok(answer) => {
            eprintln!(
                "Lauf gespeichert · ok 0 · {}",
                answer.error.unwrap_or_default()
            );
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("Lauf gespeichert · ok 0 · {error}");
            ExitCode::FAILURE
        }
    }
}

fn is_app_database(path: &Path) -> bool {
    let Some(home) = env::var_os("USERPROFILE") else {
        return false;
    };
    let app_database = PathBuf::from(home).join(".verwalter").join("verwalter.db");
    match (path.canonicalize(), app_database.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}
