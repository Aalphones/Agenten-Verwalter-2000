//! Gemeinsame, begrenzte Anweisungsbrücke. Native Agenten laden ihre eigenen
//! Konventionen selbst; nur Autark lädt zusätzlich die portablen AGENTS-Regeln.
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use super::settings::CLAUDE_DIR;

const AGENTS_FILE: &str = "AGENTS.md";
const USER_FILE: &str = "CLAUDE.md";
const PROJECT_FILES: [&str; 3] = ["CLAUDE.md", ".claude/CLAUDE.md", "CLAUDE.local.md"];
const MAX_PRIMARY_BYTES: u64 = 64 * 1024;
const MAX_IMPORT_BYTES: u64 = 32 * 1024;
const MAX_TOTAL_BYTES: u64 = 128 * 1024;
const MAX_FILES: usize = 64;
const MAX_WARNINGS: usize = 24;
const MAX_INCLUDE_DEPTH: usize = 5;
const BYTE_ORDER_MARK: char = '\u{feff}';

#[derive(Default)]
pub struct Collected {
    pub files: Vec<(PathBuf, String)>,
    pub warnings: Vec<String>,
    hidden_warnings: usize,
}

impl Collected {
    /// Keine stillen Kürzungen: der Agent erfährt, welche Regeln nicht im Paket
    /// stehen, und darf sie nur innerhalb der eigenen Freigabe nachlesen.
    pub fn warning_section(&self) -> Option<String> {
        if self.warnings.is_empty() {
            return None;
        }
        let mut text = format!(
            "# Anweisungsdateien: nicht geladen\n\n{}",
            self.warnings.join("\n")
        );
        if self.hidden_warnings > 0 {
            text.push_str(&format!("\nWeitere {} Hinweise wurden gesammelt, Details begrenzt. Prüfe nur die für diese Aufgabe notwendigen Regeln.", self.hidden_warnings));
        }
        text.push_str("\nBei für die Aufgabe notwendigen Regeln vor der Arbeit nachfragen bzw. im freigegebenen Geltungsbereich nachlesen. Keine fremden oder sensiblen Dateien eigenmächtig laden.");
        Some(text)
    }
}

/// CLAUDE.md-Brücke für native Übersetzer; deren AGENTS/GEMINI-Regeln
/// bleiben bei ihrer nativen Erkennung und werden hier nicht doppelt geladen.
pub fn collect(home: &Path, cwd: &Path, add_dirs: &[PathBuf]) -> Collected {
    collect_rules(home, cwd, add_dirs, false)
}

/// Autark hat keine native Erkennung: portable Benutzerregeln und die
/// AGENTS.md genau der freigegebenen Arbeitsordner zusätzlich laden.
pub fn collect_autark(home: &Path, cwd: &Path, add_dirs: &[PathBuf]) -> Collected {
    collect_rules(home, cwd, add_dirs, true)
}

