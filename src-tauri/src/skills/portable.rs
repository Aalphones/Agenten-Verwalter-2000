//! Kleine, gemeinsame Skill-Metadaten. Autark besitzt keine native Erkennung
//! und kann portable .agents/skills zusätzlich nutzen. Native Übersetzer
//! behalten ihre .claude-Brücke; native Formate werden nicht erneut injiziert.
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use super::frontmatter;
use super::model::{SkillInfo, SkillKind, SkillOrigin};

const HEADER_BYTES: u64 = 16 * 1024;
const CLAUDE_SKILLS: &str = ".claude/skills";
const PORTABLE_SKILLS: &str = ".agents/skills";

fn key(path: &Path) -> String {
    let path = path.to_string_lossy().into_owned();
    if cfg!(windows) {
        path.to_lowercase()
    } else {
        path
    }
}

pub(super) fn inside(path: &Path, root: &Path) -> bool {
    if cfg!(windows) {
        let p = key(path).replace('\\', "/");
        let r = key(root).replace('\\', "/");
        p == r || p.starts_with(&format!("{}/", r.trim_end_matches('/')))
    } else {
        path.starts_with(root)
    }
}

/// Nur die Kopfdaten lesen — insbesondere kein SKILL.md-Body in der Grunderkennung.
fn metadata(path: &Path) -> Option<(Option<String>, String)> {
    let file = File::open(path).ok()?;
    let mut reader = BufReader::new(file).take(HEADER_BYTES);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    if line.trim_start_matches('\u{feff}').trim_end() != "---" {
        return Some((None, String::new()));
    }
    let mut header = line;
    loop {
        line = String::new();
        if reader.read_line(&mut line).ok()? == 0 {
            eprintln!(
                "Skill-Kopfdaten zu groß oder nicht abgeschlossen: {}",
                path.display()
            );
            return None;
        }
        let closed = line.trim_end() == "---";
        header.push_str(&line);
        if closed {
            break;
        }
    }
    let (values, _) = frontmatter::parse(&header);
    let name = values.get("name").filter(|name| !name.is_empty()).cloned();
    let description = values.get("description").cloned().unwrap_or_default();
    Some((name, super::shorten(&description)))
}

pub(super) fn claude_entries(root: &Path, origin: &SkillOrigin) -> Vec<(SkillInfo, PathBuf)> {
    entries(root, origin, CLAUDE_SKILLS)
}

/// Die Benutzer-Skillwurzel selbst darf bewusst eine Bibliotheks-Junction
/// sein. Projektregeln und Projekt-Skills dürfen keine fremden Wurzeln hineinziehen.
fn entries(root: &Path, origin: &SkillOrigin, relative: &str) -> Vec<(SkillInfo, PathBuf)> {
    if root.as_os_str().is_empty() {
        return Vec::new();
    }
    let dir = root.join(relative);
    let Ok(boundary) = fs::canonicalize(&dir) else {
        return Vec::new();
    };
    if *origin != SkillOrigin::User
        && !fs::canonicalize(root).is_ok_and(|base| inside(&boundary, &base))
    {
        eprintln!(
            "Skill-Ordner außerhalb des Projekts nicht gelesen: {}",
            dir.display()
        );
        return Vec::new();
    }
    let Ok(items) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for item in items.flatten() {
        let file = item.path().join(super::SKILL_FILE);
        let Ok(resolved) = fs::canonicalize(&file) else {
            continue;
        };
        if !inside(&resolved, &boundary) {
            eprintln!(
                "Skill außerhalb der freigegebenen Skillwurzel nicht gelesen: {}",
                file.display()
            );
            continue;
        }
        let Some((name, description)) = metadata(&resolved) else {
            continue;
        };
        found.push((
            SkillInfo {
                name: name.unwrap_or_else(|| item.file_name().to_string_lossy().into_owned()),
                description,
                kind: SkillKind::Skill,
                origin: origin.clone(),
            },
            file,
        ));
    }
    super::sort_by_name(&mut found);
    found
}

fn same_root(left: &Path, right: &Path) -> bool {
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(a), Ok(b)) => key(&a) == key(&b),
        _ => left == right,
    }
}

/// Erst Benutzer (bestehende Präzedenz), dann freigegebene Repositories;
/// .claude vor .agents im selben Geltungsbereich. Das lokale Modell bekommt
/// ausschließlich Name/Kurzbeschreibung, gleiche Namen bzw. Datei-Aliase einmal.
/// Im Workspace sind die ausgelieferten .claude-Vorlagen weiterhin slash-only.
pub fn autark_catalog(
    home: &Path,
    cwd: &Path,
    repositories: &[(String, PathBuf)],
) -> Vec<(SkillInfo, PathBuf)> {
    let mut all = entries(home, &SkillOrigin::User, CLAUDE_SKILLS);
    all.extend(entries(home, &SkillOrigin::User, PORTABLE_SKILLS));
    for (name, root) in repositories {
        if same_root(root, cwd) {
            continue;
        }
        let origin = SkillOrigin::Repository { name: name.clone() };
        all.extend(entries(root, &origin, CLAUDE_SKILLS));
        all.extend(entries(root, &origin, PORTABLE_SKILLS));
    }
    let workspace = SkillOrigin::Repository {
        name: cwd.file_name().map_or_else(
            || "Workspace".into(),
            |name| name.to_string_lossy().into_owned(),
        ),
    };
    all.extend(entries(cwd, &workspace, PORTABLE_SKILLS));
    dedup(all)
}

