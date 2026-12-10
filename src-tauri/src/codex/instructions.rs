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

/// Die Anweisungsdateien nennen Werkzeuge von Claude Code (Read, Grep, Glob, Hooks), die Codex nicht
/// hat. Der Satz zu `~/.claude/knowledge/` und der zu schreibenden Git-Befehlen stehen auf Proben mit
/// `codex exec` (Wissensordner liegt hinter einer Junction auf ein Cloud-Laufwerk und wird in der
/// Sandbox verweigert; `.git` ist schreibgeschützt).
const TOOLS_NOTE: &str = "# Tools in this environment\n\n\
You have a shell (Windows PowerShell) and apply_patch, but no Read, Grep or Glob tool. Where \
instructions name Claude tools, translate them:\n\
- Read / Grep / Glob: `Get-Content -LiteralPath <file> -TotalCount <n>` or `-Tail <n>`; a line range \
via `Select-Object -Skip <a> -First <b>`; `git grep -n` or `Select-String`; `Get-ChildItem`. `rg` is \
not installed.\n\
- Shell output is cut at about 10k tokens, the middle first (marked \"N tokens truncated\"). Do not \
print whole files over about 300 lines: read the headings or a line range first. A cut output is not \
the whole file.\n\
- Edit / Write: apply_patch. Do not rewrite files through PowerShell (encoding, line endings).\n\
- vault_get takes only paths that vault_search returned (`_vault/...`). Files under `~/.claude/skills/` \
are plain files: read them with Get-Content. Some files under `~/.claude/knowledge/` may be \
unreadable in this sandbox. If a read is denied, report it once and continue without that file; do \
not retry or look for a workaround.\n\
- Hooks of the user run only before shell commands and apply_patch, not before MCP calls, reads or \
skills.\n\
- Writing git commands (add, commit, push, checkout) can fail in the sandbox with \"Permission \
denied\" on .git/index.lock. Ask for approval to run them outside the sandbox; do not retry or work \
around it.";

/// Alle Abschnitte als ein Text; `None`, wenn nichts vorliegt.
pub fn developer_instructions(args: &AgentArgs, cwd: &Path, home: &Path) -> Option<String> {
    let sections = sections(args, cwd, home);
    if sections.is_empty() {
        return None;
    }
    Some(sections.join(SECTION_SEPARATOR))
}

/// In dieser Reihenfolge: Output-Style, Skill-Liste, je Anweisungsdatei ein Abschnitt, je
/// `--add-dir`-Ordner dessen `AGENTS.md`, Hinweis zum Fragewerkzeug, Hinweis zu den Werkzeugen,
/// Zusatz aus `--append-system-prompt`. Die erste Zeile jedes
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
    sections.push(TOOLS_NOTE.to_owned());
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

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::standalone::args::parse;

    /// Leerer Ordner unter `temp_dir()`, der beim Verlassen des Tests wieder gelöscht wird.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|elapsed| elapsed.as_nanos())
                .unwrap_or_default();
            let path = std::env::temp_dir().join(format!(
                "verwalter-instructions-test-{label}-{}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("Testordner anlegen");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn sections_with_appendix(appendix: Option<&str>) -> Vec<String> {
        let mut arguments: Vec<String> = ["--model", "test", "--json-schema", "{}"]
            .map(str::to_owned)
            .to_vec();
        if let Some(text) = appendix {
            arguments.push("--append-system-prompt".to_owned());
            arguments.push(text.to_owned());
        }
        let args = parse(&arguments).expect("kleinste Argumentliste");
        let home = TempDir::new("home");
        let cwd = TempDir::new("cwd");
        sections(&args, &cwd.0, &home.0)
    }

    fn position_starting_with(sections: &[String], heading: &str) -> usize {
        sections
            .iter()
            .position(|section: &String| section.starts_with(heading))
            .unwrap_or_else(|| panic!("Abschnitt {heading} fehlt"))
    }

    #[test]
    fn tools_note_follows_question_note() {
        let sections = sections_with_appendix(None);
        let tools = position_starting_with(&sections, "# Tools in this environment");
        let question = position_starting_with(&sections, "# Asking the user");
        assert_eq!(tools, question + 1);
        assert_eq!(tools, sections.len() - 1);
    }

    #[test]
    fn tools_note_comes_before_appendix() {
        let sections = sections_with_appendix(Some("Zusatz"));
        let tools = position_starting_with(&sections, "# Tools in this environment");
        assert_eq!(tools, sections.len() - 2);
        assert_eq!(sections.last().map(String::as_str), Some("Zusatz"));
    }

    #[test]
    fn tools_note_names_translations_and_limits() {
        let sections = sections_with_appendix(None);
        let tools = &sections[position_starting_with(&sections, "# Tools in this environment")];
        assert!(tools.contains("apply_patch"));
        assert!(tools.contains("`rg` is not installed"));
        assert!(tools.contains("index.lock"));
        assert!(!tools.contains("30k"));
        assert!(!tools.contains("without a warning"));
    }
}
