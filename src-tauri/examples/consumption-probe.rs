//! Rechnet den Verbrauchsbeleg einer Transkript-Datei und zeigt ihn an: Kopfzeile, eine Zeile je Thema,
//! auf Wunsch Markdown oder JSON. Aufruf: `cargo run --example consumption-probe -- <Transkript.jsonl> [--md kurz|voll] [--json]`.
//! Die Rechendauer in Millisekunden steht auf stderr.
use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use verwalter_lib::agents::claude::locate::find_claude;
use verwalter_lib::agents::claude::print::{
    OWN_RUN_TOOL_RETRO, OwnRun, PrintRequest, record_own_run, run_print,
};
use verwalter_lib::agents::event::ModelId;
use verwalter_lib::consumption::receipt::receipt_from_transcript_with_own_runs;
use verwalter_lib::consumption::receipt_from_transcript;
use verwalter_lib::consumption::render::{
    Detail, format_percent, head_line, render_markdown, share_of, theme_line,
};
use verwalter_lib::db::Database;

const THEME_SUBS_SHOWN: usize = 4;

fn main() -> ExitCode {
    let mut path: Option<PathBuf> = None;
    let mut database_path: Option<PathBuf> = None;
    let mut session_id: Option<String> = None;
    let mut own_run = false;
    let mut markdown: Option<Detail> = None;
    let mut json = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "own-run" => {
                own_run = true;
                database_path = args.next().map(PathBuf::from);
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
    if own_run {
        let Some(database_path) = database_path else {
            eprintln!("Aufruf: consumption-probe own-run <Datenbank-Kopie>");
            return ExitCode::from(2);
        };
        return own_run_probe(&database_path);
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