fn dedup(all: Vec<(SkillInfo, PathBuf)>) -> Vec<(SkillInfo, PathBuf)> {
    let mut names = HashSet::new();
    let mut files = HashSet::new();
    all.into_iter()
        .filter(|(info, file)| {
            let Some(canonical) = fs::canonicalize(file).ok() else {
                return false;
            };
            if names.contains(&info.name.to_lowercase()) || files.contains(&key(&canonical)) {
                return false;
            }
            names.insert(info.name.to_lowercase());
            files.insert(key(&canonical));
            true
        })
        .collect()
}

/// Benutzerslash in Autark: bisherige Skills/Befehle (inkl. gelieferter
/// Workspace-Vorlagen) plus portable Skills. Kein automatischer Aufruf.
pub fn invocation_catalog(
    home: &Path,
    repositories: &[(String, PathBuf)],
) -> Vec<(SkillInfo, PathBuf)> {
    let mut all = Vec::new();
    for (origin, root) in super::search_roots(home, repositories) {
        all.extend(super::entries_in(root, &origin));
        all.extend(entries(root, &origin, PORTABLE_SKILLS));
    }
    dedup(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time after epoch")
                .as_nanos();
            let root = std::env::temp_dir()
                .join(format!("verwalter-skills-{}-{time}", std::process::id()));
            fs::create_dir_all(&root).expect("fixture root");
            Self(root)
        }
        fn write(&self, name: &str, body: &str) {
            let path = self.0.join(name);
            let parent = path.parent().expect("fixture parent");
            fs::create_dir_all(parent).expect("fixture directory");
            fs::write(path, body).expect("fixture skill");
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn autark_metadata_and_lazy_lookup_agree_bundled_stays_slash_only() {
        let f = Fixture::new();
        let body = "---\nname: alpha\ndescription: user summary\n---\nSENSITIVE_BODY_SENTINEL";
        f.write("home/.claude/skills/alpha/SKILL.md", body);
        f.write(
            "home/.agents/skills/portable/SKILL.md",
            "---\nname: portable\ndescription: shared\n---\nPORTABLE_BODY",
        );
        f.write(
            "repo/.agents/skills/alpha/SKILL.md",
            "---\nname: alpha\ndescription: duplicate\n---\nignored",
        );
        f.write(
            "repo/.agents/skills/project/SKILL.md",
            "---\nname: project\ndescription: project summary\n---\nPROJECT_BODY",
        );
        f.write(
            "cwd/.claude/skills/plan/SKILL.md",
            "---\nname: plan\ndescription: built-in\n---\nSLASH_ONLY",
        );
        f.write(
            "cwd/.agents/skills/workspace/SKILL.md",
            "---\nname: workspace\ndescription: workspace summary\n---\nWORKSPACE_BODY",
        );
        let home = f.0.join("home");
        let cwd = f.0.join("cwd");
        let roots = vec![("repo".to_owned(), f.0.join("repo"))];
        let catalog = autark_catalog(&home, &cwd, &roots);
        let names = catalog
            .iter()
            .map(|(skill, _)| skill.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["alpha", "portable", "project", "workspace"]);
        assert_eq!(catalog[0].0.description, "user summary");
        assert!(
            !catalog
                .iter()
                .any(|(skill, _)| skill.description.contains("BODY"))
        );
        assert!(
            fs::read_to_string(&catalog[0].1)
                .expect("fixture skill body")
                .contains("SENSITIVE_BODY_SENTINEL")
        );
        let mut invocation_roots = roots;
        invocation_roots.push(("cwd".to_owned(), cwd));
        assert!(
            invocation_catalog(&home, &invocation_roots)
                .iter()
                .any(|(skill, _)| skill.name == "plan")
        );
        let native = super::super::collect(&home, &invocation_roots);
        assert!(native.iter().any(|skill| skill.name == "alpha"));
        assert!(
            !native
                .iter()
                .any(|skill| skill.name == "portable" || skill.name == "project")
        );
    }

    #[cfg(unix)]
    #[test]
    fn project_skill_symlink_cannot_export_sibling() {
        let f = Fixture::new();
        f.write(
            "outside/SKILL.md",
            "---\nname: leaked\ndescription: private\n---\nbody",
        );
        let skills_dir = f.0.join("repo/.agents/skills");
        fs::create_dir_all(&skills_dir).expect("fixture skills directory");
        std::os::unix::fs::symlink(f.0.join("outside"), f.0.join("repo/.agents/skills/escape"))
            .expect("fixture skill symlink");
        let catalog = autark_catalog(
            &f.0.join("home"),
            &f.0.join("cwd"),
            &[("repo".into(), f.0.join("repo"))],
        );
        assert!(catalog.is_empty());
    }
}
