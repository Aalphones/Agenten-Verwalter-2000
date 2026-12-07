//! Bibliothek ansehen und bearbeiten (ADR 072): Baum aus dem Index, Lesen, atomares Schreiben mit
//! Konfliktprüfung, Löschen in den Papierkorb und Zurückholen. Ob ein Pfad beschrieben oder
//! gelöscht werden darf, entscheidet allein `path_allowed` nach Regeln und nicht nach dem Index,
//! damit eine gerade angelegte Datei schon vor dem nächsten Abgleich speicherbar ist. Ohne
//! `AppHandle`, damit das Prüfprogramm `vault-probe` alles ohne App fahren kann.
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use ignore::gitignore::{Gitignore, GitignoreBuilder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::environment::mirror;
use crate::environment::model::{EnvironmentStatus, MirrorKind, MirrorState};
use crate::error::CommandError;
use crate::filesystem::native_path;
use crate::vault::index::{self, ArtifactRow, FileRow, VaultIndex};
use crate::vault::library::{self, VaultLayout};
use crate::vault::model::{
    LineEnding, MirrorCopy, VaultDeleted, VaultMirror, VaultRestoreOutcome, VaultText, VaultTree,
    VaultTreeArtifact, VaultTreeFile, VaultTreeSection, VaultWrite, VaultWriteOutcome,
};
use crate::vault::scan::{self, MAX_READ_BYTES};
use crate::vault::{extract, meta};

/// Endungen (klein, ohne Punkt), die der Verwalter als Text bearbeitet.
pub const EDITABLE_EXTENSIONS: [&str; 25] = [
    "md", "txt", "html", "htm", "css", "js", "mjs", "cjs", "ts", "tsx", "jsx", "json", "yaml",
    "yml", "xml", "svg", "py", "cmd", "bat", "ps1", "sh", "toml", "csv", "ini", "cfg",
];

pub const OUTSIDE: &str = "Der Pfad liegt außerhalb der Bibliothek.";
pub const NOT_ALLOWED: &str = "Diesen Pfad gibt die Bibliothek nicht frei.";
pub const NOT_EDITABLE: &str = "Diese Datei bearbeitet der Verwalter nicht.";
const TOO_LARGE: &str = "Größer als 2 MB.";
const NOT_TEXT: &str = "Keine Textdatei (kein UTF-8).";
const MISSING_FOLDER: &str = "Der Ordner existiert nicht.";
const MISSING_FILE: &str = "Die Datei gibt es nicht.";
const MISSING_TRASH_ENTRY: &str = "Den Eintrag im Papierkorb gibt es nicht.";

const NOT_COPIED: &str = "Abgleich hat die Datei nicht kopiert.";
const LOCAL_IS_NEWER: &str = "In ~\\.claude liegt eine neuere Fassung.";
const COPY_DIFFERS: &str = "In ~\\.claude weicht die Kopie ab; sie bleibt.";
const COPY_IS_LINKED: &str = "In ~\\.claude führt eine Verknüpfung zur Kopie; sie bleibt.";

const GITIGNORE_FILE: &str = ".gitignore";
const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// Ordner des Papierkorbs im Datenordner: außerhalb der Bibliothek, also weder synchronisiert noch
/// in ihrem Git.
const TRASH_DIR: &str = "bibliothek-papierkorb";
/// Unterordner eines Eintrags für die Datei selbst. So kann eine gelöschte `eintrag.json` nie die
/// Beschreibung des Eintrags treffen.
const TRASH_CONTENT_DIR: &str = "datei";
const TRASH_RECORD_FILE: &str = "eintrag.json";
const TRASH_ID_SUFFIX_CHARS: usize = 8;
pub const TRASH_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// Inhalt der `eintrag.json` eines Papierkorb-Eintrags.
#[derive(Debug, Serialize, Deserialize)]
struct TrashRecord {
    path: String,
    hash: String,
    deleted_ms: i64,
}

pub fn trash_root(data_dir: &Path) -> PathBuf {
    data_dir.join(TRASH_DIR)
}

pub fn is_editable(rel: &str) -> bool {
    let name: &str = rel.rsplit('/').next().unwrap_or(rel);
    name.rsplit_once('.')
        .is_some_and(|(_, extension): (&str, &str)| {
            EDITABLE_EXTENSIONS
                .iter()
                .any(|allowed: &&str| allowed.eq_ignore_ascii_case(extension))
        })
}

/// Der absolute Pfad zu `rel` (Trenner `/`), wenn der Verwalter ihn anfassen darf: innerhalb des
/// Ordners, auf der Erlaubnisliste, nicht von `.gitignore` oder `.vaultignore` der Wurzel
/// ausgeschlossen und über keine Verknüpfung nach draußen. Die Regeln gelten zweimal, für den Pfad
/// wie genannt und für den aufgelösten: eine Verknüpfung innerhalb des Ordners, ein 8.3-Kurzname
/// oder eine andere Schreibweise führt sonst an ihnen vorbei.
pub fn path_allowed(root: &Path, layout: VaultLayout, rel: &str) -> Result<PathBuf, String> {
    let parts: Vec<&str> = safe_parts(rel)?;
    check_rules(root, layout, &parts)?;
    let target: PathBuf = crate::files::checked_path(root, rel).map_err(|_| OUTSIDE.to_owned())?;
    let resolved: String = resolved_rel(root, &parts)?;
    if resolved != rel {
        check_rules(root, layout, &safe_parts(&resolved)?)?;
    }
    Ok(target)
}

/// Die Komponenten eines Pfads, der den Ordner schon der Schreibweise nach nicht verlässt.
fn safe_parts(rel: &str) -> Result<Vec<&str>, String> {
    // `\` trennt unter Windows auch und käme an den Regeln je Komponente vorbei; `:` nennt ein
    // Laufwerk oder einen alternativen Datenstrom.
    if rel.contains(['\\', ':']) {
        return Err(OUTSIDE.to_owned());
    }
    let parts: Vec<&str> = rel.split('/').collect();
    if parts
        .iter()
        .any(|part: &&str| matches!(*part, "" | "." | ".."))
    {
        return Err(OUTSIDE.to_owned());
    }
    // Punkte und Leerzeichen am Ende streicht Windows: geöffnet würde ein anderer Name als geprüft.
    if parts
        .iter()
        .any(|part: &&str| part.starts_with('.') || part.ends_with(['.', ' ']))
    {
        return Err(NOT_ALLOWED.to_owned());
    }
    Ok(parts)
}

fn check_rules(root: &Path, layout: VaultLayout, parts: &[&str]) -> Result<(), String> {
    let Some(top) = parts.first() else {
        return Err(OUTSIDE.to_owned());
    };
    let is_in_folder: bool = parts.len() > 1;
    // Ab drei Komponenten liegt die Datei in einem Unterordner des obersten Ordners.
    let is_in_subfolder: bool = parts.len() > 2;
    let is_listed: bool = library::is_included_top(layout, top, is_in_folder)
        && (!is_in_subfolder || library::is_included_below(layout, top, true));
    if !is_listed || is_ignored(root, parts)? {
        return Err(NOT_ALLOWED.to_owned());
    }
    Ok(())
}

/// Wie der Abgleich: ein ausgeschlossener Ordner schließt alles darunter aus, auch wenn eine
/// spätere Regel eine Datei darin wieder freigäbe. `.vaultignore` geht `.gitignore` vor.
fn is_ignored(root: &Path, parts: &[&str]) -> Result<bool, String> {
    let unreadable = |error: ignore::Error| -> String {
        format!("Die Ignorier-Regeln der Bibliothek sind nicht lesbar: {error}")
    };
    let mut builder = GitignoreBuilder::new(root);
    for name in [GITIGNORE_FILE, scan::IGNORE_FILE] {
        let file: PathBuf = root.join(name);
        if !file.is_file() {
            continue;
        }
        // Eine fehlerhafte Zeile übergeht auch der Abgleich; eine unlesbare Datei sperrt dagegen.
        if let Some(error) = builder.add(&file)
            && error.is_io()
        {
            return Err(unreadable(error));
        }
    }
    let rules: Gitignore = builder.build().map_err(unreadable)?;
    Ok((1..=parts.len()).any(|depth: usize| {
        rules
            .matched(parts[..depth].join("/"), depth < parts.len())
            .is_ignore()
    }))
}

/// Der Pfad, nachdem alle Verknüpfungen des vorhandenen Teils aufgelöst sind, relativ zum Ordner.
/// Für eine Datei, die es noch nicht gibt, zählt der tiefste vorhandene Ordner über ihr —
/// `files::checked_path` lässt einen fehlenden Pfad ungeprüft durch.
fn resolved_rel(root: &Path, parts: &[&str]) -> Result<String, String> {
    let outside = || OUTSIDE.to_owned();
    let real_root: PathBuf = fs::canonicalize(root).map_err(|_| outside())?;
    for present in (0..=parts.len()).rev() {
        let mut candidate: PathBuf = root.to_path_buf();
        candidate.extend(&parts[..present]);
        match fs::canonicalize(&candidate) {
            Ok(real) => {
                let below: &Path = real.strip_prefix(&real_root).map_err(|_| outside())?;
                let mut resolved: Vec<String> = below
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect();
                resolved.extend(
                    parts[present..]
                        .iter()
                        .map(|part: &&str| (*part).to_owned()),
                );
                return Ok(resolved.join("/"));
            }
            // Eine Verknüpfung ins Leere: wohin ein Schreiben durch sie ginge, ist nicht prüfbar.
            Err(error)
                if error.kind() == io::ErrorKind::NotFound
                    && fs::symlink_metadata(&candidate).is_err() => {}
            Err(_) => return Err(outside()),
        }
    }
    Err(outside())
}

/// Der Baum des Bereichs: genau die Dateien des Index, je Artefakt.
pub fn tree(root: &Path, index: &VaultIndex) -> Result<VaultTree, CommandError> {
    let layout: VaultLayout = library::layout(root);
    let (rows, files): (Vec<ArtifactRow>, HashMap<String, FileRow>) = index.with(|connection| {
        Ok((
            index::artifact_rows(connection)?,
            index::all_file_rows(connection)?,
        ))
    })?;
    let mut described: HashMap<String, ArtifactRow> = rows
        .into_iter()
        .map(|row: ArtifactRow| (row.path.clone(), row))
        .collect();
    let mut members: BTreeMap<String, Vec<FileRow>> = BTreeMap::new();
    for file in files.into_values() {
        members.entry(file.artifact.clone()).or_default().push(file);
    }
    let mut artifacts: Vec<VaultTreeArtifact> = members
        .into_iter()
        .map(|(path, files): (String, Vec<FileRow>)| {
            let row: Option<ArtifactRow> = described.remove(&path);
            tree_artifact(root, layout, path, row, files)
        })
        .collect();
    artifacts.sort_by_cached_key(|artifact: &VaultTreeArtifact| {
        (
            artifact.group.clone(),
            artifact.subgroup.clone(),
            artifact.title.to_lowercase(),
            artifact.path.clone(),
        )
    });
    Ok(VaultTree { layout, artifacts })
}

/// `row` fehlt bei einer einzelnen Datei, die der Abgleich nicht lesen konnte; sie steht trotzdem
/// im Baum, mit ihrem Dateinamen als Titel.
fn tree_artifact(
    root: &Path,
    layout: VaultLayout,
    path: String,
    row: Option<ArtifactRow>,
    mut files: Vec<FileRow>,
) -> VaultTreeArtifact {
    files.sort_by(|left: &FileRow, right: &FileRow| left.path.cmp(&right.path));
    let is_folder: bool = files.iter().any(|file: &FileRow| file.path != path);
    let (title, description, kind): (String, String, String) = match row {
        Some(row) => (row.title, row.description, row.kind),
        None => (
            path.rsplit('/').next().unwrap_or(&path).to_owned(),
            String::new(),
            files
                .first()
                .map(|file: &FileRow| file.kind.clone())
                .unwrap_or_default(),
        ),
    };
    let place: library::Place = library::place(layout, &path);
    VaultTreeArtifact {
        path,
        title,
        description,
        kind,
        group: place.group.to_owned(),
        subgroup: place.subgroup,
        is_folder,
        files: files
            .into_iter()
            .map(|file: FileRow| tree_file(root, layout, file))
            .collect(),
    }
}

/// Bytes vom Anfang einer Markdown-Datei, in denen der Kopf mit `beispiel` stehen muss.
const HEAD_BYTES: u64 = 2048;

/// Die `## `-Überschriften einer Markdown-Datei mit `beispiel` im Kopf; leer bei jeder anderen
/// Datei und wenn sie nicht lesbar ist.
fn example_sections(root: &Path, layout: VaultLayout, row: &FileRow) -> Vec<VaultTreeSection> {
    if row.error.is_some()
        || !row.path.to_ascii_lowercase().ends_with(".md")
        || u64::try_from(row.size).map_or(true, |size: u64| size > MAX_READ_BYTES)
    {
        return Vec::new();
    }
    let Ok(target) = path_allowed(root, layout, &row.path) else {
        return Vec::new();
    };
    let mut head: Vec<u8> = Vec::new();
    let read_head = fs::File::open(&target)
        .and_then(|file: fs::File| file.take(HEAD_BYTES).read_to_end(&mut head));
    if read_head.is_err() {
        return Vec::new();
    }
    let head_text: String = String::from_utf8_lossy(&head).replace("\r\n", "\n");
    let has_example: bool = meta::split_frontmatter(&head_text)
        .0
        .is_some_and(|yaml: &str| meta::parse_yaml(yaml).example.is_some());
    if !has_example {
        return Vec::new();
    }
    let Ok(bytes) = fs::read(&target) else {
        return Vec::new();
    };
    let (_, body): (bool, &[u8]) = split_bom(&bytes);
    let Ok(text) = std::str::from_utf8(body) else {
        return Vec::new();
    };
    extract::level_two_headings(&text.replace("\r\n", "\n"))
        .into_iter()
        .map(|(line, title): (u32, String)| VaultTreeSection { line, title })
        .collect()
}

fn tree_file(root: &Path, layout: VaultLayout, row: FileRow) -> VaultTreeFile {
    let fits: bool = u64::try_from(row.size).is_ok_and(|size: u64| size <= MAX_READ_BYTES);
    let editable: bool = row.error.is_none() && fits && is_editable(&row.path);
    let sections: Vec<VaultTreeSection> = example_sections(root, layout, &row);
    VaultTreeFile {
        sections,
        path: row.path,
        size: row.size,
        modified_ms: row.modified_ms,
        editable,
    }
}

fn editable_path(root: &Path, layout: VaultLayout, rel: &str) -> Result<PathBuf, CommandError> {
    let target: PathBuf = path_allowed(root, layout, rel).map_err(CommandError::Internal)?;
    if !is_editable(rel) {
        return Err(refused(NOT_EDITABLE));
    }
    Ok(target)
}

/// Der Text einer Datei mit `\n` als Zeilenende, dazu was zum unveränderten Zurückschreiben nötig
/// ist, und der Hash der Bytes auf der Platte.
pub fn read_text(root: &Path, layout: VaultLayout, rel: &str) -> Result<VaultText, CommandError> {
    let target: PathBuf = editable_path(root, layout, rel)?;
    let metadata: fs::Metadata = fs::metadata(&target).map_err(|error| named(&target, &error))?;
    if metadata.len() > MAX_READ_BYTES {
        return Err(refused(TOO_LARGE));
    }
    let bytes: Vec<u8> = fs::read(&target).map_err(|error| named(&target, &error))?;
    let (bom, body): (bool, &[u8]) = split_bom(&bytes);
    let text: &str = std::str::from_utf8(body).map_err(|_| refused(NOT_TEXT))?;
    Ok(VaultText {
        path: rel.to_owned(),
        text: text.replace("\r\n", "\n"),
        hash: scan::hash_hex(&bytes),
        modified_ms: modified_ms(&metadata),
        line_ending: detect_line_ending(text),
        bom,
    })
}

/// Ob die Datei mit einem UTF-8-BOM beginnt, und der Inhalt dahinter.
pub fn split_bom(bytes: &[u8]) -> (bool, &[u8]) {
    match bytes.strip_prefix(&UTF8_BOM) {
        Some(rest) => (true, rest),
        None => (false, bytes),
    }
}

pub fn detect_line_ending(text: &str) -> LineEnding {
    if text.contains("\r\n") {
        LineEnding::Crlf
    } else {
        LineEnding::Lf
    }
}

pub fn to_disk_bytes(text: &str, line_ending: LineEnding, bom: bool) -> Vec<u8> {
    // Erst vereinheitlichen, damit ein schon vorhandenes `\r\n` nicht verdoppelt wird.
    let mut content: String = text.replace("\r\n", "\n");
    if line_ending == LineEnding::Crlf {
        content = content.replace('\n', "\r\n");
    }
    let mut bytes: Vec<u8> = Vec::with_capacity(content.len() + UTF8_BOM.len());
    if bom {
        bytes.extend_from_slice(&UTF8_BOM);
    }
    bytes.extend_from_slice(content.as_bytes());
    bytes
}

/// Speichert oder legt an. `Saved` kommt ohne Aussage über `~\.claude` zurück
/// (`NotMirrored`); gespiegelt wird beim Aufrufer.
pub fn write_text(
    root: &Path,
    layout: VaultLayout,
    request: &VaultWrite,
) -> Result<VaultWriteOutcome, CommandError> {
    let target: PathBuf = editable_path(root, layout, &request.path)?;
    if !target.parent().is_some_and(Path::is_dir) {
        return Err(refused(MISSING_FOLDER));
    }
    let bytes: Vec<u8> = to_disk_bytes(&request.text, request.line_ending, request.bom);
    if bytes.len() as u64 > MAX_READ_BYTES {
        return Err(refused(TOO_LARGE));
    }
    if let Some(conflict) = conflict_of(&target, request)? {
        return Ok(conflict);
    }
    replace_atomically(&target, |temp: &Path| write_synced(temp, &bytes))?;
    // Die Datei ist gespeichert: eine nicht lesbare Änderungszeit macht daraus keinen Fehler.
    let modified: i64 = fs::metadata(&target)
        .map(|metadata: fs::Metadata| modified_ms(&metadata))
        .unwrap_or(0);
    Ok(VaultWriteOutcome::Saved {
        hash: scan::hash_hex(&bytes),
        modified_ms: modified,
        size: bytes.len() as i64,
        mirror: VaultMirror::NotMirrored,
        environment: None,
    })
}

/// `Some`, wenn nicht geschrieben werden darf: die neue Datei gibt es schon, oder auf der Platte
/// liegt nicht mehr der Stand, den der Benutzer geöffnet hat.
fn conflict_of(
    target: &Path,
    request: &VaultWrite,
) -> Result<Option<VaultWriteOutcome>, CommandError> {
    let Some(expected) = &request.expected_hash else {
        let exists: bool = fs::symlink_metadata(target).is_ok();
        return Ok(exists.then_some(VaultWriteOutcome::Exists));
    };
    if request.force {
        return Ok(None);
    }
    match fs::read(target) {
        Ok(bytes) if scan::hash_hex(&bytes) == *expected => Ok(None),
        Ok(_) => {
            let metadata: fs::Metadata =
                fs::metadata(target).map_err(|error| named(target, &error))?;
            Ok(Some(VaultWriteOutcome::Changed {
                modified_ms: modified_ms(&metadata),
            }))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(Some(VaultWriteOutcome::Changed { modified_ms: 0 }))
        }
        Err(error) => Err(named(target, &error)),
    }
}

/// Füllt eine Temp-Datei im Zielordner und benennt sie auf das Ziel um: nie steht dort eine halbe
/// Datei. Der Punkt am Anfang hält die Temp-Datei aus dem Abgleich heraus.
fn replace_atomically(
    target: &Path,
    fill: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), CommandError> {
    let name: String = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temp: PathBuf =
        target.with_file_name(format!(".{name}.verwalter-{}.tmp", Uuid::new_v4().simple()));
    if let Err(error) = fill(&temp).and_then(|()| fs::rename(&temp, target)) {
        if let Err(cleanup) = fs::remove_file(&temp)
            && cleanup.kind() != io::ErrorKind::NotFound
        {
            eprintln!("Temp-Datei {} bleibt liegen: {cleanup}", temp.display());
        }
        return Err(named(target, &error));
    }
    Ok(())
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// Verschiebt eine Datei in den Papierkorb und nimmt die gleiche Kopie unter `claude_dir` mit:
/// sonst bliebe ein gelöschter Skill für Agenten aktiv, weil der Abgleich nie löscht.
pub fn delete_file(
    root: &Path,
    layout: VaultLayout,
    rel: &str,
    trash_root: &Path,
    claude_dir: &Path,
) -> Result<VaultDeleted, CommandError> {
    let target: PathBuf = path_allowed(root, layout, rel).map_err(CommandError::Internal)?;
    if !fs::symlink_metadata(&target).is_ok_and(|metadata: fs::Metadata| metadata.is_file()) {
        return Err(refused(MISSING_FILE));
    }
    let deleted_ms: i64 = now_ms();
    let suffix: String = Uuid::new_v4()
        .simple()
        .to_string()
        .chars()
        .take(TRASH_ID_SUFFIX_CHARS)
        .collect();
    let trash_id: String = format!("{deleted_ms}-{suffix}");
    let entry_dir: PathBuf = trash_root.join(&trash_id);
    let hash: String = match move_to_trash(&target, &entry_dir, rel, deleted_ms) {
        Ok(hash) => hash,
        Err(error) => {
            // Das Original liegt noch an seinem Ort: der halbe Eintrag ist wertlos.
            remove_entry(&entry_dir);
            return Err(error);
        }
    };
    let mirror_copy: MirrorCopy = remove_mirror_copy(layout, claude_dir, rel, &hash);
    Ok(VaultDeleted {
        path: rel.to_owned(),
        trash_id,
        mirror_copy,
    })
}

/// Kopieren und vergleichen, dann erst entfernen: Bibliothek und Papierkorb liegen oft auf
/// verschiedenen Laufwerken, ein `rename` geht dort nicht. Gibt den Hash der Datei zurück.
fn move_to_trash(
    source: &Path,
    entry_dir: &Path,
    rel: &str,
    deleted_ms: i64,
) -> Result<String, CommandError> {
    let kept: PathBuf = trashed_file(entry_dir, rel);
    if let Some(parent) = kept.parent() {
        fs::create_dir_all(parent).map_err(|error| named(parent, &error))?;
    }
    fs::copy(source, &kept).map_err(|error| named(&kept, &error))?;
    let copied: Vec<u8> = fs::read(&kept).map_err(|error| named(&kept, &error))?;
    let source_size: u64 = fs::metadata(source)
        .map_err(|error| named(source, &error))?
        .len();
    if copied.len() as u64 != source_size {
        return Err(CommandError::Io(format!(
            "{}: Die Kopie im Papierkorb ist unvollständig.",
            source.display()
        )));
    }
    let record = TrashRecord {
        path: rel.to_owned(),
        hash: scan::hash_hex(&copied),
        deleted_ms,
    };
    let record_file: PathBuf = entry_dir.join(TRASH_RECORD_FILE);
    let json: Vec<u8> = serde_json::to_vec_pretty(&record)
        .map_err(|error| CommandError::Internal(error.to_string()))?;
    write_synced(&record_file, &json).map_err(|error| named(&record_file, &error))?;
    fs::remove_file(source).map_err(|error| named(source, &error))?;
    Ok(record.hash)
}

/// Läuft nach dem Löschen und scheitert deshalb nie: was nicht geht, steht in `Kept`.
fn remove_mirror_copy(layout: VaultLayout, claude_dir: &Path, rel: &str, hash: &str) -> MirrorCopy {
    if layout != VaultLayout::Library || mirror::entry_of(rel).is_none() {
        return MirrorCopy::NotMirrored;
    }
    let kept = |reason: &str| -> MirrorCopy {
        MirrorCopy::Kept {
            reason: reason.to_owned(),
        }
    };
    let not_removed = |error: io::Error| -> MirrorCopy {
        kept(&format!(
            "In ~\\.claude ließ sich die Kopie nicht entfernen: {error}"
        ))
    };
    let relative: PathBuf = native_path(rel);
    let copy: PathBuf = claude_dir.join(&relative);
    let metadata: fs::Metadata = match fs::symlink_metadata(&copy) {
        Ok(metadata) => metadata,
        // Auch wenn eine Verknüpfung in die Bibliothek führt: mit dem Original ist die Kopie weg.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return MirrorCopy::Removed,
        Err(error) => return not_removed(error),
    };
    // Wie beim Spiegeln: durch eine Verknüpfung wird nie geändert.
    if mirror::is_protected(claude_dir, &relative) {
        return kept(COPY_IS_LINKED);
    }
    if !metadata.is_file() {
        return kept(COPY_DIFFERS);
    }
    match fs::read(&copy) {
        Ok(bytes) if scan::hash_hex(&bytes) == hash => match fs::remove_file(&copy) {
            Ok(()) => MirrorCopy::Removed,
            Err(error) => not_removed(error),
        },
        Ok(_) => kept(COPY_DIFFERS),
        Err(error) => not_removed(error),
    }
}

/// Legt eine gelöschte Datei an ihren Ort zurück, ohne etwas zu überschreiben, und leert den
/// Eintrag. `Restored` kommt wie `Saved` ohne Aussage über `~\.claude` zurück.
pub fn restore_file(
    root: &Path,
    trash_root: &Path,
    trash_id: &str,
) -> Result<VaultRestoreOutcome, CommandError> {
    // Die Kennung kommt aus der Oberfläche und darf nie aus dem Papierkorb herausführen.
    let is_id: bool = !trash_id.is_empty()
        && trash_id
            .chars()
            .all(|character: char| character.is_ascii_alphanumeric() || character == '-');
    if !is_id {
        return Err(refused(MISSING_TRASH_ENTRY));
    }
    let entry_dir: PathBuf = trash_root.join(trash_id);
    let record: TrashRecord =
        read_record(&entry_dir).ok_or_else(|| refused(MISSING_TRASH_ENTRY))?;
    let target: PathBuf =
        path_allowed(root, library::layout(root), &record.path).map_err(CommandError::Internal)?;
    if fs::symlink_metadata(&target).is_ok() {
        return Ok(VaultRestoreOutcome::Exists { path: record.path });
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|error| named(parent, &error))?;
    }
    let kept: PathBuf = trashed_file(&entry_dir, &record.path);
    // `fs::copy` behält unter Windows die Änderungszeit, nach der sich die Richtung beim Spiegeln
    // richtet: eine zurückgeholte Datei gilt nicht als neuer als vor dem Löschen.
    replace_atomically(&target, |temp: &Path| fs::copy(&kept, temp).map(|_| ()))?;
    remove_entry(&entry_dir);
    Ok(VaultRestoreOutcome::Restored {
        path: record.path,
        mirror: VaultMirror::NotMirrored,
        environment: None,
    })
}

/// Entfernt Einträge, die länger als `max_age` im Papierkorb liegen. Was keine lesbare
/// `eintrag.json` hat, bleibt: sein Alter ist unbekannt.
pub fn purge_trash(trash_root: &Path, max_age: Duration) {
    let Ok(listing) = fs::read_dir(trash_root) else {
        return;
    };
    let max_age_ms: i64 = i64::try_from(max_age.as_millis()).unwrap_or(i64::MAX);
    let limit: i64 = now_ms().saturating_sub(max_age_ms);
    for entry in listing.flatten() {
        if !entry
            .file_type()
            .is_ok_and(|kind: fs::FileType| kind.is_dir())
        {
            continue;
        }
        if read_record(&entry.path()).is_some_and(|record: TrashRecord| record.deleted_ms < limit) {
            remove_entry(&entry.path());
        }
    }
}

fn trashed_file(entry_dir: &Path, rel: &str) -> PathBuf {
    entry_dir.join(TRASH_CONTENT_DIR).join(native_path(rel))
}

fn read_record(entry_dir: &Path) -> Option<TrashRecord> {
    let bytes: Vec<u8> = fs::read(entry_dir.join(TRASH_RECORD_FILE)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn remove_entry(entry_dir: &Path) {
    if let Err(error) = fs::remove_dir_all(entry_dir)
        && error.kind() != io::ErrorKind::NotFound
    {
        eprintln!(
            "Papierkorb-Eintrag {} nicht entfernt: {error}",
            entry_dir.display()
        );
    }
}

/// Was nach einem Spiegel-Lauf über die Datei `saved` und ihre Kopie `copy` zu sagen ist. „Gleich“
/// laut Abgleich reicht nicht: Konfliktkopien und Skill-Ordner ohne `SKILL.md` sieht er nicht, und
/// für sie darf nicht „gespiegelt“ dastehen — dafür zählt am Ende der Inhalt beider Dateien.
pub fn mirror_state(
    status: &EnvironmentStatus,
    kind: MirrorKind,
    name: &str,
    saved: &Path,
    copy: &Path,
) -> VaultMirror {
    if let Some(message) = &status.master_error {
        return VaultMirror::Failed {
            message: message.clone(),
        };
    }
    let state: Option<MirrorState> = status
        .diffs
        .iter()
        .find(|diff| diff.kind == kind && diff.name.to_lowercase() == name.to_lowercase())
        .map(|diff| diff.state);
    let pending = |reason: &str| -> VaultMirror {
        VaultMirror::Pending {
            reason: reason.to_owned(),
        }
    };
    match state {
        Some(MirrorState::MasterNewer | MirrorState::OnlyMaster) => pending(NOT_COPIED),
        Some(MirrorState::LocalNewer) => pending(LOCAL_IS_NEWER),
        Some(MirrorState::OnlyLocal) | None => match (fs::read(saved), fs::read(copy)) {
            (Ok(expected), Ok(found)) if expected == found => VaultMirror::Mirrored,
            _ => pending(NOT_COPIED),
        },
    }
}

fn modified_ms(metadata: &fs::Metadata) -> i64 {
    metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .and_then(|elapsed: Duration| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0)
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn refused(sentence: &str) -> CommandError {
    CommandError::Internal(sentence.to_owned())
}

/// Ein Dateisystemfehler, der die Datei nennt.
fn named(path: &Path, error: &io::Error) -> CommandError {
    CommandError::Io(format!("{}: {error}", path.display()))
}
