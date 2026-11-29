//! Prüft den Vault ohne App. Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- scan <Vault-Ordner> <Index-Datei>`
//! `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- artifacts <Index-Datei>`
//! `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- search <Index-Datei> "<Begriff>"`.
//! `search` druckt die Textausgabe von `vault_search` (Kopfzeile `Treffer: <n> von <total>`, dann je
//! Treffer eine Zeile, ergänzt um ` · <group>/<subgroup>`).
//! `scan` gleicht den Vault-Ordner mit der Index-Datei ab und druckt
//! `gesehen <n> · gelesen <n> · entfernt <n> · übersprungen <n> · <ms> ms`. `artifacts` druckt je
//! Artefakt der Index-Datei eine Zeile `<pfad> · <art> · <titel> · <tags> · <n> Dateien · <n>
//! Abschnitte`. `skeleton` schreibt das Grundgerüst wie die App (bei einer Bibliothek nach `_vault`)
//! und druckt `ok` oder den Fehlersatz — nur gegen einen Probe-Ordner, nie gegen die Bibliothek.
//! Nie gegen den Datenordner der App: die Index-Datei ist eine eigene Probe-Datei.
//!
//! Zum Bearbeiten der Bibliothek (ADR 072), ohne Spiegeln:
//! `tree <Ordner> <Index-Datei>` druckt je Artefakt des Index eine Zeile und darunter je Datei eine
//! (nach `scan`). `read <Ordner> <Pfad>` druckt Zeilenende, BOM, Hash und Zeilenzahl.
//! `write <Ordner> <Pfad> <Textdatei> [<hash>|neu] [--force]` speichert den Text der Textdatei mit
//! Zeilenende und BOM der Zieldatei (ohne Hash oder mit `neu`: neu anlegen).
//! `allowed <Ordner> <Pfad>` druckt `ja` oder den Satz, mit dem Speichern abgelehnt würde.
//! `delete <Ordner> <Pfad> <Papierkorb> [<claude-Ordner>]` und `restore <Ordner> <Papierkorb>
//! <Eintrag>` löschen und holen zurück. Ohne `<claude-Ordner>` fasst `delete` keine Kopie an.
//! Diese Befehle schreiben in `<Ordner>`: nur gegen eine Kopie der Bibliothek.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rusqlite::{Connection, OpenFlags};
use verwalter_lib::vault::index::{self, ArtifactSummary, VaultIndex};
use verwalter_lib::vault::library;
use verwalter_lib::vault::model::{
    LineEnding, MirrorCopy, VaultMirror, VaultRestoreOutcome, VaultText, VaultWrite,
    VaultWriteOutcome,
};
use verwalter_lib::vault::scan;
use verwalter_lib::vault::search::{self, VaultHit, VaultQuery};
use verwalter_lib::vault::{edit, resolve, skeleton, tools};

const USAGE: &str = "Aufruf: vault-probe scan <Vault-Ordner> <Index-Datei> | artifacts <Index-Datei> | search <Index-Datei> \"<Begriff>\" | skeleton <Ordner> | tree <Ordner> <Index-Datei> | read <Ordner> <Pfad> | write <Ordner> <Pfad> <Textdatei> [<hash>|neu] [--force] | allowed <Ordner> <Pfad> | delete <Ordner> <Pfad> <Papierkorb> [<claude-Ordner>] | restore <Ordner> <Papierkorb> <Eintrag>";
/// Ohne Angabe eines claude-Ordners: ein Name im Papierkorb, unter dem nie etwas liegt.
const NO_CLAUDE_DIR: &str = "kein-claude-ordner";
const NEW_FILE: &str = "neu";
const FORCE_FLAG: &str = "--force";

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["scan", vault_dir, index_file] => run_scan(vault_dir, index_file),
        ["artifacts", index_file] => run_artifacts(index_file),
        ["search", index_file, text] => run_search(index_file, text),
        ["skeleton", dir] => run_skeleton(dir),
        ["tree", dir, index_file] => run_tree(dir, index_file),
        ["read", dir, path] => run_read(dir, path),
        ["write", dir, path, text_file, rest @ ..] => run_write(dir, path, text_file, rest),
        ["allowed", dir, path] => run_allowed(dir, path),
        ["delete", dir, path, trash] => {
            let no_claude: PathBuf = Path::new(trash).join(NO_CLAUDE_DIR);
            run_delete(dir, path, trash, &no_claude)
        }
        ["delete", dir, path, trash, claude] => run_delete(dir, path, trash, Path::new(claude)),
        ["restore", dir, trash, entry] => run_restore(dir, trash, entry),
        _ => {
            eprintln!("{USAGE}");
            Ok(ExitCode::from(2))
        }
    }
}