fn collect_rules(home: &Path, cwd: &Path, add_dirs: &[PathBuf], autark: bool) -> Collected {
    let claude = home.join(CLAUDE_DIR);
    let portable = home.join(".agents");
    // Der Benutzer kann .claude (oder ausdrücklich dessen knowledge-Ordner)
    // an seine gemeinsame Bibliothek verknüpfen. Nur diese Wurzeln erlauben.
    let mut user_scope = canonical_roots(&[claude.clone(), claude.join("knowledge")]);
    if autark {
        user_scope.extend(canonical_roots(std::slice::from_ref(&portable)));
    }
    let mut candidates: Vec<(PathBuf, Vec<PathBuf>)> = Vec::new();
    if !home.as_os_str().is_empty() && autark {
        candidates.push((portable.join(AGENTS_FILE), user_scope.clone()));
        candidates.push((claude.join(AGENTS_FILE), user_scope.clone()));
    }
    if !home.as_os_str().is_empty() {
        candidates.push((claude.join(USER_FILE), user_scope));
    }
    for root in std::iter::once(cwd).chain(add_dirs.iter().map(PathBuf::as_path)) {
        let scope = canonical_roots(&[root.to_path_buf()]);
        if autark {
            candidates.push((root.join(AGENTS_FILE), scope.clone()));
        }
        candidates.extend(
            PROJECT_FILES
                .iter()
                .map(|file| (root.join(file), scope.clone())),
        );
    }
    let mut collector = Collector {
        home,
        seen: HashSet::new(),
        bytes: 0,
        result: Collected::default(),
    };
    // Alle primären Regeln zuerst reservieren, damit ein großes optionales
    // @-Import-Netz kein späteres Projekt-Verzeichnis verdrängt.
    let mut imports = Vec::new();
    for (path, scope) in candidates {
        if let Some(found) = collector.add_file(&path, &scope, false) {
            imports.push((found, scope));
        }
    }
    let primary_files = std::mem::take(&mut collector.result.files);
    for (source, (paths, scope)) in primary_files.into_iter().zip(imports) {
        collector.result.files.push(source);
        for path in paths {
            collector.include(&path, &scope, 1);
        }
    }
    eprintln!(
        "Anweisungspaket: {} Dateien, {} Bytes, {} Hinweise",
        collector.result.files.len(),
        collector.bytes,
        collector.result.warnings.len() + collector.result.hidden_warnings
    );
    collector.result
}

fn canonical_roots(roots: &[PathBuf]) -> Vec<PathBuf> {
    roots
        .iter()
        .filter_map(|root| fs::canonicalize(root).ok())
        .collect()
}

fn key(path: &Path) -> String {
    let value = path.to_string_lossy().into_owned();
    if cfg!(windows) {
        value.to_lowercase()
    } else {
        value
    }
}

fn inside(path: &Path, root: &Path) -> bool {
    if cfg!(windows) {
        let p = key(path).replace('\\', "/");
        let r = key(root).replace('\\', "/");
        p == r || p.starts_with(&format!("{}/", r.trim_end_matches('/')))
    } else {
        path.starts_with(root)
    }
}

fn read_bounded(path: &Path, limit: u64) -> Result<String, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(limit.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > limit {
        return Err(format!("größer als {limit} Bytes"));
    }
    String::from_utf8(bytes)
        .map(|text| text.trim_start_matches(BYTE_ORDER_MARK).to_owned())
        .map_err(|_| "keine UTF-8-Textdatei".to_owned())
}

/// AGENTS.md eines ausdrücklich hinzugefügten Repositories für native
/// Wrapper, die dort nicht automatisch suchen. Bewahrt die bisherige Grenze.
pub fn agents_section(folder: &Path, max_bytes: u64) -> Option<String> {
    let file = folder.join(AGENTS_FILE);
    let resolved = match fs::canonicalize(&file) {
        Ok(path) => path,
        Err(error) if error.kind() == ErrorKind::NotFound => return None,
        Err(error) => {
            return Some(format!(
                "--- {AGENTS_FILE} ---\nNicht geladen: {} ({error}).",
                file.display()
            ));
        }
    };
    let heading = format!("--- {AGENTS_FILE} aus {} ---", folder.display());
    if !fs::canonicalize(folder).is_ok_and(|root| inside(&resolved, &root)) {
        return Some(format!(
            "{heading}\nNicht geladen: Verknüpfung außerhalb des freigegebenen Repositories."
        ));
    }
    match read_bounded(&resolved, max_bytes) {
        Ok(text) => Some(format!("{heading}\n{}", text.trim())),
        Err(error) => Some(format!(
            "{heading}\nNicht geladen ({error}). Lies {} vor der Arbeit im freigegebenen Repository.",
            file.display()
        )),
    }
}

struct Collector<'a> {
    home: &'a Path,
    seen: HashSet<String>,
    bytes: u64,
    result: Collected,
}

