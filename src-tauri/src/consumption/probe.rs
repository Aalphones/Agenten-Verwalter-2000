//! Erfasst den Startkontext mit derselben CLI-Umgebung wie eine Station.
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::model::ContextProbe;
use crate::agents::claude::locate::find_claude;
use crate::agents::claude::process::STATION_DISALLOWED_TOOLS;
use crate::worktrees::{SessionRepository, WorktreeCheck};

const TIMEOUT: Duration = Duration::from_secs(90);

pub fn run_context_probe(
    workspace: &Path,
    repositories: &[SessionRepository],
    label: Option<String>,
) -> Result<ContextProbe, String> {
    let exe = find_claude().ok_or_else(|| "Claude-Kommandozeile nicht gefunden".to_owned())?;
    let mut command = Command::new(exe);
    command
        .args([
            "-p",
            "/context",
            "--model",
            "haiku",
            "--settings",
            r#"{"outputStyle":"station"}"#,
            "--no-session-persistence",
        ])
        .current_dir(workspace)
        .env("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for check in crate::worktrees::ensure(workspace, repositories) {
        if let WorktreeCheck::Ready(path) = check {
            command.arg("--add-dir").arg(path);
        }
    }
    command
        .arg("--disallowedTools")
        .arg(STATION_DISALLOWED_TOOLS.join(","));
    let mut child = command
        .spawn()
        .map_err(|error| format!("Kontext-Probe startet nicht: {error}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Kontext-Probe: stdout fehlt".to_owned())?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "Kontext-Probe: stderr fehlt".to_owned())?;
    let stdout_reader = thread::spawn(move || {
        let mut text = String::new();
        let _ = std::io::BufReader::new(stdout).read_to_string(&mut text);
        text
    });
    let stderr_reader = thread::spawn(move || {
        let mut text = String::new();
        let _ = std::io::BufReader::new(stderr).read_to_string(&mut text);
        text
    });
    let started = Instant::now();
    while child
        .try_wait()
        .map_err(|error| error.to_string())?
        .is_none()
    {
        if started.elapsed() >= TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Kontext-Probe nach 90 s abgebrochen".to_owned());
        }
        thread::sleep(Duration::from_millis(100));
    }
    let status = child.wait().map_err(|error| error.to_string())?;
    let text = format!(
        "{}\n{}",
        stdout_reader.join().unwrap_or_default(),
        stderr_reader.join().unwrap_or_default()
    );
    let mut probe = parse_context(&text).ok_or_else(|| {
        format!(
            "Kontext-Probe ohne lesbare Tabelle: {}",
            text.chars().take(300).collect::<String>()
        )
    })?;
    if !status.success() {
        return Err(format!(
            "Kontext-Probe fehlgeschlagen: {}",
            text.chars().take(300).collect::<String>()
        ));
    }
    probe.workspace = workspace.to_string_lossy().into_owned();
    probe.label = label;
    probe.at = now_ms();
    Ok(probe)
}

fn parse_context(text: &str) -> Option<ContextProbe> {
    let mut total = None;
    let mut section = "";
    let mut categories = Vec::new();
    let mut files = Vec::new();
    let mut skills = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("**Tokens:**") {
            total = trimmed.split_whitespace().find_map(parse_token);
        } else if trimmed.contains("Estimated usage by category") {
            section = "category";
        } else if trimmed.contains("Memory Files") {
            section = "files";
        } else if trimmed.starts_with("Skills") {
            section = "skills";
        } else if trimmed.starts_with('|') && !trimmed.contains("---") {
            let cells: Vec<String> = trimmed
                .trim_matches('|')
                .split('|')
                .map(|s| {
                    s.trim()
                        .trim_matches('`')
                        .replace(['~', '<'], "")
                        .replace('>', "")
                })
                .collect();
            if cells.len() >= 2
                && !cells[0].eq_ignore_ascii_case("category")
                && !cells[0].eq_ignore_ascii_case("type")
                && !cells[0].eq_ignore_ascii_case("skill")
                && let Some(value) = cells.iter().rev().find_map(|s| parse_token(s))
            {
                match section {
                    "category" => categories.push((cells[0].clone(), value)),
                    "files" => files.push((cells.get(1).cloned().unwrap_or_default(), value)),
                    "skills" => skills.push((cells[0].clone(), value)),
                    _ => {}
                }
            }
        }
    }
    if categories.is_empty() {
        return None;
    }
    Some(ContextProbe {
        at: 0.0,
        workspace: String::new(),
        label: None,
        total: total?,
        categories,
        files,
        skills,
    })
}

fn parse_token(value: &str) -> Option<u32> {
    let cleaned = value
        .trim()
        .trim_matches(['`', '~', '<', '>'])
        .replace(',', "");
    let number: f64 = cleaned.trim_end_matches('k').parse().ok()?;
    let amount = if cleaned.ends_with('k') {
        number * 1000.0
    } else {
        number
    };
    Some(amount.round().clamp(0.0, f64::from(u32::MAX)) as u32)
}

fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}