fn run_scan(vault_dir: &str, index_file: &str) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let index_path: PathBuf = PathBuf::from(index_file);
    if is_app_data(&index_path) {
        return Ok(refuse(&index_path));
    }
    let root: PathBuf = std::fs::canonicalize(vault_dir)?;
    let index: VaultIndex = VaultIndex::open(&index_path, &root)?;
    let report = scan::run(&root, &index)?;
    println!(
        "gesehen {} · gelesen {} · entfernt {} · übersprungen {} · {} ms",
        report.seen, report.read, report.removed, report.skipped, report.duration_ms
    );
    Ok(ExitCode::SUCCESS)
}

fn run_artifacts(index_file: &str) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let index_path: PathBuf = PathBuf::from(index_file);
    if is_app_data(&index_path) {
        return Ok(refuse(&index_path));
    }
    let connection: Connection =
        Connection::open_with_flags(&index_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    for summary in index::artifact_summaries(&connection)? {
        print_summary(&summary);
    }
    Ok(ExitCode::SUCCESS)
}

fn run_search(index_file: &str, text: &str) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let index_path: PathBuf = PathBuf::from(index_file);
    if is_app_data(&index_path) {
        return Ok(refuse(&index_path));
    }
    let connection: Connection =
        Connection::open_with_flags(&index_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let query = VaultQuery {
        text: text.to_owned(),
        kind: None,
        tags: Vec::new(),
        under: None,
        limit: 8,
        any_term: false,
    };
    let (hits, total) = search::search_connection(&connection, &query)?;
    println!("Treffer: {} von {}", hits.len(), total);
    for hit in &hits {
        println!("{}", with_place(&tools::format_hit(hit), hit));
    }
    Ok(ExitCode::SUCCESS)
}

/// Schreibt das Grundgerüst wie die App und druckt `ok` oder den Fehlersatz.
fn run_skeleton(dir: &str) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match skeleton::create(Path::new(dir)) {
        Ok(()) => {
            println!("ok");
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => {
            println!("{}", resolve::sentence(error));
            Ok(ExitCode::from(1))
        }
    }
}