impl Collector<'_> {
    fn warning(&mut self, path: &Path, why: &str) {
        let note = format!("- {}: {why}", path.display());
        if self.result.warnings.len() < MAX_WARNINGS {
            eprintln!("Anweisungsdatei nicht geladen: {note}");
            self.result.warnings.push(note);
        } else {
            self.result.hidden_warnings += 1;
        }
    }

    fn add_file(&mut self, path: &Path, scope: &[PathBuf], imported: bool) -> Option<Vec<PathBuf>> {
        let resolved = match fs::canonicalize(path) {
            Ok(path) => path,
            Err(error) if !imported && error.kind() == ErrorKind::NotFound => return None,
            Err(error) => {
                self.warning(path, &format!("nicht lesbar ({error})"));
                return None;
            }
        };
        if !scope.iter().any(|root| inside(&resolved, root)) {
            self.warning(path, "außerhalb des freigegebenen Geltungsbereichs");
            return None;
        }
        if imported && !is_instruction_file(&resolved) {
            self.warning(path, "Import ist keine erlaubte Markdown-/Text-Anweisung");
            return None;
        }
        if self.seen.contains(&key(&resolved)) {
            return None;
        }
        let limit = if imported {
            MAX_IMPORT_BYTES
        } else {
            MAX_PRIMARY_BYTES
        };
        let available = MAX_TOTAL_BYTES.saturating_sub(self.bytes).min(limit);
        if self.seen.len() >= MAX_FILES || available == 0 {
            self.warning(path, "Grenze des Anweisungspakets erreicht");
            return None;
        }
        let text = match read_bounded(&resolved, available) {
            Ok(text) => text,
            Err(error) => {
                self.warning(path, &error);
                return None;
            }
        };
        self.seen.insert(key(&resolved));
        self.bytes += text.len() as u64;
        let includes = self.includes_of(&text, path);
        self.result.files.push((path.to_path_buf(), text));
        Some(includes)
    }

    fn include(&mut self, path: &Path, scope: &[PathBuf], depth: usize) {
        if depth > MAX_INCLUDE_DEPTH {
            self.warning(path, "maximale Importtiefe erreicht");
            return;
        }
        if let Some(includes) = self.add_file(path, scope, true) {
            for include in includes {
                self.include(&include, scope, depth + 1);
            }
        }
    }

    fn includes_of(&self, text: &str, file: &Path) -> Vec<PathBuf> {
        let folder = file.parent().unwrap_or(Path::new(""));
        let mut includes = Vec::new();
        let mut is_fenced = false;
        for line in text.lines() {
            if line.trim_start().starts_with("```") {
                is_fenced = !is_fenced;
                continue;
            }
            if is_fenced {
                continue;
            }
            for word in outside_inline_code(line).split_whitespace() {
                if let Some(path) = self.include_path(word, folder) {
                    includes.push(path);
                }
            }
        }
        includes
    }

    /// Erfasst auch Claudes relatives @datei.md; Erwähnungen/E-Mail bleiben
    /// normaler Text. Augenfällige Pfadimporte anderer Dateitypen werden
    /// vom sicheren Leser ausdrücklich abgelehnt statt blind geladen.
    fn include_path(&self, word: &str, folder: &Path) -> Option<PathBuf> {
        let target = word.strip_prefix('@')?.trim_end_matches([',', ';', ')']);
        if let Some(rest) = target.strip_prefix("~/") {
            return Some(self.home.join(rest));
        }
        let path = Path::new(target);
        let explicit = target.starts_with("./")
            || target.starts_with("../")
            || target.starts_with(".\\")
            || target.starts_with("..\\")
            || path.is_absolute();
        if explicit || is_instruction_file(path) {
            return Some(folder.join(path));
        }
        None
    }
}

fn is_instruction_file(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|ext| {
            ["md", "markdown", "mdx", "txt"]
                .iter()
                .any(|allowed| ext.eq_ignore_ascii_case(allowed))
        })
}

