//! Die Vorgaben an Gemini (`_meta.antigravity.systemPrompt.append`): Output-Style, Skill-Liste,
//! Anweisungsdateien, Hinweis zu den Werkzeugen und Zusatz des Verwalters (ADR 103). Die
//! `AGENTS.md` des Arbeitsordners und der Zusatzordner fehlt: die lädt `agy` selbst.
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::standalone::args::AgentArgs;
use crate::translator::instructions::{self, SECTION_SEPARATOR};

const AGENTS_FILE: &str = "AGENTS.md";
/// So viele Bytes einer `AGENTS.md` lädt `agy`; der Rest entfällt.
const MAX_AGENTS_BYTES: u64 = 24_000;

/// `agy` behält einen früheren Zusatz, ein neuer kommt nur hinzu.
const REPLACES_NOTE: &str =
    "Diese Vorgaben ersetzen alle früheren Vorgaben des Verwalters in dieser Session.";

/// Die Anweisungsdateien nennen die Werkzeuge von Claude Code.
const TOOLS_NOTE: &str = "# Tools in this environment\n\n\
Where instructions name Claude Code tools, translate them:\n\
- Read: `read_file`. Edit: `edit_file`. Write: `write_file`.\n\
- Bash: `run_command`. It runs Windows PowerShell 5.1, not Bash: no `&&` or `||`.\n\
- AskUserQuestion: `ask_question`.\n\
- TodoWrite has no counterpart; skip it.\n\
- There is no Skill tool: to use a skill, read its file with `read_file` and follow it.\n\
- A tool named `mcp__<server>__<tool>`: call `mcp_<server>_<tool>` if you have it, otherwise \
`call_mcp_tool` with ServerName `<server>` and ToolName `<tool>`.\n\nOptional knowledge: for a knowledge/topics/ file named in the user global CLAUDE.md, use `mcp_verwalter_knowledge_topic` or `call_mcp_tool` ServerName `verwalter`, ToolName `knowledge_topic` with filename incl. .md. Read optional material only when needed and accessible.";

/// Alle Abschnitte als ein Text.
pub fn package(args: &AgentArgs, cwd: &Path, home: &Path) -> String {
    sections(args, cwd, home).join(SECTION_SEPARATOR)
}

/// Die erste Zeile jedes Abschnitts ist seine Überschrift.
pub fn sections(args: &AgentArgs, cwd: &Path, home: &Path) -> Vec<String> {
    let mut sections: Vec<String> = Vec::new();
    sections.extend(instructions::output_style(args, cwd, home));
    sections.extend(instructions::skill_list(&args.add_dirs, home));
    sections.extend(instructions::memory_files(args, cwd, home));
    let other_folders = args
        .add_dirs
        .iter()
        .filter(|folder: &&PathBuf| folder.as_path() != cwd)
        .map(PathBuf::as_path);
    sections.extend(
        std::iter::once(cwd)
            .chain(other_folders)
            .filter_map(truncated_agents_note),
    );
    sections.push(TOOLS_NOTE.to_owned());
    sections.extend(instructions::appendix(args));
    sections
}

/// Das Paket für eine fortgesetzte Session, die noch ein früheres kennt.
pub fn replacement(package: &str) -> String {
    format!("{REPLACES_NOTE}{SECTION_SEPARATOR}{package}")
}

/// Daran erkennt ein Fortsetzen, ob `agy` das Paket schon kennt.
pub fn hash(package: &str) -> String {
    Sha256::digest(package.as_bytes())
        .iter()
        .map(|byte: &u8| format!("{byte:02x}"))
        .collect()
}

fn truncated_agents_note(folder: &Path) -> Option<String> {
    let file = folder.join(AGENTS_FILE);
    if fs::metadata(&file).ok()?.len() <= MAX_AGENTS_BYTES {
        return None;
    }
    Some(format!(
        "# Gekürzte Anweisungsdatei\n\nLies {} ganz, sie wird gekürzt geladen.",
        file.display()
    ))
}
