//! PreToolUse-Hooks des Benutzers aus denselben Dateien wie bei Claude Code (ADR 017). Vertrag:
//! JSON auf stdin; Exit 2 blockiert; Exit 0 mit `hookSpecificOutput.permissionDecision` wird
//! beachtet; jeder andere Exit-Code lässt den Aufruf durch und landet im Protokoll (stderr).
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;
use std::thread;
use std::time::{Duration, Instant};

use regex::Regex;
use serde_json::{Value, json};

use super::settings;
use super::tools::shell::{self, Waited};
use super::tools::{BASH_TOOL, POWERSHELL_TOOL};
use crate::processes::hide_console;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);
const EVENT_NAME: &str = "PreToolUse";
const COMMAND_TYPE: &str = "command";
const MATCH_ALL: &str = "*";
const BLOCKING_EXIT_CODE: i32 = 2;
const DEFAULT_BLOCK_REASON: &str = "Von einem Hook blockiert.";
/// Claude Code setzt sie für Hooks; manche Skripte bauen ihre Pfade darauf.
const PROJECT_DIR_VARIABLE: &str = "CLAUDE_PROJECT_DIR";

/// Wie bei Claude Code: nur Namen (Buchstaben, Ziffern, `_`, `-`, Leerzeichen, `|`, `,`) → genaue
/// Liste; jedes andere Zeichen → regulärer Ausdruck, nicht verankert.
enum Matcher {
    All,
    Names(Vec<String>),
    Pattern(Regex),
}

impl Matcher {
    fn parse(raw: &str) -> Result<Matcher, regex::Error> {
        let raw = raw.trim();
        if raw.is_empty() || raw == MATCH_ALL {
            return Ok(Matcher::All);
        }
        let is_name_list = raw.chars().all(|character: char| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | ' ' | '|' | ',')
        });
        if is_name_list {
            let names = raw
                .split(['|', ','])
                .map(str::trim)
                .filter(|name: &&str| !name.is_empty())
                .map(str::to_owned)
                .collect();
            return Ok(Matcher::Names(names));
        }
        Regex::new(raw).map(Matcher::Pattern)
    }

    fn matches(&self, tool: &str) -> bool {
        match self {
            Matcher::All => true,
            Matcher::Names(names) => names.iter().any(|name: &String| name == tool),
            Matcher::Pattern(regex) => regex.is_match(tool),
        }
    }
}

struct HookEntry {
    event: &'static str,
    matcher: Matcher,
    command: String,
    timeout: Duration,
}

#[derive(Default)]
pub struct Hooks {
    entries: Vec<HookEntry>,
    pub pending_groups: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookVerdict {
    None,
    Allow,
    Ask,
    Deny(String),
}

/// Was ein Hook zu sehen bekommt (Felder wie bei Claude Code).
pub struct HookCall<'a> {
    pub session_id: &'a str,
    pub transcript_path: &'a Path,
    pub cwd: &'a Path,
    pub permission_mode: &'a str,
    pub tool_use_id: &'a str,
    pub tool: &'a str,
    pub input: &'a Value,
}

impl Hooks {
    /// Alle Hooks aus den Einstellungsdateien von `settings::files`.
    pub fn load(home: &Path, cwd: &Path, add_dirs: &[PathBuf]) -> Hooks {
        Self::load_settings(home, cwd, add_dirs, false)
    }

    pub fn load_translator(home: &Path, cwd: &Path, add_dirs: &[PathBuf]) -> Hooks {
        Self::load_settings(home, cwd, add_dirs, true)
    }

