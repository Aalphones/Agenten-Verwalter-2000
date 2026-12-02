//! Rechnet den Verbrauchsbeleg einer Transkript-Datei und zeigt ihn an: Kopfzeile, eine Zeile je Thema,
//! auf Wunsch Markdown oder JSON. Aufruf: `cargo run --example consumption-probe -- <Transkript.jsonl> [--md kurz|voll] [--json]`.
//! Die Rechendauer in Millisekunden steht auf stderr.
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use verwalter_lib::consumption::receipt_from_transcript;
use verwalter_lib::consumption::render::{
    Detail, format_percent, head_line, render_markdown, share_of, theme_line,
};

const THEME_SUBS_SHOWN: usize = 4;

fn main() -> ExitCode {
    let mut path: Option<PathBuf> = None;
    let mut markdown: Option<Detail> = None;
    let mut json = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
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
    let Some(path) = path else {
        eprintln!("Aufruf: consumption-probe <Transkript.jsonl> [--md kurz|voll] [--json]");
        return ExitCode::from(2);
    };
    let started = Instant::now();
    let receipt = match receipt_from_transcript(&path) {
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
