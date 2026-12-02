//! `run`-Schritte: Programm direkt starten, nie über eine Shell, mit Zeitlimit.
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use super::Failure;
use crate::processes::hide_console;
use crate::standalone::tools::shell::{self, Waited};

const STDERR_TAIL_LINES: usize = 20;
/// So lange warten wir nach Prozessende auf den Rest der Ausgabe: hält ein abgespaltener
/// Enkel die Leitung offen, endet das Lesen sonst nie.
const READER_GRACE: Duration = Duration::from_secs(2);
const BASH_NAME: &str = "bash";

/// Stdout bei Exit 0, sonst der Fehlschlag mit den letzten Zeilen stderr.
pub fn run_program(
    argv: &[String],
    folder: &Path,
    environment: &[(String, String)],
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<String, Failure> {
    let mut command = command_for(argv);
    command
        .current_dir(folder)
        .envs(
            environment
                .iter()
                .map(|(key, value): &(String, String)| (key, value)),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console(&mut command);
    let mut child: Child = command.spawn().map_err(|error| Failure {
        reason: format!("startet nicht: {error}"),
        detail: String::new(),
    })?;
    let stdout_reader = child.stdout.take().map(spawn_reader);
    let stderr_reader = child.stderr.take().map(spawn_reader);
    let waited = shell::wait_for(&mut child, timeout, cancel);
    let stdout = stdout_reader.map(collect).unwrap_or_default();
    let stderr = stderr_reader.map(collect).unwrap_or_default();
    match waited {
        Waited::Exited(0) => Ok(normalized(&stdout)),
        Waited::Exited(code) => Err(Failure {
            reason: format!("Exit {code}"),
            detail: tail_lines(&normalized(&stderr), STDERR_TAIL_LINES),
        }),
        Waited::TimedOut => Err(Failure {
            reason: format!("Zeitlimit {} s", timeout.as_secs()),
            detail: tail_lines(&normalized(&stderr), STDERR_TAIL_LINES),
        }),
        Waited::Cancelled => Err(Failure {
            reason: "abgebrochen".to_owned(),
            detail: String::new(),
        }),
    }
}

/// Unter Windows liegt `bash.exe` von WSL vor Git Bash im Suchpfad; die kennt keine Windows-Pfade.
fn command_for(argv: &[String]) -> Command {
    let program = &argv[0];
    let is_bash = program == BASH_NAME || program == "bash.exe";
    if cfg!(windows)
        && is_bash
        && let Ok(git_bash) = shell::bash_path()
    {
        let mut command = Command::new(git_bash);
        command.args(&argv[1..]);
        return command;
    }
    let mut command = Command::new(program);
    command.args(&argv[1..]);
    command
}

fn spawn_reader(mut stream: impl Read + Send + 'static) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        let _ = sender.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    receiver
}

fn collect(reader: Receiver<String>) -> String {
    reader.recv_timeout(READER_GRACE).unwrap_or_default()
}

fn normalized(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn tail_lines(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text.trim_end().lines().collect();
    let start = lines.len().saturating_sub(count);
    lines[start..].join("\n")
}