    fn load_settings(home: &Path, cwd: &Path, add_dirs: &[PathBuf], translator: bool) -> Hooks {
        let mut hooks = Hooks::default();
        let approvals = if translator && home.is_absolute() {
            settings::read(&home.join(".claude/verwalter-hook-freigaben.json"))
        } else {
            None
        };
        let user_dir = home.join(settings::CLAUDE_DIR);
        for file in settings::files(home, cwd, add_dirs) {
            if let Some(content) = settings::read(&file) {
                for event in [EVENT_NAME, "PostToolUse"] {
                    if !translator && event != EVENT_NAME {
                        continue;
                    }
                    let Some(groups) = content
                        .pointer(&format!("/hooks/{event}"))
                        .and_then(Value::as_array)
                    else {
                        continue;
                    };
                    for group in groups {
                        if translator && !(home.is_absolute() && file.parent() == Some(&user_dir)) {
                            let allowed = approvals.as_ref().and_then(Value::as_array).is_some_and(
                                |entries| {
                                    entries.iter().any(|entry| {
                                        entry
                                            .get("file")
                                            .and_then(Value::as_str)
                                            .is_some_and(|path| Path::new(path) == file)
                                            && entry["event"] == event
                                            && entry.get("group") == Some(group)
                                    })
                                },
                            );
                            if !allowed {
                                hooks.pending_groups += 1;
                                continue;
                            }
                        }
                        hooks.add_group(group, &file, event);
                    }
                }
            }
        }
        hooks
    }

    fn add_group(&mut self, group: &Value, path: &Path, event: &'static str) {
        let raw_matcher = group
            .get("matcher")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let Some(handlers) = group.get("hooks").and_then(Value::as_array) else {
            return;
        };
        for handler in handlers {
            if handler.get("type").and_then(Value::as_str) != Some(COMMAND_TYPE) {
                continue;
            }
            let Some(command) = handler.get("command").and_then(Value::as_str) else {
                continue;
            };
            // `if` filtert bei Claude Code nach Argumenten — ohne Auswertung liefe der Hook bei
            // jedem Aufruf des Werkzeugs und blockierte womöglich, was er gar nicht meint.
            if handler.get("if").is_some() {
                eprintln!(
                    "Hook mit \"if\" wird nicht unterstützt, übersprungen: {command} ({})",
                    path.display()
                );
                continue;
            }
            let matcher = match Matcher::parse(raw_matcher) {
                Ok(matcher) => matcher,
                Err(error) => {
                    eprintln!(
                        "Hook-Matcher ungültig, übersprungen: {raw_matcher} ({}): {error}",
                        path.display()
                    );
                    continue;
                }
            };
            let timeout = handler
                .get("timeout")
                .and_then(Value::as_u64)
                .map_or(DEFAULT_TIMEOUT, Duration::from_secs);
            self.entries.push(HookEntry {
                event,
                matcher,
                command: command.to_owned(),
                timeout,
            });
        }
    }

    /// Ein einzelner Befehl, der zu jedem Werkzeug passt.
    pub fn single(command: String, timeout: Duration) -> Hooks {
        Hooks {
            pending_groups: 0,
            entries: vec![HookEntry {
                event: EVENT_NAME,
                matcher: Matcher::All,
                command,
                timeout,
            }],
        }
    }

    /// Befehl und Zeitlimit jedes Hooks, dessen Matcher `Bash` oder `PowerShell` trifft. Ein Befehl,
    /// der in mehreren Gruppen steht, zählt einmal.
    pub fn shell_hooks(&self, event: &str) -> Vec<(&str, Duration)> {
        let mut commands: Vec<(&str, Duration)> = Vec::new();
        for entry in &self.entries {
            if entry.event != event {
                continue;
            }
            let is_shell_hook =
                entry.matcher.matches(BASH_TOOL) || entry.matcher.matches(POWERSHELL_TOOL);
            let is_known = commands
                .iter()
                .any(|(command, _): &(&str, Duration)| *command == entry.command);
            if is_shell_hook && !is_known {
                commands.push((&entry.command, entry.timeout));
            }
        }
        commands
    }