fn outside_inline_code(line: &str) -> String {
    line.split('`').step_by(2).collect::<Vec<&str>>().join(" ")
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
            let root =
                std::env::temp_dir().join(format!("verwalter-rules-{}-{time}", std::process::id()));
            fs::create_dir_all(&root).expect("fixture root");
            Self(root)
        }
        fn write(&self, name: &str, body: &str) -> PathBuf {
            let path = self.0.join(name);
            let parent = path.parent().expect("fixture parent");
            fs::create_dir_all(parent).expect("fixture directory");
            fs::write(&path, body).expect("fixture rules");
            path
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn native_bridge_and_autark_scopes_once_and_in_order() {
        let f = Fixture::new();
        f.write(
            "home/.claude/CLAUDE.md",
            "global @knowledge/main.md @knowledge/main.md",
        );
        f.write("home/.claude/knowledge/main.md", "global imported");
        f.write("home/.agents/AGENTS.md", "portable user");
        f.write("home/.codex/AGENTS.md", "native-private");
        f.write("home/.gemini/GEMINI.md", "gemini-private");
        f.write("cwd/AGENTS.md", "portable cwd");
        f.write(
            "repo/CLAUDE.md",
            "project @./local.md @../secret.md @./.env",
        );
        f.write("repo/local.md", "local included");
        f.write("repo/.env", "secret token");
        f.write("repo/AGENTS.md", "portable repo");
        f.write("secret.md", "external secret");
        let home = f.0.join("home");
        let cwd = f.0.join("cwd");
        let repo = f.0.join("repo");
        let native = collect(&home, &cwd, &[repo.clone(), repo.clone()]);
        let native_body = native
            .files
            .iter()
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            native_body,
            vec![
                "global @knowledge/main.md @knowledge/main.md",
                "global imported",
                "project @./local.md @../secret.md @./.env",
                "local included"
            ]
        );
        assert_eq!(native.warnings.len(), 2);
        let all = collect_autark(&home, &cwd, &[repo.clone(), repo]);
        assert_eq!(all.files.len(), 7);
        let body = all
            .files
            .iter()
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            body.contains("portable cwd")
                && body.contains("portable repo")
                && body.contains("portable user")
        );
        assert!(
            !body.contains("native-private")
                && !body.contains("gemini-private")
                && !body.contains("external secret")
                && !body.contains("secret token")
        );
        let warning = all.warning_section().expect("fixture warning");
        assert!(warning.contains("nicht geladen"));
    }

    #[test]
    fn bounds_keep_primary_and_report_omissions() {
        let f = Fixture::new();
        f.write("home/.claude/CLAUDE.md", "@large.md @one.md");
        f.write(
            "home/.claude/large.md",
            &"x".repeat(MAX_IMPORT_BYTES as usize + 1),
        );
        for n in 1..=6 {
            f.write(
                &format!(
                    "home/.claude/{}.md",
                    if n == 1 {
                        "one".to_owned()
                    } else {
                        n.to_string()
                    }
                ),
                &format!("level {n} @{}.md", n + 1),
            );
        }
        f.write("cwd/CLAUDE.md", "critical project");
        let result = collect(&f.0.join("home"), &f.0.join("cwd"), &[]);
        assert!(
            result
                .files
                .iter()
                .any(|(_, text)| text == "critical project")
        );
        assert!(result.warnings.iter().any(|w| w.contains("größer")));
        assert!(result.warnings.iter().any(|w| w.contains("Importtiefe")));
        assert!(
            !result
                .files
                .iter()
                .any(|(_, text)| text.starts_with("level 6"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn user_knowledge_junction_allowed_project_escape_denied() {
        let f = Fixture::new();
        f.write("home/.claude/CLAUDE.md", "@knowledge/topic.md");
        f.write("library/topic.md", "approved knowledge");
        f.write("project/CLAUDE.md", "@escape.md");
        f.write("other/private.md", "must not leak");
        std::os::unix::fs::symlink(f.0.join("library"), f.0.join("home/.claude/knowledge"))
            .expect("fixture knowledge symlink");
        std::os::unix::fs::symlink(f.0.join("other/private.md"), f.0.join("project/escape.md"))
            .expect("fixture escape symlink");
        let result = collect_autark(&f.0.join("home"), &f.0.join("project"), &[]);
        assert!(
            result
                .files
                .iter()
                .any(|(_, text)| text == "approved knowledge")
        );
        assert!(!result.files.iter().any(|(_, text)| text == "must not leak"));
        assert_eq!(result.warnings.len(), 1);
    }
}
