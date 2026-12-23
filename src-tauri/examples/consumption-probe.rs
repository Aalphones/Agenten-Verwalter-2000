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
use verwalter_lib::consumption::model::{CompareFilter, WhatIfRequest};
use verwalter_lib::consumption::receipt::receipt_from_transcript_with_own_runs;
use verwalter_lib::consumption::receipt_from_transcript;
use verwalter_lib::consumption::render::{
    Detail, format_percent, head_line, render_markdown, share_of, theme_line,
};
use verwalter_lib::consumption::summarize;
use verwalter_lib::db::Database;
use verwalter_lib::db::consumption::{list_marks, load_summaries, load_summaries_light};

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
    let mut model: Option<String> = None;
    let mut base_minus: Option<u32> = None;
    let mut days: Option<u32> = None;
    let mut range_days: Option<i64> = None;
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
            "backfill" | "compare" | "implementation" | "quota" | "whatif" | "rules"
            | "context" | "kpis" => {
                database_mode = Some(arg.clone());
                database_path = args.next().map(PathBuf::from);
            }
            "--stage" => stage = args.next().unwrap_or(stage),
            "--metric" => metric = args.next().unwrap_or(metric),
            "--model" => model = args.next(),
            "--base-minus" => base_minus = args.next().and_then(|v| v.parse().ok()),
            "--days" => {
                let value = args.next();
                days = value.as_ref().and_then(|v| v.parse().ok());
                range_days = value.as_ref().and_then(|v| v.parse().ok());
            }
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
        return database_probe(
            &mode,
            &database_path,
            DatabaseProbeOptions {
                stage: &stage,
                metric: &metric,
                extra: path.as_deref(),
                base_minus,
                model,
                days,
                range_days,
            },
        );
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
struct DatabaseProbeOptions<'a> {
    stage: &'a str,
    metric: &'a str,
    extra: Option<&'a Path>,
    base_minus: Option<u32>,
    model: Option<String>,
    days: Option<u32>,
    range_days: Option<i64>,
}

fn database_probe(mode: &str, database_path: &Path, options: DatabaseProbeOptions<'_>) -> ExitCode {
    let DatabaseProbeOptions {
        stage,
        metric,
        extra,
        base_minus,
        model,
        days,
        range_days,
    } = options;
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
        "quota" => quota_probe(&database, days.unwrap_or(30)),
        "whatif" => whatif_probe(&database, stage, base_minus, model, days.unwrap_or(14)),
        "rules" => rules_probe(&database, days.unwrap_or(30)),
        "kpis" => kpis_probe(&database, range_days),
        "context" => match extra.and_then(Path::to_str) {
            Some(id) => context_probe(&database, id),
            None => Err("Aufruf: consumption-probe context <Kopie> <Session-ID>".to_owned()),
        },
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

fn kpis_probe(database: &Database, requested: Option<i64>) -> Result<(), String> {
    let days = verwalter_lib::consumption::kpis::range_days(requested)?;
    let text = verwalter_lib::consumption::kpis::consumption_kpis(database, days, now_ms())?;
    println!("{text}");
    eprintln!("Zeilen: {}", text.lines().count());
    Ok(())
}

fn quota_probe(database: &Database, days: u32) -> Result<(), String> {
    let since = now_ms() - f64::from(days) * 86_400_000.0;
    let (samples, summaries) = database
        .with(|connection| {
            Ok((
                verwalter_lib::db::quota::samples_since(connection, since)?,
                load_summaries_light(connection)?,
            ))
        })
        .map_err(|error| error.to_string())?;
    print!(
        "{}",
        verwalter_lib::consumption::quota::render_quota(
            &verwalter_lib::consumption::quota::quota_windows(&samples, &summaries),
            days,
            20_000
        )
    );
    Ok(())
}

fn whatif_probe(
    database: &Database,
    stage: &str,
    base_minus: Option<u32>,
    model: Option<String>,
    days: u32,
) -> Result<(), String> {
    let summaries = database
        .with(|connection| load_summaries(connection))
        .map_err(|error| error.to_string())?;
    let request = WhatIfRequest {
        base_minus_tokens: base_minus,
        stage: (stage != "all").then(|| stage.to_owned()),
        model,
        range_days: days,
    };
    let result = verwalter_lib::consumption::whatif::whatif(&summaries, &request, now_ms());
    println!(
        "Sessions: {}\nIst-Betrag: {:.2} $\nErsparnis: {:.2} $ ({:.1} %)\nMethode: {}",
        result.sessions,
        result.usd,
        result.saving_usd,
        result.saving_share * 100.0,
        result.method
    );
    Ok(())
}

fn rules_probe(database: &Database, days: u32) -> Result<(), String> {
    let since = now_ms() - f64::from(days) * 86_400_000.0;
    let (summaries, repositories) = database
        .with(|connection| {
            Ok((
                load_summaries_light(connection)?,
                verwalter_lib::db::session_repositories::paths_in_range(connection, since)?,
            ))
        })
        .map_err(|error| error.to_string())?;
    let roots = rule_roots(repositories);
    let inventory =
        verwalter_lib::consumption::rules::rule_inventory(&summaries, &roots, days, now_ms());
    for item in inventory.costs {
        println!(
            "{} · {} Ladungen · {} Tokens/Ladung · {:.4} $ · {:.1} %",
            item.key,
            item.loads,
            item.tokens_per_load,
            item.usd,
            item.share * 100.0
        );
    }
    for (key, bytes) in inventory.unused {
        println!("ohne Ladung · {key} · {bytes} Bytes");
    }
    Ok(())
}

fn rule_roots(repositories: Vec<PathBuf>) -> Vec<(String, u32)> {
    let mut roots = Vec::new();
    if let Some(home) = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")) {
        let home = PathBuf::from(home);
        collect_rules(&home.join(".claude/skills"), &mut roots, true);
        collect_rules(&home.join(".claude/knowledge/topics"), &mut roots, false);
    }
    for repo in repositories {
        collect_rules(&repo.join(".claude/skills"), &mut roots, true);
        collect_rules(&repo.join("docs/conventions"), &mut roots, false);
    }
    roots.sort_by(|a, b| a.0.cmp(&b.0));
    roots.dedup_by(|a, b| a.0 == b.0);
    roots
}

