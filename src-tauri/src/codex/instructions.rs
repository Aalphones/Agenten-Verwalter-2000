//! Die Vorgaben an Codex (`developerInstructions`): das Anweisungspaket aus derselben Quelle wie
//! beim autarken Agenten — Output-Style, Skill-Liste, Anweisungsdateien —, dazu die `AGENTS.md` der
//! Repositories, die Codex selbst nicht findet, und der Zusatz des Verwalters (ADR 079).
use std::fs;
use std::path::{Path, PathBuf};

use crate::skills;
use crate::skills::model::{SkillInfo, SkillKind};
use crate::standalone::args::AgentArgs;
use crate::standalone::session::skill_root;
use crate::standalone::{memory, style};

const AGENTS_FILE: &str = "AGENTS.md";
/// Größere Dateien lässt Codex selbst lesen, statt sie in jeden Thread-Start zu packen.
const MAX_AGENTS_BYTES: u64 = 32 * 1024;
const SECTION_SEPARATOR: &str = "\n\n";
/// Codex hat kein Werkzeug `Skill`; das Modell liest die Datei deshalb selbst.
const SKILL_LIST_HEADING: &str =
    "The following skills are available. When one matches the task, read its file and follow it:";

/// Die Anweisungsdateien nennen das Werkzeug von Claude Code. Die asynchrone Variante von Codex
/// zeigt der Verwalter nur als Text.
const QUESTION_TOOL_NOTE: &str = "# Asking the user\n\nWhere instructions mention \
`AskUserQuestion`, call `request_user_input`. Do not use `request_user_input_async` for questions: \
the user gets no answer dialog for it.";

/// Alle Abschnitte als ein Text; `None`, wenn nichts vorliegt.
pub fn developer_instructions(args: &AgentArgs, cwd: &Path, home: &Path) -> Option<String> {
    let sections = sections(args, cwd, home);
    if sections.is_empty() {
        return None;
    }
    Some(sections.join(SECTION_SEPARATOR))
}

/// In dieser Reihenfolge: Output-Style, Skill-Liste, je Anweisungsdatei ein Abschnitt, je
/// `--add-dir`-Ordner dessen `AGENTS.md`, Hinweis zum Fragewerkzeug, Zusatz aus
/// `--append-system-prompt`. Die erste Zeile jedes
/// Abschnitts ist seine Überschrift. Die `AGENTS.md` des Arbeitsordners fehlt: die lädt Codex von
/// allein.
pub fn sections(args: &AgentArgs, cwd: &Path, home: &Path) -> Vec<String> {
    let mut sections: Vec<String> = Vec::new();
    if let Some((name, text)) = output_style(args, cwd, home) {
        sections.push(format!("# Output style: {name}\n\n{text}"));
    }
    sections.extend(skill_list(&args.add_dirs, home));
    sections.extend(
        memory::collect(home, cwd, &args.add_dirs)
            .into_iter()
            .map(|(path, text)| format!("Contents of {}:\n\n{text}", path.display())),
    );
    sections.extend(
        args.add_dirs
            .iter()
            .filter(|folder: &&PathBuf| folder.as_path() != cwd)
            .filter_map(|folder: &PathBuf| agents_section(folder)),
    );
    sections.push(QUESTION_TOOL_NOTE.to_owned());
    let appendix = args
        .append_system_prompt
        .as_deref()
        .map(str::trim)
        .filter(|text: &&str| !text.is_empty());
    sections.extend(appendix.map(str::to_owned));
    sections
}

/// Ein beim Start genannter Stil (Station) gilt statt des Stils aus den Einstellungen.
fn output_style(args: &AgentArgs, cwd: &Path, home: &Path) -> Option<(String, String)> {
    match args.output_style.as_deref() {
        Some(name) => style::load_named(home, name),
        None => style::load(home, cwd, &args.add_dirs),
    }
}

/// Nur Skills; Befehle ruft der Benutzer mit `/name` auf.
fn skill_list(add_dirs: &[PathBuf], home: &Path) -> Option<String> {
    let roots: Vec<(String, PathBuf)> = add_dirs
        .iter()
        .map(|folder: &PathBuf| skill_root(folder))
        .collect();
    let entries: Vec<String> = skills::collect_with_files(home, &roots)
        .into_iter()
        .filter(|(skill, _): &(SkillInfo, PathBuf)| skill.kind == SkillKind::Skill)
        .map(|(skill, file): (SkillInfo, PathBuf)| {
            format!(
                "- {}: {} ({})",
                skill.name,
                skill.description,
                file.display()
            )
        })
        .collect();
    if entries.is_empty() {
        return None;
    }
    Some(format!(
        "{SKILL_LIST_HEADING}{SECTION_SEPARATOR}{}",
        entries.join("\n")
    ))
}

fn agents_section(folder: &Path) -> Option<String> {
    let file = folder.join(AGENTS_FILE);
    let size = fs::metadata(&file).ok()?.len();
    let heading = format!("--- {AGENTS_FILE} aus {} ---", folder.display());
    if size > MAX_AGENTS_BYTES {
        return Some(format!(
            "{heading}\nLies {} vor der Arbeit.",
            file.display()
        ));
    }
    let bytes = fs::read(&file).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    Some(format!("{heading}\n{}", text.trim()))
}
