//! Die Abschnitte des Anweisungspakets, die jeder Übersetzer braucht: Output-Style, Skill-Liste,
//! Anweisungsdateien und der Zusatz des Verwalters (ADR 079). Die erste Zeile jedes Abschnitts ist
//! seine Überschrift.
use std::path::{Path, PathBuf};

use crate::skills;
use crate::skills::model::{SkillInfo, SkillKind};
use crate::standalone::args::AgentArgs;
use crate::standalone::session::skill_root;
use crate::standalone::{memory, style};

pub const SECTION_SEPARATOR: &str = "\n\n";
/// Die Agenten der Übersetzer haben kein Werkzeug `Skill`; das Modell liest die Datei selbst.
const SKILL_LIST_HEADING: &str =
    "The following skills are available. When one matches the task, read its file and follow it:";

/// Ein beim Start genannter Stil (Station) gilt statt des Stils aus den Einstellungen.
pub fn output_style(args: &AgentArgs, cwd: &Path, home: &Path) -> Option<String> {
    let (name, text) = match args.output_style.as_deref() {
        Some(name) => style::load_named(home, name),
        None => style::load(home, cwd, &args.add_dirs),
    }?;
    Some(format!("# Output style: {name}\n\n{text}"))
}

/// Nur Skills; Befehle ruft der Benutzer mit `/name` auf.
pub fn skill_list(add_dirs: &[PathBuf], home: &Path) -> Option<String> {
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

/// Je Anweisungsdatei (`CLAUDE.md`) ein Abschnitt.
pub fn memory_files(args: &AgentArgs, cwd: &Path, home: &Path) -> Vec<String> {
    let collected = memory::collect(home, cwd, &args.add_dirs);
    let warning = collected.warning_section();
    let mut sections: Vec<String> = collected
        .files
        .into_iter()
        .map(|(path, text)| format!("Contents of {}:\n\n{text}", path.display()))
        .collect();
    sections.extend(warning);
    if !sections.is_empty() {
        sections.insert(0, "# Scope of bridged instructions\n\nUser rules apply globally. Repository or workspace rules apply only to work in that authorized directory; do not apply one project's instructions to another. More specific rules apply within that scope.".to_owned());
    }
    sections
}

/// Der Zusatz aus `--append-system-prompt`.
pub fn appendix(args: &AgentArgs) -> Option<String> {
    args.append_system_prompt
        .as_deref()
        .map(str::trim)
        .filter(|text: &&str| !text.is_empty())
        .map(str::to_owned)
}