fn collect_rules(path: &Path, out: &mut Vec<(String, u32)>, skills: bool) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let file_type = match entry.file_type() {
            Ok(value) => value,
            Err(_) => continue,
        };
        let path = entry.path();
        if file_type.is_dir() {
            collect_rules(&path, out, skills);
            continue;
        }
        if !file_type.is_file()
            || !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            continue;
        }
        let key = if skills
            && path
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("SKILL.md"))
        {
            path.parent()
                .and_then(Path::file_name)
                .map(|name| format!("Skill:{}", name.to_string_lossy()))
        } else {
            Some(path.to_string_lossy().replace('\\', "/").to_lowercase())
        };
        if let Some(key) = key {
            out.push((
                key,
                u32::try_from(entry.metadata().map_or(0, |m| m.len())).unwrap_or(u32::MAX),
            ));
        }
    }
}

fn context_probe(database: &Database, session_id: &str) -> Result<(), String> {
    let (workspace, repositories, previous) = database
        .with(|connection| {
            let workspace: Option<String> = connection
                .query_row(
                    "SELECT workspace_dir FROM sessions WHERE id = ?1",
                    [session_id],
                    |row| row.get(0),
                )
                .map_err(verwalter_lib::error::CommandError::from)?;
            let workspace = workspace.ok_or_else(|| {
                verwalter_lib::error::CommandError::Internal(
                    "Session hat keinen gespeicherten Arbeitsordner".to_owned(),
                )
            })?;
            let repositories =
                verwalter_lib::db::session_repositories::load(connection, session_id)?;
            let previous = verwalter_lib::db::consumption::last_probe(connection, &workspace)?;
            Ok((PathBuf::from(workspace), repositories, previous))
        })
        .map_err(|error| error.to_string())?;
    let probe =
        verwalter_lib::consumption::probe::run_context_probe(&workspace, &repositories, None)?;
    println!("Startkontext: {} Tokens", probe.total);
    if let Some(old) = &previous {
        println!(
            "Vorher: {} Tokens · Änderung {:+}",
            old.total,
            i64::from(probe.total) - i64::from(old.total)
        );
    }
    for (name, value) in &probe.categories {
        println!(
            "Kategorie · {name} · {value}{}",
            probe_delta(&previous.as_ref().map(|p| &p.categories), name, *value)
        );
    }
    for (name, value) in &probe.files {
        println!(
            "Datei · {name} · {value}{}",
            probe_delta(&previous.as_ref().map(|p| &p.files), name, *value)
        );
    }
    for (name, value) in &probe.skills {
        println!(
            "Skill · {name} · {value}{}",
            probe_delta(&previous.as_ref().map(|p| &p.skills), name, *value)
        );
    }
    database
        .with(|connection| verwalter_lib::db::consumption::insert_probe(connection, &probe))
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn probe_delta(previous: &Option<&Vec<(String, u32)>>, name: &str, value: u32) -> String {
    previous
        .as_ref()
        .and_then(|rows| rows.iter().find(|(old, _)| old == name))
        .map_or_else(String::new, |(_, old)| {
            format!(" ({:+})", i64::from(value) - i64::from(*old))
        })
}

fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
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
        translator: None,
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
