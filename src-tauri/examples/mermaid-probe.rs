//! Fährt die Fallliste `src/report/mermaid_cases.txt` gegen die Prüfung beim Einreichen
//! (`report::mermaid_check`, ADR 077). Verglichen wird die Spalte `kern`; die Spalte `zeichnen`
//! prüft `scripts/mermaid-probe.mjs`. Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example mermaid-probe -- src-tauri/src/report/mermaid_cases.txt`
//! Fehler als `FEHLER: <Satz>`.
use std::env;
use std::fs;
use std::process::ExitCode;

use verwalter_lib::report::mermaid_check;

const USAGE: &str = "Aufruf: mermaid-probe <Fallliste>";
const HEADER_MARK: &str = "=== ";
const PASSED: &str = "durch";
const REJECTED: &str = "abgewiesen";

struct Case {
    name: String,
    expected: String,
    code: String,
}

/// `=== <name> | kern: <soll> | zeichnen: <soll>`
fn parse_header(header: &str) -> Result<Case, String> {
    let mut fields = header.split(" | ");
    let name: &str = fields.next().unwrap_or_default().trim();
    let expected: Option<&str> = fields
        .find_map(|field: &str| field.trim().strip_prefix("kern:"))
        .map(str::trim);
    match expected {
        Some(value @ (PASSED | REJECTED)) => Ok(Case {
            name: name.to_string(),
            expected: value.to_string(),
            code: String::new(),
        }),
        _ => Err(format!("Kopfzeile ohne gültiges „kern:“: {header}")),
    }
}

fn parse_cases(text: &str) -> Result<Vec<Case>, String> {
    let mut cases: Vec<Case> = Vec::new();
    for line in text.lines() {
        if let Some(header) = line.strip_prefix(HEADER_MARK) {
            cases.push(parse_header(header)?);
            continue;
        }
        let Some(case) = cases.last_mut() else {
            return Err("Text vor der ersten Kopfzeile.".to_string());
        };
        case.code.push_str(line);
        case.code.push('\n');
    }
    if cases.is_empty() {
        return Err("Keine Fälle gefunden.".to_string());
    }
    Ok(cases)
}

/// Die Zahl der Abweichungen.
fn run() -> Result<usize, String> {
    let path: String = env::args().nth(1).ok_or_else(|| USAGE.to_string())?;
    let text: String = fs::read_to_string(&path)
        .map_err(|error: std::io::Error| format!("{path} ist nicht lesbar: {error}"))?;
    let cases: Vec<Case> = parse_cases(&text)?;
    let mut deviations: usize = 0;
    for (index, case) in cases.iter().enumerate() {
        let actual: &str = if mermaid_check::problems(&case.code).is_empty() {
            PASSED
        } else {
            REJECTED
        };
        if actual != case.expected {
            deviations += 1;
        }
        println!(
            "[{}/{}] {}: soll {} ist {actual}",
            index + 1,
            cases.len(),
            case.name,
            case.expected
        );
    }
    println!("{deviations} Abweichungen");
    Ok(deviations)
}

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(message) => {
            println!("FEHLER: {message}");
            ExitCode::FAILURE
        }
    }
}
