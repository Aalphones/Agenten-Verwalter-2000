//! Druckt das Anweisungspaket, das eine Übersetzer-Betriebsart bekommt: Codex als
//! `developerInstructions`, Gemini als Zusatz zum Systemprompt. Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example codex-instructions-probe --
//! <Arbeitsordner> [--agent codex|gemini] [--add-dir <Ordner> …] [--full]`. Weitere Argumente gehen
//! an den Übersetzer, wie der Verwalter sie ihm gibt (`--append-system-prompt <Text>`,
//! `--settings <JSON>`).
//! Ohne `--full` stehen Größe und Abschnittsköpfe auf stdout; mit `--full` steht dort nur das ganze
//! Paket (zum Umleiten in eine Datei) und die Übersicht auf stderr. Kein Zugriff auf Datenbank oder
//! Netz.
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use verwalter_lib::standalone::args::{self, AgentArgs};
use verwalter_lib::standalone::prompt::estimated_tokens;
use verwalter_lib::{codex, gemini};

const USAGE: &str = "Aufruf: codex-instructions-probe <Arbeitsordner> [--agent codex|gemini] \
     [--add-dir <Ordner> …] [--full]";
const FULL_FLAG: &str = "--full";
const AGENT_FLAG: &str = "--agent";
/// Pflichtargumente der Übersetzer-Argumente, die am Paket nichts ändern.
const REQUIRED_ARGUMENTS: [&str; 4] = ["--model", "", "--session-id", "probe"];

fn main() -> ExitCode {
    let mut arguments: Vec<String> = env::args().skip(1).collect();
    let is_full = arguments
        .iter()
        .any(|argument: &String| argument == FULL_FLAG);
    arguments.retain(|argument: &String| argument != FULL_FLAG);
    let is_gemini = match take_agent(&mut arguments).as_deref() {
        None | Some("codex") => false,
        Some("gemini") => true,
        Some(_) => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if arguments
        .first()
        .is_none_or(|first: &String| first.starts_with("--"))
    {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let cwd = PathBuf::from(arguments.remove(0));
    if !cwd.is_dir() {
        eprintln!("FEHLER kein Ordner: {}", cwd.display());
        return ExitCode::from(1);
    }
    let parsed = match translator_arguments(arguments) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("FEHLER {error}");
            return ExitCode::from(2);
        }
    };
    let Some(home) = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")) else {
        eprintln!("FEHLER Benutzerordner unbekannt");
        return ExitCode::from(1);
    };
    let home = PathBuf::from(home);
    let (package, sections): (Option<String>, Vec<String>) = if is_gemini {
        (
            Some(gemini::instructions::package(&parsed, &cwd, &home)),
            gemini::instructions::sections(&parsed, &cwd, &home),
        )
    } else {
        (
            codex::instructions::developer_instructions(&parsed, &cwd, &home),
            codex::instructions::sections(&parsed, &cwd, &home),
        )
    };
    let Some(package) = package else {
        eprintln!("kein Paket: nichts liegt vor");
        return ExitCode::SUCCESS;
    };
    let mut summary: Vec<String> = vec![format!(
        "{} Bytes · etwa {} Tokens",
        package.len(),
        estimated_tokens(&package)
    )];
    for section in sections {
        let heading = section.lines().next().unwrap_or_default();
        summary.push(format!("{:>7} Bytes  {heading}", section.len()));
    }
    let summary = summary.join("\n");
    if !is_full {
        println!("{summary}");
        return ExitCode::SUCCESS;
    }
    eprintln!("{summary}");
    match io::stdout().write_all(package.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("FEHLER Ausgabe: {error}");
            ExitCode::from(1)
        }
    }
}

/// Nimmt `--agent <Name>` aus den Argumenten; ein fehlender Name gilt als unbekannt.
fn take_agent(arguments: &mut Vec<String>) -> Option<String> {
    let at = arguments
        .iter()
        .position(|argument: &String| argument == AGENT_FLAG)?;
    arguments.remove(at);
    if at < arguments.len() {
        Some(arguments.remove(at))
    } else {
        Some(String::new())
    }
}

fn translator_arguments(given: Vec<String>) -> Result<AgentArgs, String> {
    let mut arguments: Vec<String> = REQUIRED_ARGUMENTS.map(str::to_owned).to_vec();
    arguments.extend(given);
    args::parse(&arguments)
}
