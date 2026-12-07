//! Kopiersatz des Design-Baukastens und Abgleich mit einer Projektkopie (`design_sync`).
//! Quelle ist `<Bibliothek>/_vault/design/baukasten/`; was nicht zum Kopiersatz gehört, steht in
//! `EXCLUDED`. Textdateien der Projektkopie tragen unter der ersten Zeile eine Stempelzeile;
//! der Vergleich ignoriert genau diese Zeile.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Beginn der Stempelzeile; daran erkennt der Vergleich sie.
const STAMP_MARK: &str = "Projektkopie — Quelle: Design-Baukasten der Bibliothek";

/// Pfade unter `baukasten/`, die nicht in Projekte und Entwürfe kopiert werden.
const EXCLUDED: [&str; 5] = [
    "galerie.html",
    "galerie",
    "preview.png",
    "manifest.yaml",
    "kit/pruefung.js",
];

/// Eine Quelldatei: Pfad relativ zum Quellordner (Trenner `/`) und absoluter Pfad.
pub struct SourceFile {
    pub rel: String,
    pub path: PathBuf,
}

/// Alle Dateien des Kopiersatzes, nach Pfad sortiert.
pub fn kit_files(design_dir: &Path) -> Result<Vec<SourceFile>, String> {
    let mut files = Vec::new();
    walk(&design_dir.join("baukasten"), "", &mut files, &|rel| {
        EXCLUDED.contains(&rel)
    })?;
    Ok(files)
}

/// Alle Dateien unter `dir` (rekursiv), nach Pfad sortiert; `skip` überspringt Pfade.
pub fn walk(
    dir: &Path,
    prefix: &str,
    out: &mut Vec<SourceFile>,
    skip: &dyn Fn(&str) -> bool,
) -> Result<(), String> {
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .map_err(|error| format!("{} nicht lesbar: {error}", dir.display()))?
        .flatten()
        .collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if skip(&rel) {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            walk(&path, &rel, out, skip)?;
        } else {
            out.push(SourceFile { rel, path });
        }
    }
    Ok(())
}

/// Die Version des Baukastens aus der ersten Zeile von `tokens.css` („… Version 1.9.0“).
pub fn version(design_dir: &Path) -> Result<String, String> {
    let text = fs::read_to_string(design_dir.join("baukasten/tokens.css"))
        .map_err(|error| format!("tokens.css nicht lesbar: {error}"))?;
    let line = text.lines().next().unwrap_or_default();
    let version: String = line
        .split_once("Version ")
        .map(|(_, rest)| {
            rest.chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect()
        })
        .unwrap_or_default();
    if version.is_empty() {
        Err("tokens.css nennt in der ersten Zeile keine Version.".to_owned())
    } else {
        Ok(version)
    }
}

/// Textdateien, die eine Stempelzeile bekommen.
fn extension_of(rel: &str) -> Option<&'static str> {
    let extension = rel.rsplit_once('.')?.1.to_ascii_lowercase();
    ["css", "js", "html", "md"]
        .into_iter()
        .find(|known| *known == extension)
}

/// Die Stempelzeile als Kommentar der Dateiart.
fn stamp_line(extension: &str, version: &str) -> String {
    let text = format!("{STAMP_MARK} {version}; Änderungen dort, Abgleich mit design_sync");
    match extension {
        "css" => format!("/* {text} */"),
        "js" => format!("// {text}"),
        _ => format!("<!-- {text} -->"),
    }
}

/// Der Text ohne eine Stempelzeile an zweiter Stelle.
pub fn strip_stamp(text: &str) -> String {
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    if lines.get(1).is_some_and(|line| line.contains(STAMP_MARK)) {
        lines.remove(1);
    }
    lines.concat()
}

/// Der Text mit der Stempelzeile unter der ersten Zeile; eine vorhandene wird ersetzt.
pub fn stamp(text: &str, extension: &str, version: &str) -> String {
    let plain = strip_stamp(text);
    let eol = if plain.contains("\r\n") { "\r\n" } else { "\n" };
    let line = stamp_line(extension, version);
    match plain.split_once('\n') {
        Some((head, rest)) => {
            let head = head.trim_end_matches('\r');
            format!("{head}{eol}{line}{eol}{rest}")
        }
        None => format!("{plain}{eol}{line}{eol}"),
    }
}