fn run_tree(dir: &str, index_file: &str) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let index_path: PathBuf = PathBuf::from(index_file);
    if is_app_data(&index_path) {
        return Ok(refuse(&index_path));
    }
    let root: PathBuf = fs::canonicalize(dir)?;
    let opened: VaultIndex = VaultIndex::open(&index_path, &root)?;
    for artifact in edit::tree(&root, &opened)?.artifacts {
        let shape: &str = if artifact.is_folder {
            "Ordner"
        } else {
            "Datei"
        };
        println!(
            "{}/{} · {} · {} · {} · {shape}",
            artifact.group, artifact.subgroup, artifact.path, artifact.title, artifact.kind
        );
        for file in artifact.files {
            let access: &str = if file.editable {
                "bearbeitbar"
            } else {
                "nur ansehen"
            };
            println!("  {} · {} Bytes · {access}", file.path, file.size);
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn run_read(dir: &str, path: &str) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let root: &Path = Path::new(dir);
    match edit::read_text(root, library::layout(root), path) {
        Ok(found) => {
            println!(
                "{} · BOM {} · {} · {} Zeilen",
                line_ending_name(found.line_ending),
                if found.bom { "ja" } else { "nein" },
                found.hash,
                found.text.lines().count()
            );
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => Ok(rejected(&resolve::sentence(error))),
    }
}

fn run_write(
    dir: &str,
    path: &str,
    text_file: &str,
    rest: &[&str],
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let root: &Path = Path::new(dir);
    let force: bool = rest.contains(&FORCE_FLAG);
    let expected_hash: Option<String> = rest
        .iter()
        .find(|word: &&&str| **word != FORCE_FLAG && **word != NEW_FILE)
        .map(|word: &&str| (*word).to_owned());
    let bytes: Vec<u8> = fs::read(text_file)?;
    let (given_bom, body) = edit::split_bom(&bytes);
    let text: String = String::from_utf8(body.to_vec())?;
    // Wie die Oberfläche: Zeilenende und BOM kommen von der geöffneten Datei, bei einer neuen aus
    // der Textdatei.
    let opened: Option<VaultText> = edit::read_text(root, library::layout(root), path).ok();
    let (line_ending, bom): (LineEnding, bool) = match opened {
        Some(found) => (found.line_ending, found.bom),
        None => (edit::detect_line_ending(&text), given_bom),
    };
    let request = VaultWrite {
        path: path.to_owned(),
        text,
        expected_hash,
        force,
        line_ending,
        bom,
    };
    match edit::write_text(root, library::layout(root), &request) {
        Ok(VaultWriteOutcome::Saved { hash, size, .. }) => {
            println!("Saved · {hash} · {size} Bytes");
            Ok(ExitCode::SUCCESS)
        }
        Ok(VaultWriteOutcome::Changed { modified_ms }) => {
            println!("Changed · {modified_ms}");
            Ok(ExitCode::SUCCESS)
        }
        Ok(VaultWriteOutcome::Exists) => {
            println!("Exists");
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => Ok(rejected(&resolve::sentence(error))),
    }
}

fn run_allowed(dir: &str, path: &str) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let root: &Path = Path::new(dir);
    match edit::path_allowed(root, library::layout(root), path) {
        Err(sentence) => Ok(rejected(&sentence)),
        Ok(_) if !edit::is_editable(path) => Ok(rejected(edit::NOT_EDITABLE)),
        Ok(_) => {
            println!("ja");
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn run_delete(
    dir: &str,
    path: &str,
    trash: &str,
    claude_dir: &Path,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let trash_root: &Path = Path::new(trash);
    if is_app_data(trash_root) {
        return Ok(refuse(trash_root));
    }
    let root: &Path = Path::new(dir);
    match edit::delete_file(root, library::layout(root), path, trash_root, claude_dir) {
        Ok(deleted) => {
            let copy: String = match deleted.mirror_copy {
                MirrorCopy::NotMirrored => "nicht gespiegelt".to_owned(),
                MirrorCopy::Removed => "Kopie entfernt".to_owned(),
                MirrorCopy::Kept { reason } => format!("Kopie bleibt: {reason}"),
            };
            println!("gelöscht · {} · {copy}", deleted.trash_id);
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => Ok(rejected(&resolve::sentence(error))),
    }
}

fn run_restore(
    dir: &str,
    trash: &str,
    entry: &str,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let trash_root: &Path = Path::new(trash);
    if is_app_data(trash_root) {
        return Ok(refuse(trash_root));
    }
    match edit::restore_file(Path::new(dir), trash_root, entry) {
        Ok(VaultRestoreOutcome::Restored { path, mirror, .. }) => {
            // Das Prüfprogramm spiegelt nicht; mehr als „nicht gespiegelt“ kommt hier nie an.
            let note: &str = if matches!(mirror, VaultMirror::NotMirrored) {
                "ohne Spiegeln"
            } else {
                "gespiegelt"
            };
            println!("zurückgeholt · {path} · {note}");
            Ok(ExitCode::SUCCESS)
        }
        Ok(VaultRestoreOutcome::Exists { path }) => {
            println!("Exists · {path}");
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => Ok(rejected(&resolve::sentence(error))),
    }
}

fn line_ending_name(line_ending: LineEnding) -> &'static str {
    match line_ending {
        LineEnding::Lf => "LF",
        LineEnding::Crlf => "CRLF",
    }
}

fn rejected(sentence: &str) -> ExitCode {
    println!("{sentence}");
    ExitCode::from(1)
}

/// Hängt ` · <group>/<subgroup>` an die erste Zeile eines Treffers.
fn with_place(text: &str, hit: &VaultHit) -> String {
    let place: String = format!(" · {}/{}", hit.group, hit.subgroup);
    match text.split_once('\n') {
        Some((first, rest)) => format!("{first}{place}\n{rest}"),
        None => format!("{text}{place}"),
    }
}

fn print_summary(summary: &ArtifactSummary) {
    println!(
        "{} · {} · {} · {} · {} Dateien · {} Abschnitte",
        summary.path, summary.kind, summary.title, summary.tags, summary.files, summary.sections
    );
}

fn refuse(index_path: &Path) -> ExitCode {
    eprintln!(
        "Nur gegen eine eigene Index-Datei: {} liegt im Datenordner der App.",
        index_path.display()
    );
    ExitCode::from(2)
}

/// Alles unter `.verwalter` gehört der App, außer den Arbeitsordnern der Vorhaben: dort liegen
/// die Scratchpads, in denen Agenten ihre Probe-Dateien anlegen.
fn is_app_data(path: &Path) -> bool {
    let mut parts = path.components().map(|part| part.as_os_str());
    parts.any(|part| part == ".verwalter") && parts.next().is_none_or(|next| next != "workspaces")
}