    pub fn edit_hooks(&self) -> Vec<(&str, &str, Duration, String)> {
        let mut hooks: Vec<(&str, &str, Duration, String)> = Vec::new();
        for entry in &self.entries {
            for name in ["Edit", "Write", "MultiEdit"] {
                if !entry.matcher.matches(name) {
                    continue;
                }
                if let Some((_, _, _, names)) = hooks.iter_mut().find(|(event, command, _, _)| {
                    *event == entry.event && *command == entry.command
                }) {
                    if !names.split(',').any(|known| known == name) {
                        names.push(',');
                        names.push_str(name);
                    }
                } else {
                    hooks.push((entry.event, &entry.command, entry.timeout, name.to_owned()));
                }
            }
        }
        hooks
    }

    /// Alle passenden Hooks der Reihe nach; das erste Blockieren gewinnt sofort, sonst `Ask` vor
    /// `Allow` vor `None`.
    pub fn pre_tool_use(&self, call: &HookCall, cancel: &AtomicBool) -> HookVerdict {
        let matching: Vec<&HookEntry> = self
            .entries
            .iter()
            .filter(|entry: &&HookEntry| {
                entry.event == EVENT_NAME && entry.matcher.matches(call.tool)
            })
            .collect();
        if matching.is_empty() {
            return HookVerdict::None;
        }
        let bash = match shell::bash_path() {
            Ok(bash) => bash,
            Err(error) => {
                eprintln!("Hooks übersprungen: {error}");
                return HookVerdict::None;
            }
        };
        let stdin = hook_input(call, EVENT_NAME);
        let mut verdict = HookVerdict::None;
        for entry in matching {
            match run_hook(&bash, entry, call.cwd, &stdin, cancel, None)
                .unwrap_or(HookVerdict::None)
            {
                HookVerdict::Deny(reason) => return HookVerdict::Deny(reason),
                HookVerdict::Ask => verdict = HookVerdict::Ask,
                HookVerdict::Allow if verdict == HookVerdict::None => verdict = HookVerdict::Allow,
                HookVerdict::Allow | HookVerdict::None => {}
            }
        }
        verdict
    }

    pub fn run_edit(
        command: &str,
        timeout: Duration,
        call: &HookCall,
        event: &str,
        message: &mut Option<String>,
    ) -> HookVerdict {
        Self::run_translator(command, timeout, call, event, message).unwrap_or(HookVerdict::None)
    }

    /// Gemini sperrt bei Startfehlern, Codex und Autark protokollieren sie nur.
    pub fn run_translator(
        command: &str,
        timeout: Duration,
        call: &HookCall,
        event: &str,
        message: &mut Option<String>,
    ) -> std::io::Result<HookVerdict> {
        let Ok(bash) = shell::bash_path() else {
            return Ok(HookVerdict::Deny("Hook-Shell fehlt.".into()));
        };
        let hooks = Self::single(command.into(), timeout);
        run_hook(
            &bash,
            &hooks.entries[0],
            call.cwd,
            &hook_input(call, event),
            &AtomicBool::new(false),
            Some(message),
        )
    }
}

fn hook_input(call: &HookCall, event: &str) -> String {
    json!({
        "session_id": call.session_id,
        "transcript_path": call.transcript_path.to_string_lossy(),
        "cwd": call.cwd.to_string_lossy(),
        "permission_mode": call.permission_mode,
        "hook_event_name": event,
        "tool_name": call.tool,
        "tool_input": call.input,
        "tool_use_id": call.tool_use_id,
    })
    .to_string()
}