/// Zeilenenden vereinheitlicht, damit ein Git-Checkout mit CRLF nicht als Abweichung zählt.
fn normalized(text: &str) -> String {
    text.replace("\r\n", "\n")
}

/// Ergebnis von `sync`: je Datei eine Zeile und die Zahl der abweichenden Dateien.
pub struct SyncReport {
    pub lines: Vec<String>,
    pub differing: usize,
}

/// Gleicht `target` (Projekt-Designordner) mit der Bibliothek ab: `baukasten/` aus dem
/// Kopiersatz, `muster/<name>/` je Muster der Bibliothek. Mit `only_compare` wird nichts
/// geschrieben. Dateien, die nur in der Projektkopie stehen, bleiben liegen und werden gemeldet.
pub fn sync(design_dir: &Path, target: &Path, only_compare: bool) -> Result<SyncReport, String> {
    let version = version(design_dir)?;
    let mut expected: Vec<(String, PathBuf)> = Vec::new();
    for file in kit_files(design_dir)? {
        expected.push((format!("baukasten/{}", file.rel), file.path));
    }
    let mut known_dirs: Vec<String> = vec!["baukasten".to_owned()];
    let muster_dir = design_dir.join("muster");
    if muster_dir.is_dir() {
        let mut names: Vec<String> = fs::read_dir(&muster_dir)
            .map_err(|error| error.to_string())?
            .flatten()
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in names {
            let mut files = Vec::new();
            walk(&muster_dir.join(&name), "", &mut files, &|_| false)?;
            for file in files {
                expected.push((format!("muster/{name}/{}", file.rel), file.path));
            }
            known_dirs.push(format!("muster/{name}"));
        }
    }

    let mut lines: Vec<String> = Vec::new();
    let mut differing = 0;
    for (rel, source) in &expected {
        let destination = target.join(rel);
        let verdict = compare(source, &destination, rel, &version)?;
        let Some((label, content)) = verdict else {
            continue;
        };
        differing += 1;
        if only_compare {
            lines.push(format!("{label}: {rel}"));
        } else {
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            fs::write(&destination, content)
                .map_err(|error| format!("{rel} nicht geschrieben: {error}"))?;
            lines.push(format!("geschrieben ({label}): {rel}"));
        }
    }

    let expected_rels: BTreeSet<&str> = expected.iter().map(|(rel, _)| rel.as_str()).collect();
    for dir in &known_dirs {
        let mut present = Vec::new();
        if target.join(dir).is_dir() {
            walk(&target.join(dir), "", &mut present, &|_| false)?;
        }
        for file in present {
            let rel = format!("{dir}/{}", file.rel);
            if !expected_rels.contains(rel.as_str()) {
                differing += 1;
                lines.push(format!("nur in der Projektkopie: {rel}"));
            }
        }
    }
    Ok(SyncReport { lines, differing })
}

/// `None`, wenn die Datei im Ziel dem Stand der Bibliothek entspricht; sonst Art der Abweichung
/// und der Inhalt, der zu schreiben wäre (Textdateien mit Stempelzeile).
fn compare(
    source: &Path,
    destination: &Path,
    rel: &str,
    version: &str,
) -> Result<Option<(&'static str, Vec<u8>)>, String> {
    let bytes = fs::read(source).map_err(|error| format!("{rel} nicht lesbar: {error}"))?;
    let text = extension_of(rel).and_then(|extension| {
        String::from_utf8(bytes.clone())
            .ok()
            .map(|text| (extension, text))
    });
    let wanted: Vec<u8> = match &text {
        Some((extension, text)) => stamp(text, extension, version).into_bytes(),
        None => bytes.clone(),
    };
    let Ok(existing) = fs::read(destination) else {
        return Ok(Some(("fehlt", wanted)));
    };
    let equal = match &text {
        Some((_, text)) => String::from_utf8(existing)
            .is_ok_and(|current| normalized(&strip_stamp(&current)) == normalized(text)),
        None => existing == bytes,
    };
    Ok((!equal).then_some(("weicht ab", wanted)))
}
