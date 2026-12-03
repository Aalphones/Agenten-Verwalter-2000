//! Ablauf-Skills, die der Verwalter mitliefert, damit Stationen und der Retro-Knopf ohne eigene
//! Skills des Benutzers funktionieren. Ein gleichnamiger Skill oder Befehl hat immer Vorrang: auf
//! die Rangfolge der Kommandozeile ist kein Verlass, deshalb liegt ein Skill nur bei freiem Namen
//! im Arbeitsordner.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::frontmatter;
use super::model::{SkillInfo, SkillKind, SkillOrigin};

/// Name (zugleich Ordnername) und Inhalt der `SKILL.md`.
const BUNDLED: [(&str, &str); 5] = [
    ("commit", include_str!("bundled/commit/SKILL.md")),
    ("implement", include_str!("bundled/implement/SKILL.md")),
    ("plan", include_str!("bundled/plan/SKILL.md")),
    ("review", include_str!("bundled/review/SKILL.md")),
    (
        "session-review",
        include_str!("bundled/session-review/SKILL.md"),
    ),
];

/// Die mitgelieferten Skills, deren Name in `taken` (Skills und Befehle) nicht vorkommt.
pub fn missing(taken: &[SkillInfo]) -> Vec<SkillInfo> {
    BUNDLED
        .iter()
        .filter(|(name, _)| !is_taken(name, taken))
        .map(|(name, text)| info(name, text))
        .collect()
}

/// Bringt `<workspace>\.claude\skills` auf den Stand: jeder freie Name wird abgelegt, der Ordner
/// jedes vergebenen Namens gelöscht. Andere Ordner dort bleiben unberührt.
pub fn sync(workspace: &Path, taken: &[SkillInfo]) -> io::Result<()> {
    for (name, text) in BUNDLED {
        let folder: PathBuf = super::skills_dir(workspace).join(name);
        if is_taken(name, taken) {
            remove(&folder)?;
        } else {
            write_if_changed(&folder, text)?;
        }
    }
    Ok(())
}

fn is_taken(name: &str, taken: &[SkillInfo]) -> bool {
    taken
        .iter()
        .any(|skill: &SkillInfo| skill.name.eq_ignore_ascii_case(name))
}

fn info(name: &str, text: &str) -> SkillInfo {
    let (values, _) = frontmatter::parse(text);
    let description: &str = values.get("description").map_or("", String::as_str);
    SkillInfo {
        name: name.to_owned(),
        description: super::shorten(description),
        kind: SkillKind::Skill,
        origin: SkillOrigin::Builtin,
    }
}

fn write_if_changed(folder: &Path, text: &str) -> io::Result<()> {
    let file: PathBuf = folder.join(super::SKILL_FILE);
    if fs::read(&file).is_ok_and(|current: Vec<u8>| current == text.as_bytes()) {
        return Ok(());
    }
    fs::create_dir_all(folder)?;
    fs::write(file, text)
}

fn remove(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