fn run_hook(
    bash: &Path,
    entry: &HookEntry,
    cwd: &Path,
    stdin: &str,
    cancel: &AtomicBool,
    edit_message: Option<&mut Option<String>>,
) -> std::io::Result<HookVerdict> {
    let mut command = Command::new(bash);
    command
        .arg("-c")
        .arg(&entry.command)
        .current_dir(cwd)
        .env(PROJECT_DIR_VARIABLE, cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console(&mut command);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("Hook startet nicht ({error})");
            return Err(error);
        }
    };
    // Eigener Thread fürs Schreiben: ein Hook, der stdin nicht liest, darf uns nicht blockieren.
    if let Some(mut pipe) = child.stdin.take() {
        let stdin = stdin.to_owned();
        thread::spawn(move || {
            let _ = pipe.write_all(stdin.as_bytes());
        });
    }
    let stdout_reader = child.stdout.take().map(spawn_reader);
    let stderr_reader = child.stderr.take().map(spawn_reader);
    let started = Instant::now();
    let waited = shell::wait_for(&mut child, entry.timeout, cancel);
    // Ein weiterlaufender Enkelprozess kann die Ausgabe-Pipes offen halten.
    if edit_message.is_some() {
        while [&stdout_reader, &stderr_reader]
            .into_iter()
            .flatten()
            .any(|reader| !reader.is_finished())
        {
            if started.elapsed() >= entry.timeout {
                return Ok(HookVerdict::Deny("Zeitlimit des Hooks erreicht.".into()));
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
    let stdout = stdout_reader.map(collect).unwrap_or_default();
    let stderr = stderr_reader.map(collect).unwrap_or_default();
    if let Some(message) = edit_message {
        *message = parsed_output(&stdout)
            .and_then(|value| value["systemMessage"].as_str().map(str::to_owned));
        if matches!(waited, Waited::TimedOut) {
            return Ok(HookVerdict::Deny("Zeitlimit des Hooks erreicht.".into()));
        }
    }
    Ok(match waited {
        Waited::Exited(BLOCKING_EXIT_CODE) => HookVerdict::Deny(block_reason(&stdout, &stderr)),
        Waited::Exited(0) => decision_of(&stdout),
        Waited::Exited(code) => {
            eprintln!(
                "Hook fehlgeschlagen ({code}): {}\n{}",
                entry.command,
                stderr.trim()
            );
            HookVerdict::None
        }
        Waited::TimedOut => {
            eprintln!(
                "Hook fehlgeschlagen (Zeitlimit {} s): {}",
                entry.timeout.as_secs(),
                entry.command
            );
            HookVerdict::None
        }
        Waited::Cancelled => HookVerdict::None,
    })
}

fn spawn_reader(mut stream: impl Read + Send + 'static) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

fn collect(reader: thread::JoinHandle<String>) -> String {
    reader.join().unwrap_or_default()
}

/// Exit 2: Grund aus dem JSON, falls der Hook eins schreibt, sonst aus stderr.
fn block_reason(stdout: &str, stderr: &str) -> String {
    let from_json = parsed_output(stdout).and_then(|output: Value| {
        output
            .pointer("/hookSpecificOutput/permissionDecisionReason")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    let reason = from_json.unwrap_or_else(|| stderr.trim().to_owned());
    if reason.trim().is_empty() {
        DEFAULT_BLOCK_REASON.to_owned()
    } else {
        reason
    }
}

fn decision_of(stdout: &str) -> HookVerdict {
    let Some(output) = parsed_output(stdout) else {
        return HookVerdict::None;
    };
    let reason = |field: &str| -> String {
        output
            .pointer(field)
            .and_then(Value::as_str)
            .filter(|text: &&str| !text.trim().is_empty())
            .unwrap_or(DEFAULT_BLOCK_REASON)
            .to_owned()
    };
    match output
        .pointer("/hookSpecificOutput/permissionDecision")
        .and_then(Value::as_str)
    {
        Some("deny") => {
            return HookVerdict::Deny(reason("/hookSpecificOutput/permissionDecisionReason"));
        }
        Some("allow") => return HookVerdict::Allow,
        Some("ask") => return HookVerdict::Ask,
        _ => {}
    }
    // Ältere Form ohne `hookSpecificOutput`.
    if output.get("decision").and_then(Value::as_str) == Some("block") {
        return HookVerdict::Deny(reason("/reason"));
    }
    HookVerdict::None
}

fn parsed_output(stdout: &str) -> Option<Value> {
    let trimmed = stdout.trim();
    if !trimmed.starts_with('{') {
        return None;
    }
    serde_json::from_str(trimmed).ok()
}
