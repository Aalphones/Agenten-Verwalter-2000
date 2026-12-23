//! Die gemeinsame Hook-Datei aller Gemini-Sessions eines Vorhabens (ADR 103).
use super::hook_adapter::SUBCOMMAND;
use crate::standalone::{
    hooks::Hooks,
    tools::{POWERSHELL_TOOL, shell},
};
use crate::translator::hooks::{agent_timeout, encode};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Duration,
};

/// Vor dem Start von agy. Alle Probleme erscheinen zusammen in einem Hinweis im Chat.
pub(super) fn prepare(home: &Path, cwd: &Path, add_dirs: &[PathBuf]) -> Option<String> {
    let hooks = Hooks::load_translator(home, cwd, add_dirs);
    let mut warnings = Vec::new();
    if let Err(error) = install(cwd, &hooks) {
        warnings.push(format!(
            "Deine Hooks greifen in dieser Gemini-Session möglicherweise nicht. Die Einrichtung über .agents/hooks.json ist fehlgeschlagen ({error})."
        ));
    }
    if hooks.pending_groups > 0 {
        warnings.push(format!("Ausstehende Projektfreigaben für Hooks in ~/.claude/verwalter-hook-freigaben.json (Anleitung in ADR 079): {}", hooks.pending_groups));
    }
    (!warnings.is_empty()).then(|| warnings.join("\n"))
}

fn install(cwd: &Path, hooks: &Hooks) -> io::Result<()> {
    let dir = cwd.join(".agents");
    let mut entries = Vec::new();
    for event in ["PreToolUse", "PostToolUse"] {
        for (command, timeout) in hooks.shell_hooks(event) {
            entries.push((
                event,
                "^run_command$",
                command,
                timeout,
                POWERSHELL_TOOL.to_owned(),
            ));
        }
    }
    for (event, command, timeout, names) in hooks.edit_hooks() {
        entries.push((event, "^(write_file|edit_file)$", command, timeout, names));
    }
    // Eine Junction im Workspace darf weder Schreiben noch Löschen in ein Repository umlenken.
    if !entries.is_empty() {
        fs::create_dir_all(&dir)?;
    }
    let resolved = match fs::canonicalize(&dir) {
        Err(error) if entries.is_empty() && error.kind() == io::ErrorKind::NotFound => {
            return Ok(());
        }
        result => result?,
    };
    if resolved != fs::canonicalize(cwd)?.join(".agents") {
        return Err(io::Error::other("Der Ordner .agents ist umgeleitet"));
    }
    let file = resolved.join("hooks.json");
    if entries.is_empty() {
        return match fs::remove_file(file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        };
    }
    let exe = env::current_exe()?;
    if !exe.is_file() {
        return Err(io::Error::other("Verwalter-Programm nicht gefunden."));
    }
    let mut events = json!({"PreToolUse":[], "PostToolUse":[]});
    for (event, matcher, command, timeout, names) in entries {
        let line = command_line(&exe, command, timeout, &names);
        let group = json!({"matcher":matcher,"hooks":[{"type":"command","command":line,"timeout":agent_timeout(timeout)}]});
        if let Some(groups) = events[event].as_array_mut() {
            groups.push(group);
        }
    }
    let content = json!({"verwalter":events});
    replace(&file, &content)?;
    shell::bash_path().map_err(io::Error::other)?;
    Ok(())
}

fn replace(file: &Path, content: &Value) -> io::Result<()> {
    // Jede parallel startende Session schreibt ihre eigene Nachbardatei.
    let temp = file.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let mut writer = fs::File::create_new(&temp)?;
    let written = writer.write_all(content.to_string().as_bytes());
    drop(writer);
    let result = written.and_then(|_| fs::rename(&temp, file));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

fn command_line(exe: &Path, command: &str, timeout: Duration, names: &str) -> String {
    let args = format!(
        "{SUBCOMMAND} {} {} {names}",
        encode(command),
        timeout.as_secs()
    );
    let exe = exe.to_string_lossy();
    if cfg!(windows) {
        // Die Pipe hält cmd.exe bis zur Antwort der fensterlosen Release-exe offen.
        format!(r#""{exe}" {args} | findstr "^""#)
    } else {
        let exe = exe.replace('\'', r"'\''");
        format!("'{exe}' {args}")
    }
}
