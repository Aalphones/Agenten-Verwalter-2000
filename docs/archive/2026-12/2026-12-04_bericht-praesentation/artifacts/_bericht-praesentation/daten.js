// Echt: Bericht der Umsetzung „Bibliothek ansehen und bearbeiten“ aus der Datenbank (Einträge, Haiku-Ordnung, Prüfwerte, erstes Foto je Bildschirm).
window.BERICHT = {
 "title": "Bibliothek ansehen und bearbeiten",
 "phases": [
  {
   "key": "1",
   "title": "Kern: Baum, Lesen, Schreiben, Spiegeln",
   "tidy": {
    "result": "Phase 1 führt Speichern, Löschen und Zurückholen in der Bibliothek ein, alle über eine gemeinsame Pfadregel und mit 30 Tagen Papierkorb. Ungeprüft bleiben die App-Befehle, der Spiegel-Lauf und das Aufräumen des Papierkorbs; auf dem Drive-Laufwerk wurde nur Schreiben geprüft.",
    "way": [
     {
      "text": "Kernmodul edit.rs geschrieben mit einer Pfadregel für alle Zugriffe; Typen, Index und Scan angepasst.",
      "files": [
       "src-tauri/src/vault/edit.rs",
       "src-tauri/src/vault/model.rs",
       "src-tauri/src/vault/index.rs",
       "src-tauri/src/vault/scan.rs"
      ],
      "detour": false,
      "stop": 1
     },
     {
      "text": "Spiegel-Modul und Befehle verdrahtet; die Befehle lesen Ordner live aus dem Status.",
      "files": [
       "src-tauri/src/environment/mirror.rs",
       "src-tauri/src/commands/vault.rs"
      ],
      "detour": false,
      "stop": 4
     },
     {
      "text": "Bindings erzeugt, lib.rs registriert und die Oberfläche vault.ts angebunden.",
      "files": [
       "src-tauri/examples/gen-bindings.rs",
       "src-tauri/src/lib.rs",
       "src/lib/vault.ts"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Prüfprogramm gegen die Testbibliothek gefahren; Workspaces dafür freigegeben.",
      "files": [
       "src-tauri/examples/vault-probe.rs"
      ],
      "detour": false,
      "stop": 6
     },
     {
      "text": "Schreiben auf dem Drive-Laufwerk zweimal erprobt; Lösch-Fälle gegen die Testbibliothek wiederholt.",
      "files": [
       "probe-drive.sh",
       "probe-edit.sh"
      ],
      "detour": false,
      "stop": 5
     },
     {
      "text": "ADR 072, Glossar, Code-Map und STATE.md nachgezogen; Prüfkette angestoßen.",
      "files": [
       "docs/decisions/072-bibliothek-bearbeiten.md",
       "docs/code-map.md",
       "STATE.md"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Git-Stand geprüft, fremde Änderungen getrennt, Phase 1 committet, Kopfzeile nachgezogen und gepusht.",
      "files": [],
      "detour": false,
      "stop": null
     }
    ],
    "stops": [
     {
      "title": "Speichern, Löschen, Zurückholen im Überblick",
      "kind": "flow",
      "look": "Ob der Ablauf von Schreiben über Papierkorb bis Spiegel und Index stimmt und wo der Pfad geprüft wird.",
      "ids": [
       "n1"
      ]
     },
     {
      "title": "Eine Pfadregel für alle Zugriffe",
      "kind": "sec",
      "look": "Ob genannter und aufgelöster Pfad innerhalb der Bibliothek bleiben, auch bei fehlenden Pfaden und hängenden Verknüpfungen.",
      "ids": [
       "n2",
       "n3"
      ]
     },
     {
      "title": "Papierkorb: Kopie vor Entfernen",
      "kind": "data",
      "look": "Ob das Original erst nach Größenprüfung der Kopie und nach eintrag.json entfernt wird und ob datei/ Kollisionen verhindert.",
      "ids": [
       "n5"
      ]
     },
     {
      "title": "Gespiegelt nur bei Bytegleichheit",
      "kind": "data",
      "look": "Ob Erfolg nur bei bytegleicher Kopie gemeldet wird und ein Fehler der Bibliothek zu Failed führt.",
      "ids": [
       "n4"
      ]
     },
     {
      "title": "Ordner live aus dem Status",
      "kind": "flow",
      "look": "Ob alle Befehle vault::status statt des Index nutzen, damit vor dem ersten Abgleich nichts als beschreibbar gilt.",
      "ids": [
       "n6"
      ]
     },
     {
      "title": "Ungeprüft: App, Spiegel, Aufräumen",
      "kind": "flow",
      "look": "Dass fünf Befehle, mirror_saved, mirror_state und purge_trash nur kompiliert sind und der Spiegel neuere Dateien mitkopieren kann.",
      "ids": [
       "n7"
      ]
     },
     {
      "title": "Prüfprogramm darf in Workspaces",
      "kind": "sec",
      "look": "Ob nur der Workspace-Ordner unter .verwalter freigegeben ist und die echte Datenbank gesperrt bleibt.",
      "ids": [
       "n8"
      ]
     }
    ],
    "explain": [],
    "explain_stops": []
   },
   "checks": {
    "by": "#2 Umsetzung",
    "sources": [],
    "chain": {
     "command": "check.ps1",
     "ok": true
    },
    "tests": null,
    "coverage": null,
    "mutation": null,
    "gaps": []
   },
   "entries": [
    {
     "number": 1,
     "tool": "figure",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": "Speichern, Löschen und Zurückholen in der Bibliothek",
     "mermaid": "flowchart TD\n+ UI[\"vault.ts: Baum, Lesen, Schreiben, Löschen, Zurückholen\"] --> CMD\n+ CMD[\"commands/vault.rs: Ordner und Aufbau live von der Platte\"] --> GATE\n+ GATE[\"edit::path_allowed: eine Pfadregel für alle Zugriffe\"] --> W\n+ GATE --> D\n+ W[\"write_text: Konflikt prüfen, Temp-Datei, umbenennen\"] --> M\n+ D[\"delete_file: in den Papierkorb, gleiche Kopie mitnehmen\"] --> T[\"bibliothek-papierkorb (30 Tage)\"]\n+ T --> R[\"restore_file: überschreibt nichts\"]\n+ R --> M\n+ M[\"mirror_saved: Abgleich-Lauf, dann mirror_state\"]\n~ S[\"vault::spawn_scan: Index nachziehen\"]\n  CMD --> S\n  M --> C[\"~\\.claude\"]",
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null
    },
    {
     "number": 2,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Eine einzige Pfadregel schützt Lesen, Speichern, Löschen und Zurückholen. Sie prüft den genannten **und** den aufgelösten Pfad, damit eine Verknüpfung im Ordner nicht nach `hooks/` führt. Abweichung vom Plan: Ignorier-Regeln werden je Pfad-Präfix geprüft (so streng wie der Abgleich); zusätzlich sind `\\`, Punkt oder Leerzeichen am Namensende abgelehnt, weil Windows sie streicht.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/vault/edit.rs",
     "line_from": 88,
     "line_to": 166,
     "anchor_text": "pub fn path_allowed(root: &Path, layout: VaultLayout, rel: &str) -> Result<PathBuf, String> {\n    let parts: Vec<&str> = safe_parts(rel)?;\n    check_rules(root, layout, &parts)?;\n    let target: PathBuf = crate::files::checked_path(root, rel).map_err(|_| OUTSIDE.to_owned())?;\n    let resolved: String = resolved_rel(root, &parts)?;\n    if resolved != rel {\n        check_rules(root, layout, &safe_parts(&resolved)?)?;\n    }\n    Ok(target)\n}\n\n/// Die Komponenten eines Pfads, der den Ordner schon der Schreibweise nach nicht verlässt.\nfn safe_parts(rel: &str) -> Result<Vec<&str>, String> {\n    // `\\` trennt unter Windows auch und käme an den Regeln je Komponente vorbei; `:` nennt ein\n    // Laufwerk oder einen alternativen Datenstrom.\n    if rel.contains(['\\\\', ':']) {\n        return Err(OUTSIDE.to_owned());\n    }\n    let parts: Vec<&str> = rel.split('/').collect();\n    if parts\n        .iter()\n        .any(|part: &&str| matches!(*part, \"\" | \".\" | \"..\"))\n    {\n        return Err(OUTSIDE.to_owned());\n    }\n    // Punkte und Leerzeichen am Ende streicht Windows: geöffnet würde ein anderer Name als geprüft.\n    if parts\n        .iter()\n        .any(|part: &&str| part.starts_with('.') || part.ends_with(['.', ' ']))\n    {\n        return Err(NOT_ALLOWED.to_owned());\n    }\n    Ok(parts)\n}\n\nfn check_rules(root: &Path, layout: VaultLayout, parts: &[&str]) -> Result<(), String> {\n    let Some(top) = parts.first() else {\n        return Err(OUTSIDE.to_owned());\n    };\n    let is_in_folder: bool = parts.len() > 1;\n    // Ab drei Komponenten liegt die Datei in einem Unterordner des obersten Ordners.\n    let is_in_subfolder: bool = parts.len() > 2;\n    let is_listed: bool = library::is_included_top(layout, top, is_in_folder)\n        && (!is_in_subfolder || library::is_included_below(layout, top, true));\n    if !is_listed || is_ignored(root, parts)? {\n        return Err(NOT_ALLOWED.to_owned());\n    }\n    Ok(())\n}\n\n/// Wie der Abgleich: ein ausgeschlossener Ordner schließt alles darunter aus, auch wenn eine\n/// spätere Regel eine Datei darin wieder freigäbe. `.vaultignore` geht `.gitignore` vor.\nfn is_ignored(root: &Path, parts: &[&str]) -> Result<bool, String> {\n    let unreadable = |error: ignore::Error| -> String {\n        format!(\"Die Ignorier-Regeln der Bibliothek sind nicht lesbar: {error}\")\n    };\n    let mut builder = GitignoreBuilder::new(root);\n    for name in [GITIGNORE_FILE, scan::IGNORE_FILE] {\n        let file: PathBuf = root.join(name);\n        if !file.is_file() {\n            continue;\n        }\n        // Eine fehlerhafte Zeile übergeht auch der Abgleich; eine unlesbare Datei sperrt dagegen.\n        if let Some(error) = builder.add(&file)\n            && error.is_io()\n        {\n            return Err(unreadable(error));\n        }\n    }\n    let rules: Gitignore = builder.build().map_err(unreadable)?;\n    Ok((1..=parts.len()).any(|depth: usize| {\n        rules\n            .matched(parts[..depth].join(\"/\"), depth < parts.len())\n            .is_ignore()\n    }))\n}\n\n/// Der Pfad, nachdem alle Verknüpfungen des vorhandenen Teils aufgelöst sind, relativ zum Ordner.\n/// Für eine Datei, die es noch nicht gibt, zählt der tiefste vorhandene Ordner über ihr —"
    },
    {
     "number": 3,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "`files::checked_path` lässt fehlende Pfade ungeprüft durch; beim Neuanlegen hätte eine Verknüpfung im Elternordner aus der Bibliothek herausgeführt. Deshalb wird der tiefste vorhandene Vorfahr aufgelöst und erneut geprüft; eine hängende Verknüpfung gilt als außerhalb.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/vault/edit.rs",
     "line_from": 168,
     "line_to": 199,
     "anchor_text": "fn resolved_rel(root: &Path, parts: &[&str]) -> Result<String, String> {\n    let outside = || OUTSIDE.to_owned();\n    let real_root: PathBuf = fs::canonicalize(root).map_err(|_| outside())?;\n    for present in (0..=parts.len()).rev() {\n        let mut candidate: PathBuf = root.to_path_buf();\n        candidate.extend(&parts[..present]);\n        match fs::canonicalize(&candidate) {\n            Ok(real) => {\n                let below: &Path = real.strip_prefix(&real_root).map_err(|_| outside())?;\n                let mut resolved: Vec<String> = below\n                    .components()\n                    .map(|part| part.as_os_str().to_string_lossy().into_owned())\n                    .collect();\n                resolved.extend(\n                    parts[present..]\n                        .iter()\n                        .map(|part: &&str| (*part).to_owned()),\n                );\n                return Ok(resolved.join(\"/\"));\n            }\n            // Eine Verknüpfung ins Leere: wohin ein Schreiben durch sie ginge, ist nicht prüfbar.\n            Err(error)\n                if error.kind() == io::ErrorKind::NotFound\n                    && fs::symlink_metadata(&candidate).is_err() => {}\n            Err(_) => return Err(outside()),\n        }\n    }\n    Err(outside())\n}\n\n/// Der Baum des Bereichs: genau die Dateien des Index, je Artefakt.\npub fn tree(root: &Path, index: &VaultIndex) -> Result<VaultTree, CommandError> {"
    },
    {
     "number": 4,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "„Gespiegelt“ steht nur da, wenn die Kopie bytegleich ist. „Keine Abweichung“ des Abgleichs genügt nicht: Konfliktkopien und Skill-Ordner ohne `SKILL.md` sieht er nicht und hätte sonst fälschlich Erfolg gemeldet. Ein Fehler der Bibliothek selbst (`master_error`) wird zu `Failed`.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/vault/edit.rs",
     "line_from": 620,
     "line_to": 653,
     "anchor_text": "/// Was nach einem Spiegel-Lauf über die Datei `saved` und ihre Kopie `copy` zu sagen ist. „Gleich“\n/// laut Abgleich reicht nicht: Konfliktkopien und Skill-Ordner ohne `SKILL.md` sieht er nicht, und\n/// für sie darf nicht „gespiegelt“ dastehen — dafür zählt am Ende der Inhalt beider Dateien.\npub fn mirror_state(\n    status: &EnvironmentStatus,\n    kind: MirrorKind,\n    name: &str,\n    saved: &Path,\n    copy: &Path,\n) -> VaultMirror {\n    if let Some(message) = &status.master_error {\n        return VaultMirror::Failed {\n            message: message.clone(),\n        };\n    }\n    let state: Option<MirrorState> = status\n        .diffs\n        .iter()\n        .find(|diff| diff.kind == kind && diff.name.to_lowercase() == name.to_lowercase())\n        .map(|diff| diff.state);\n    let pending = |reason: &str| -> VaultMirror {\n        VaultMirror::Pending {\n            reason: reason.to_owned(),\n        }\n    };\n    match state {\n        Some(MirrorState::MasterNewer | MirrorState::OnlyMaster) => pending(NOT_COPIED),\n        Some(MirrorState::LocalNewer) => pending(LOCAL_IS_NEWER),\n        Some(MirrorState::OnlyLocal) | None => match (fs::read(saved), fs::read(copy)) {\n            (Ok(expected), Ok(found)) if expected == found => VaultMirror::Mirrored,\n            _ => pending(NOT_COPIED),\n        },\n    }\n}"
    },
    {
     "number": 5,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Kopieren statt `rename`, weil Bibliothek und Papierkorb oft auf verschiedenen Laufwerken liegen; das Original wird erst nach der Größenprüfung der Kopie und nach `eintrag.json` entfernt. Die Datei liegt unter `<id>/datei/<pfad>`, damit eine Datei namens `eintrag.json` nicht mit dem Eintrag kollidiert (Abweichung vom Plan).",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/vault/edit.rs",
     "line_from": 465,
     "line_to": 499,
     "anchor_text": "/// Kopieren und vergleichen, dann erst entfernen: Bibliothek und Papierkorb liegen oft auf\n/// verschiedenen Laufwerken, ein `rename` geht dort nicht. Gibt den Hash der Datei zurück.\nfn move_to_trash(\n    source: &Path,\n    entry_dir: &Path,\n    rel: &str,\n    deleted_ms: i64,\n) -> Result<String, CommandError> {\n    let kept: PathBuf = trashed_file(entry_dir, rel);\n    if let Some(parent) = kept.parent() {\n        fs::create_dir_all(parent).map_err(|error| named(parent, &error))?;\n    }\n    fs::copy(source, &kept).map_err(|error| named(&kept, &error))?;\n    let copied: Vec<u8> = fs::read(&kept).map_err(|error| named(&kept, &error))?;\n    let source_size: u64 = fs::metadata(source)\n        .map_err(|error| named(source, &error))?\n        .len();\n    if copied.len() as u64 != source_size {\n        return Err(CommandError::Io(format!(\n            \"{}: Die Kopie im Papierkorb ist unvollständig.\",\n            source.display()\n        )));\n    }\n    let record = TrashRecord {\n        path: rel.to_owned(),\n        hash: scan::hash_hex(&copied),\n        deleted_ms,\n    };\n    let record_file: PathBuf = entry_dir.join(TRASH_RECORD_FILE);\n    let json: Vec<u8> = serde_json::to_vec_pretty(&record)\n        .map_err(|error| CommandError::Internal(error.to_string()))?;\n    write_synced(&record_file, &json).map_err(|error| named(&record_file, &error))?;\n    fs::remove_file(source).map_err(|error| named(source, &error))?;\n    Ok(record.hash)\n}"
    },
    {
     "number": 6,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Ordner und Aufbau kommen bei allen Befehlen live aus `vault::status`, nie aus dem Index: vor dem ersten Abgleich gälte jeder Ordner als reiner Vault und damit alles darin als beschreibbar.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/commands/vault.rs",
     "line_from": 182,
     "line_to": 195,
     "anchor_text": "/// Ordner der Bibliothek und sein Aufbau, wie er jetzt auf der Platte liegt. Bewusst nicht aus\n/// dem Index: vor dem ersten Abgleich gälte jeder Ordner als reiner Vault, und damit alles darin\n/// als beschreibbar.\nfn library_folder(app: &tauri::AppHandle) -> Result<(PathBuf, VaultLayout), CommandError> {\n    let status: VaultStatus = vault::status(app);\n    match (status.dir, status.layout) {\n        (Some(dir), Some(layout)) => Ok((PathBuf::from(dir), layout)),\n        _ => Err(CommandError::Internal(\n            status\n                .message\n                .unwrap_or_else(|| search::NOT_SET_UP.to_owned()),\n        )),\n    }\n}"
    },
    {
     "number": 7,
     "tool": "note",
     "note_kind": "risk",
     "resolves": null,
     "text": "Nur kompiliert, nie ausgeführt: die fünf Befehle in der App, `mirror_saved`/`mirror_state` (das Prüfprogramm spiegelt nicht) und das Aufräumen des Papierkorbs (`purge_trash`). Das Prüfprogramm lief gegen eine Testbibliothek; auf dem Drive-Laufwerk wurde nur Schreiben und Ersetzen geprüft, der Zustand der Cloud-Synchronisation selbst war nicht prüfbar. Beim Speichern einer gespiegelten Datei kopiert der Lauf auch andere in der Bibliothek neuere Dateien nach `~\\.claude`.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/commands/vault.rs",
     "line_from": 204,
     "line_to": 239,
     "anchor_text": "/// Spiegelt, wenn die Datei zum Abgleich gehört. Ein Fehler dabei ist keiner des Speicherns und\n/// steht in `Failed`.\nfn mirror_saved(\n    app: &tauri::AppHandle,\n    database: &Database,\n    service: &EnvironmentService,\n    saved: &SavedFile,\n) -> (VaultMirror, Option<EnvironmentStatus>) {\n    let entry = mirror::entry_of(saved.path).filter(|_| saved.layout == VaultLayout::Library);\n    let Some((kind, name)) = entry else {\n        return (VaultMirror::NotMirrored, None);\n    };\n    let outcome = environment::claude_dir(app).and_then(|claude_dir: PathBuf| {\n        let status: EnvironmentStatus = environment::run_mirror(app, database, service)?;\n        Ok((claude_dir, status))\n    });\n    match outcome {\n        Err(error) => (\n            VaultMirror::Failed {\n                message: resolve::sentence(error),\n            },\n            None,\n        ),\n        Ok((claude_dir, status)) => {\n            let relative: PathBuf = native_path(saved.path);\n            let state: VaultMirror = edit::mirror_state(\n                &status,\n                kind,\n                &name,\n                &saved.root.join(&relative),\n                &claude_dir.join(&relative),\n            );\n            (state, Some(status))\n        }\n    }\n}"
    },
    {
     "number": 8,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Das Prüfprogramm erlaubt jetzt Ordner unter `.verwalter\\workspaces\\` (dort liegt das Arbeitsverzeichnis der Session mit der Testbibliothek); der Rest von `.verwalter` mit der echten Datenbank bleibt gesperrt.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/examples/vault-probe.rs",
     "line_from": 1,
     "line_to": 40,
     "anchor_text": "//! Prüft den Vault ohne App. Aufruf:\n//! `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- scan <Vault-Ordner> <Index-Datei>`\n//! `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- artifacts <Index-Datei>`\n//! `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- search <Index-Datei> \"<Begriff>\"`.\n//! `search` druckt die Textausgabe von `vault_search` (Kopfzeile `Treffer: <n> von <total>`, dann je\n//! Treffer eine Zeile, ergänzt um ` · <group>/<subgroup>`).\n//! `scan` gleicht den Vault-Ordner mit der Index-Datei ab und druckt\n//! `gesehen <n> · gelesen <n> · entfernt <n> · übersprungen <n> · <ms> ms`. `artifacts` druckt je\n//! Artefakt der Index-Datei eine Zeile `<pfad> · <art> · <titel> · <tags> · <n> Dateien · <n>\n//! Abschnitte`. `skeleton` schreibt das Grundgerüst wie die App (bei einer Bibliothek nach `_vault`)\n//! und druckt `ok` oder den Fehlersatz — nur gegen einen Probe-Ordner, nie gegen die Bibliothek.\n//! Nie gegen den Datenordner der App: die Index-Datei ist eine eigene Probe-Datei.\n//!\n//! Zum Bearbeiten der Bibliothek (ADR 072), ohne Spiegeln:\n//! `tree <Ordner> <Index-Datei>` druckt je Artefakt des Index eine Zeile und darunter je Datei eine\n//! (nach `scan`). `read <Ordner> <Pfad>` druckt Zeilenende, BOM, Hash und Zeilenzahl.\n//! `write <Ordner> <Pfad> <Textdatei> [<hash>|neu] [--force]` speichert den Text der Textdatei mit\n//! Zeilenende und BOM der Zieldatei (ohne Hash oder mit `neu`: neu anlegen).\n//! `allowed <Ordner> <Pfad>` druckt `ja` oder den Satz, mit dem Speichern abgelehnt würde.\n//! `delete <Ordner> <Pfad> <Papierkorb> [<claude-Ordner>]` und `restore <Ordner> <Papierkorb>\n//! <Eintrag>` löschen und holen zurück. Ohne `<claude-Ordner>` fasst `delete` keine Kopie an.\n//! Diese Befehle schreiben in `<Ordner>`: nur gegen eine Kopie der Bibliothek.\nuse std::env;\nuse std::fs;\nuse std::path::{Path, PathBuf};\nuse std::process::ExitCode;\n\nuse rusqlite::{Connection, OpenFlags};\nuse verwalter_lib::vault::index::{self, ArtifactSummary, VaultIndex};\nuse verwalter_lib::vault::library;\nuse verwalter_lib::vault::model::{\n    LineEnding, MirrorCopy, VaultMirror, VaultRestoreOutcome, VaultText, VaultWrite,\n    VaultWriteOutcome,\n};\nuse verwalter_lib::vault::scan;\nuse verwalter_lib::vault::search::{self, VaultHit, VaultQuery};\nuse verwalter_lib::vault::{edit, resolve, skeleton, tools};\n\nconst USAGE: &str = \"Aufruf: vault-probe scan <Vault-Ordner> <Index-Datei> | artifacts <Index-Datei> | search <Index-Datei> \\\"<Begriff>\\\" | skeleton <Ordner> | tree <Ordner> <Index-Datei> | read <Ordner> <Pfad> | write <Ordner> <Pfad> <Textdatei> [<hash>|neu] [--force] | allowed <Ordner> <Pfad> | delete <Ordner> <Pfad> <Papierkorb> [<claude-Ordner>] | restore <Ordner> <Papierkorb> <Eintrag>\";\n/// Ohne Angabe eines claude-Ordners: ein Name im Papierkorb, unter dem nie etwas liegt."
    },
    {
     "number": 9,
     "tool": "note",
     "note_kind": "risk",
     "resolves": null,
     "text": "Gehört nicht zu Phase 1: Die Änderung an der Kopfzeile stammt aus einer anderen Session und wurde auf Anweisung des Benutzers mitcommittet, als eigener Commit `6ecff32`. Phase 1 liegt in `9063f0a`. Diese Station hat die Kopfzeile weder gebaut noch inhaltlich geprüft; die Prüfkette lief mit beiden Ständen zusammen grün.",
     "caption": null,
     "mermaid": null,
     "path": "src/app/SessionHeader.tsx",
     "line_from": 184,
     "line_to": 256,
     "anchor_text": "              setIsMoreOpen(false);\n            }}\n          >\n            {isActive && (\n              <button\n                type=\"button\"\n                className=\"session-header__menu-item\"\n                onClick={(): void => {\n                  setIsMoreOpen(false);\n                  runAction(pauseSession);\n                }}\n              >\n                <svg width=\"12\" height=\"12\" viewBox=\"0 0 12 12\" aria-hidden=\"true\">\n                  <rect x=\"2.8\" y=\"2.2\" width=\"2.2\" height=\"7.6\" rx=\"0.6\" fill=\"currentColor\" />\n                  <rect x=\"7\" y=\"2.2\" width=\"2.2\" height=\"7.6\" rx=\"0.6\" fill=\"currentColor\" />\n                </svg>\n                Pause\n              </button>\n            )}\n            <button\n              type=\"button\"\n              className={`session-header__menu-item${isBackgroundOpen ? ' session-header__menu-item--active' : ''}`}\n              aria-pressed={isBackgroundOpen}\n              title={SIDE_TITLE}\n              onClick={(): void => {\n                setIsMoreOpen(false);\n                onToggleBackground();\n              }}\n            >\n              <svg\n                width=\"12\"\n                height=\"12\"\n                viewBox=\"0 0 14 14\"\n                fill=\"none\"\n                stroke=\"currentColor\"\n                strokeWidth=\"1.3\"\n                strokeLinecap=\"round\"\n                strokeLinejoin=\"round\"\n                aria-hidden=\"true\"\n              >\n                <circle cx=\"7\" cy=\"7\" r=\"5.5\" />\n                <path d=\"M5.3 5.4a1.8 1.8 0 1 1 2.5 1.6c-.5.3-.8.6-.8 1.2v.3\" />\n                <circle cx=\"7\" cy=\"10.3\" r=\".7\" fill=\"currentColor\" stroke=\"none\" />\n              </svg>\n              {SIDE_LABEL}\n              {sideQuestionCount > 0 && (\n                <span className=\"session-header__menu-count\">{String(sideQuestionCount)}</span>\n              )}\n            </button>\n            {isActive && (\n              <button\n                type=\"button\"\n                className=\"session-header__menu-item session-header__menu-item--danger\"\n                onClick={(): void => {\n                  setIsMoreOpen(false);\n                  runAction(cancelSession);\n                }}\n              >\n                <svg width=\"12\" height=\"12\" viewBox=\"0 0 12 12\" aria-hidden=\"true\">\n                  <rect x=\"2.5\" y=\"2.5\" width=\"7\" height=\"7\" rx=\"1.2\" fill=\"currentColor\" />\n                </svg>\n                Session abbrechen\n              </button>\n            )}\n          </Popover>\n        )}\n      </div>\n    );\n  }\n\n  function renderControls(): ReactElement {\n    return (\n      <div className=\"session-header__controls\">"
    }
   ]
  },
  {
   "key": "2",
   "title": "Kern: Vorschau-Adresse der Bibliothek",
   "tidy": {
    "result": "Die Bibliothek ist im Artefakt-Server unter `/<token>/bibliothek/<pfad>` mit eigenem Zufalls-Token erreichbar, und `vault_preview_url` liefert dafür die Adresse. Die Vorschau ist nie in der laufenden App ausgeführt worden.",
    "way": [
     {
      "text": "Plan, Phase 2, Findings und Betrachter-Skripte gelesen.",
      "files": [
       "docs/planning/2026-11-25_bibliothek-bearbeiten/phase-2-vorschau-adresse.md",
       "docs/planning/2026-11-25_bibliothek-bearbeiten/FINDINGS.md"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Ordner- und Pfadprüfung sowie Server-Start gelesen.",
      "files": [
       "src-tauri/src/artifacts/server.rs"
      ],
      "detour": false,
      "stop": 1
     },
     {
      "text": "Vorschau-Adresse im Artefakt-Server gebaut, Anfragen laufen durch dieselbe Pfadregel.",
      "files": [
       "src-tauri/src/artifacts/server.rs"
      ],
      "detour": false,
      "stop": 1
     },
     {
      "text": "Befehl `vault_preview_url` gebaut, registriert und als TS-Wrapper `vaultPreviewUrl` bereitgestellt.",
      "files": [
       "src-tauri/src/commands/vault.rs",
       "src-tauri/src/lib.rs",
       "src/lib/vault.ts"
      ],
      "detour": false,
      "stop": 2
     },
     {
      "text": "Code-Karte und ADR 072 um die Vorschau und die CSP-Folge ergänzt.",
      "files": [
       "docs/code-map.md",
       "docs/decisions/072-bibliothek-bearbeiten.md"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Eigenen Diff gegengelesen; die Bibliothek bekommt einen eigenen Token, Server-Pfad nachgezogen, Prüfkette erneut gelaufen.",
      "files": [
       "src-tauri/src/artifacts/server.rs"
      ],
      "detour": false,
      "stop": 0
     },
     {
      "text": "Plan-Stand nachgezogen: Phase 2 erledigt, Findings, README, STATE und Commit-Text.",
      "files": [
       "docs/planning/2026-11-25_bibliothek-bearbeiten/FINDINGS.md",
       "docs/planning/2026-11-25_bibliothek-bearbeiten/phase-2-vorschau-adresse.md",
       "docs/planning/2026-11-25_bibliothek-bearbeiten/README.md",
       "STATE.md"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Eigene Pfade committet und gepusht.",
      "files": [],
      "detour": false,
      "stop": null
     }
    ],
    "stops": [
     {
      "title": "Eigener Token für die Bibliothek",
      "kind": "sec",
      "look": "Prüfen, ob der Bibliotheks-Token wirklich vom Artefakt-Token getrennt ist und ob die CSP-Freigabe des ganzen Bereichs vertretbar ist.",
      "ids": [
       "n1",
       "n3"
      ]
     },
     {
      "title": "Pfadregel und Zustand der Anfrage",
      "kind": "flow",
      "look": "Prüfen, ob die Vorschau ohne Warten auf Ready funktioniert und bei 403, 404 und Datei die richtigen Antworten gibt.",
      "ids": [
       "n2",
       "n5"
      ]
     },
     {
      "title": "Befehl vault_preview_url, ungeprüft",
      "kind": "ui",
      "look": "In der laufenden App die Adresse öffnen: vorhandene Datei, Betrachter mit ?view=1, fehlende Datei als 404.",
      "ids": [
       "n4"
      ]
     }
    ],
    "explain": [
     {
      "id": "d1",
      "text": "Die Änderungen führen den Befehl `vault_preview_url` samt Registrierung und TS-Wrapper `vaultPreviewUrl` ein und beschreiben die Vorschau in ADR 072 und der Code-Karte. Plan, README, STATE und Findings führen Phase 2 als erledigt und Phase 3 als nächste, mit den offenen Prüfpunkten."
     }
    ],
    "explain_stops": [
     {
      "id": "d1",
      "group": "0"
     }
    ]
   },
   "checks": {
    "by": "#4 Umsetzung",
    "sources": [],
    "chain": null,
    "tests": null,
    "coverage": null,
    "mutation": null,
    "gaps": []
   },
   "entries": [
    {
     "number": 1,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Die Bibliothek hängt im Artefakt-Server hinter einem **eigenen Zufalls-Token**, die Adresse bleibt `/<token>/bibliothek/<pfad>`. Nach einer https-Umleitung prüft die CSP den Pfad nicht. Bisher schützten dann zufällige Session-IDs oder Handles, Pfade wie `CLAUDE.md` sind aber ratbar. Mit gemeinsamem Token hätte jede andere Vorschau-Seite sie lesen können. Das ist aus der CSP-Regel hergeleitet und nicht nachgestellt. Es weicht vom Plan ab, der hinter `session_part` verzweigen wollte.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/artifacts/server.rs",
     "line_from": 198,
     "line_to": 210,
     "anchor_text": "        let mut reply = if token == self.token {\n            match segment_rest(rest, FILE_SEGMENT) {\n                Some(file_rest) => self.answer_file(file_rest, &wanted),\n                None => self.answer_artifact(rest, &wanted),\n            }\n        } else if token == self.library_token {\n            match segment_rest(rest, LIBRARY_SCOPE) {\n                Some(library_rest) => self.answer_library(library_rest, &wanted),\n                None => not_found(),\n            }\n        } else {\n            return not_found();\n        };"
    },
    {
     "number": 2,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Jede Anfrage läuft durch dieselbe Pfadregel wie Lesen und Speichern. Anders als im Plan wartet die Vorschau nicht auf den Zustand `Ready`: nach jedem Speichern läuft ein Abgleich (`Scanning`), und die Vorschau bliebe dann leer. Es genügt, dass Ordner und Aufbau bekannt sind.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/artifacts/server.rs",
     "line_from": 308,
     "line_to": 340,
     "anchor_text": "    /// Eine Datei der Bibliothek (ADR 072): `rest` ist ihr kodierter Pfad. Dateiliste und\n    /// Ordner-Ziele gibt es hier nicht.\n    fn answer_library(&self, rest: &str, wanted: &Wanted) -> Reply {\n        let Some(relative) = percent_decode(rest) else {\n            return not_found();\n        };\n        if wanted.list || relative.is_empty() || relative.ends_with('/') {\n            return not_found();\n        }\n        // Ordner und Aufbau stehen auch während eines Abgleichs und nach einem gescheiterten da.\n        // Auf den Zustand `Ready` zu warten, ließe die Vorschau gleich nach dem Speichern leer.\n        let status: VaultStatus = vault::status(&self.app);\n        let (Some(dir), Some(layout)) = (status.dir, status.layout) else {\n            return not_found();\n        };\n        let Ok(target) = edit::path_allowed(Path::new(&dir), layout, &relative) else {\n            return text_reply(403, \"Forbidden\", \"Nicht erlaubt\");\n        };\n        if !target.is_file() {\n            return not_found();\n        }\n        // Ohne Anfragetext, darf also in die CSP. Der ganze Bereich statt des Ordners der Datei:\n        // eine Seite lädt auch, was ein Verzeichnis höher liegt.\n        let scope = library_scope(&self.origin, &self.library_token);\n        file_reply(&target, wanted, &scope)\n    }\n}\n\n/// Was hinter dem Segment `segment/` am Anfang von `path` steht.\nfn segment_rest<'a>(path: &'a str, segment: &str) -> Option<&'a str> {\n    path.strip_prefix(segment)\n        .and_then(|rest: &str| rest.strip_prefix('/'))\n}"
    },
    {
     "number": 3,
     "tool": "note",
     "note_kind": "risk",
     "resolves": null,
     "text": "Die CSP erlaubt einer HTML-Datei der Bibliothek den ganzen Bibliotheks-Bereich (AK 3). Ihre Skripte können damit jede freigegebene Datei lesen, deren Pfad sie kennen oder raten, etwa `CLAUDE.md` oder das Gedächtnis, und über https verschicken. Fremde HTML-Dateien in der Bibliothek sind wie fremder Code zu behandeln. So steht es jetzt auch in ADR 072.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/artifacts/server.rs",
     "line_from": 336,
     "line_to": 339,
     "anchor_text": "/// Was hinter dem Segment `segment/` am Anfang von `path` steht.\nfn segment_rest<'a>(path: &'a str, segment: &str) -> Option<&'a str> {\n    path.strip_prefix(segment)\n        .and_then(|rest: &str| rest.strip_prefix('/'))"
    },
    {
     "number": 4,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "`vault_preview_url` prüft nur die Pfadregel und baut die Adresse je Segment prozentkodiert. Ob die Datei existiert, klärt erst die Anfrage (404). Nichts davon ist ausgeführt worden, belegt ist nur die Prüfkette. Der Server braucht die laufende App.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/commands/vault.rs",
     "line_from": 184,
     "line_to": 197,
     "anchor_text": "/// Die Adresse einer Datei der Bibliothek im Artefakt-Server; ohne `?view=1` liefert er darunter\n/// die Datei selbst. Ob es sie gibt, prüft erst die Anfrage.\n#[tauri::command]\npub async fn vault_preview_url(\n    app: tauri::AppHandle,\n    path: String,\n) -> Result<String, CommandError> {\n    let (root, layout) = library_folder(&app)?;\n    edit::path_allowed(&root, layout, &path).map_err(CommandError::Internal)?;\n    let server = app\n        .try_state::<ArtifactServer>()\n        .ok_or_else(|| CommandError::Internal(SERVER_MISSING.to_owned()))?;\n    Ok(server.library_file_url(&path))\n}"
    },
    {
     "number": 5,
     "tool": "figure",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": "Bereiche des Artefakt-Servers je Token",
     "mermaid": "flowchart LR\n  A[Anfrage auf 127.0.0.1] --> T{Token}\n  T -->|Artefakt-Token| F[~datei: einzelne Datei]\n  T -->|Artefakt-Token| S[Session-ID: .artefakte]\n+ T -->|Bibliotheks-Token| L[bibliothek: answer_library]\n+ L --> P{path_allowed}\n+ P -->|nein| N403[403]\n+ P -->|ja, keine Datei| N404[404]\n+ P -->|ja| R[file_reply mit CSP für den Bereich]",
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null
    }
   ]
  },
  {
   "key": "3",
   "title": "Oberfläche: Bereich, Baum, Übersicht, Ansicht",
   "tidy": {
    "result": "Die Bibliothek ist ein eigener Bereich im Hauptfenster, erreichbar über den Knopf „Bibliothek“ der Seitenleiste, mit Baum, Übersicht, Dateiansicht mit Vorschau und Suche im Inhalt. Geprüft ist das nur auf einer Prüfseite mit nachgestelltem Core; in der laufenden App ist es nicht ausgeführt.",
    "way": [
     {
      "text": "Plan, Entwurf und vorhandene Bausteine gelesen, Konventionen und Dateigrößen geprüft.",
      "files": [
       "docs/planning/2026-11-25_bibliothek-bearbeiten/phase-3-bereich-und-baum.md"
      ],
      "detour": false,
      "stop": 0
     },
     {
      "text": "Store, Zeilen-Funktion, Komponenten und Einstieg geschrieben; Store und Seitenleiste verdrahtet.",
      "files": [
       "src/stores/library.ts",
       "src/features/vault/libraryRows.ts",
       "src/features/vault/LibraryView.tsx"
      ],
      "detour": false,
      "stop": 0
     },
     {
      "text": "Suchlimit im Core von 50 auf 200 angehoben, damit der Baum bei häufigen Begriffen alle Dateien bekommt.",
      "files": [
       "src-tauri/src/vault/search.rs",
       "src/features/vault/useLibrarySearch.ts"
      ],
      "detour": false,
      "stop": 1
     },
     {
      "text": "Der Baum heftet nur einen Gruppenkopf an, statt eines Abschnitts je Gruppe; aufgeklappt wird im Öffnen-Handler.",
      "files": [
       "src/features/vault/LibraryTree.tsx"
      ],
      "detour": false,
      "stop": 2
     },
     {
      "text": "Auf der Prüfseite war der schmale Baum nach „← Bibliothek“ leer; Nullmessungen werden jetzt verworfen.",
      "files": [
       "src/features/vault/LibraryTree.tsx",
       "src/features/vault/LibraryView.tsx"
      ],
      "detour": false,
      "stop": 2
     },
     {
      "text": "Die Aufklapp-Zeichen fehlten, weil ihre Stile in RepoTree.css lagen; sie liegen jetzt beim Bauteil TreeToggle.",
      "files": [
       "src/features/files/TreeToggle.css",
       "src/features/files/RepoTree.css",
       "src/features/files/TreeToggle.tsx"
      ],
      "detour": false,
      "stop": 2
     },
     {
      "text": "Zustände auf einer Prüfseite mit nachgestelltem Core fotografiert; Vorschau-Rahmen und Ansicht nicht in der laufenden App ausgeführt.",
      "files": [
       "src/features/vault/LibraryPreviewFrame.tsx",
       "src/features/vault/LibraryFileView.tsx"
      ],
      "detour": false,
      "stop": 3
     }
    ],
    "stops": [
     {
      "title": "Bibliothek als eigener Bereich",
      "kind": "flow",
      "look": "Prüfen, ob jede Navigations-Aktion den Bereich schließt und Sessions im Hintergrund nicht als gesehen gelten.",
      "ids": [
       "n1"
      ]
     },
     {
      "title": "Suche auf 200 Treffer angehoben",
      "kind": "data",
      "look": "Prüfen, ob bei häufigen Begriffen alle Dateien im Baum erscheinen, während die Agenten-Werkzeuge bei 20 bleiben.",
      "ids": [
       "n2"
      ]
     },
     {
      "title": "Baum: Gruppenkopf und Zeichen",
      "kind": "ui",
      "look": "Prüfen, ob der Baum nach dem Ausblenden wieder erscheint, der angeheftete Gruppenkopf stimmt und die Aufklapp-Zeichen sichtbar sind.",
      "ids": [
       "n3",
       "n5"
      ]
     },
     {
      "title": "Vorschau in der App ungeprüft",
      "kind": "sec",
      "look": "In der laufenden App den Seitenleisten-Knopf, die Befehle, die Vorschau unter /bibliothek/ und das Nachladen bei vault://changed prüfen.",
      "ids": [
       "n9"
      ]
     }
    ],
    "explain": [
     {
      "id": "d1",
      "text": "Richtet den Bereich „Bibliothek“ im Hauptfenster ein: Store, Baum mit Suche im Inhalt, Übersicht und Dateiansicht, dazu das Suchlimit 200 im Core. Plan, Findings, STATE und Doku ziehen den Stand nach und markieren Phase 3 als complete."
     }
    ],
    "explain_stops": [
     {
      "id": "d1",
      "group": "0"
     }
    ]
   },
   "checks": {
    "by": "#6 Umsetzung",
    "sources": [],
    "chain": {
     "command": "check.ps1",
     "ok": true
    },
    "tests": null,
    "coverage": null,
    "mutation": null,
    "gaps": []
   },
   "entries": [
    {
     "number": 1,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Die Bibliothek ist jetzt ein eigener Bereich im Hauptfenster. Wie bei den Einstellungen setzt jede Navigations-Aktion `showLibrary` zurück, und der Bereich zählt als „Hauptinhalt ersetzt“, damit Sessions im Hintergrund nicht als gesehen gelten. Suchdialog und Ctrl K bleiben bis Phase 6.",
     "caption": null,
     "mermaid": null,
     "path": "src/stores/sessions.ts",
     "line_from": 1,
     "line_to": 40,
     "anchor_text": "import { create } from 'zustand';\nimport type { ModelId } from '@/lib/bindings/ModelId';\n\nexport const SESSION_VIEWS = ['chat', 'files', 'review', 'artifacts', 'note'] as const;\nexport type SessionView = (typeof SESSION_VIEWS)[number];\n\nexport const PROJECT_VIEWS = ['overview', 'files', 'artifacts', 'note'] as const;\nexport type ProjectView = (typeof PROJECT_VIEWS)[number];\n\nexport const IMPLEMENTATION_VIEWS = ['flow', 'files', 'review', 'artifacts', 'note'] as const;\nexport type ImplementationViewKind = (typeof IMPLEMENTATION_VIEWS)[number];\n\nexport type RenameKind = 'session' | 'project' | 'implementation';\n\nexport interface RenameTarget {\n  kind: RenameKind;\n  id: string;\n}\n\n/** Vorbelegung für „Neues Vorhaben“ aus einer Einstiegszeile (ADR 040). */\nexport interface NewSessionPrefill {\n  task: string;\n  model: ModelId | null;\n  repositoryIds: string[];\n}\n\ninterface SessionsState {\n  activeSessionId: string | null;\n  /** Reiter der offenen Session; beim Wechsel kommt der zuletzt gewählte Reiter der Ziel-Session zurück. */\n  activeView: SessionView;\n  /** Session-ID → zuletzt gewählter Reiter; fehlt ein Eintrag, öffnet die Session im Chat. */\n  viewBySession: Record<string, SessionView>;\n  showNewSession: boolean;\n  /** Vorbelegung des Dialogs „Neues Vorhaben“; `null` = leerer Dialog. */\n  newSessionPrefill: NewSessionPrefill | null;\n  /** `true`: die Einstellungsseite statt Session, Übersicht oder „Neues Vorhaben“. */\n  showSettings: boolean;\n  /** `true`: der Bereich „Bibliothek“ statt Session, Übersicht oder Einstellungen. */\n  showLibrary: boolean;\n  activeProjectId: string | null;"
    },
    {
     "number": 2,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Der Kern kürzte jede Suche auf 50 Treffer, der Plan verlangt 200. Ohne diese Anhebung fehlten im Baum bei häufigen Begriffen Dateien. Die Agenten-Werkzeuge haben ihre eigene Grenze (20), der Suchdialog fragt selbst 50 an.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/vault/search.rs",
     "line_from": 23,
     "line_to": 23,
     "anchor_text": "const MAX_LIMIT: u32 = 200;"
    },
    {
     "number": 3,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Der Baum ist eine reine Zeilen-Funktion plus virtualisierte Liste. Angeheftet ist immer nur ein Gruppenkopf, wie beim Dateien-Baum: statt eines gemeinsamen Abschnitts je Gruppe, den eine virtualisierte Liste nicht hat. Aufgeklappt wird im Öffnen-Handler, nicht in einem Effekt.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/libraryRows.ts",
     "line_from": 278,
     "line_to": 318,
     "anchor_text": "/** Die sichtbaren Zeilen des Baums in der Reihenfolge der Anzeige. Gruppen und Untergruppen ohne\n *  (passende) Einträge fehlen. */\nexport function buildLibraryRows(\n  tree: VaultTree,\n  expanded: Record<string, boolean>,\n  filter: LibraryFilter,\n  openPath: string | null,\n): LibraryRow[] {\n  const needle: string = filter.text.trim().toLowerCase();\n  const context: BuildContext = {\n    rows: [],\n    expanded,\n    isSearching: needle !== '',\n    needle,\n    contentHits: filter.contentHits,\n    openPath,\n  };\n  for (const definition of LIBRARY_GROUPS) {\n    const artifacts: VaultTreeArtifact[] = tree.artifacts\n      .filter((artifact: VaultTreeArtifact) => artifact.group === definition.id)\n      .flatMap((artifact: VaultTreeArtifact) => matching(context, artifact) ?? []);\n    if (artifacts.length === 0) {\n      continue;\n    }\n    const key: string = groupKey(definition.id);\n    const isOpen: boolean = isRowOpen(context, key);\n    context.rows.push({\n      kind: 'group',\n      key,\n      group: definition.id,\n      depth: 0,\n      label: definition.label,\n      count: artifacts.length,\n      isOpen,\n    });\n    if (isOpen) {\n      pushSubgroups(context, definition.id, artifacts);\n    }\n  }\n  return context.rows;\n}"
    },
    {
     "number": 4,
     "tool": "note",
     "note_kind": "finding",
     "resolves": null,
     "text": "Auf der Prüfseite gefunden: In schmaler Breite war der Baum nach „← Bibliothek“ leer. Der ausgeblendete Baum maß jede Zeile mit Höhe 0, der Virtualisierer behielt das. Nullmessungen werden jetzt verworfen. 🟡 Der Dateien-Baum (`RepoTree`) virtualisiert nach demselben Muster; ob er dasselbe tut, ist nicht geprüft.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryTree.tsx",
     "line_from": 73,
     "line_to": 90,
     "anchor_text": "    // Virtualisierer das, hätte der Baum beim Zurückkehren keine Höhe und zeichnete keine Zeile mehr.\n    measureElement: (element: Element): number =>\n      element.getBoundingClientRect().height ||\n      estimateHeight(rows[Number(element.getAttribute('data-index'))]),\n    // Eine angesprungene Zeile landet nicht unter der angehefteten Kopfzeile.\n    scrollPaddingStart: GROUP_HEIGHT,\n  });\n\n  const foundIndex: number =\n    activeKey === null ? -1 : rows.findIndex((row: LibraryRow) => row.key === activeKey);\n  const activeIndex: number = foundIndex >= 0 ? foundIndex : 0;\n\n  // Die geöffnete Datei rückt einmal in die Mitte, sobald ihre Zeile im Baum steht. Ohne Abhängigkeiten:\n  // in schmaler Breite ist der Baum ausgeblendet und kann erst beim Anzeigen scrollen.\n  const openIndex: number = rows.findIndex(\n    (row: LibraryRow) => row.kind === 'file' && row.path === openPath,\n  );\n  useEffect(() => {"
    },
    {
     "number": 5,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Die Stile des Aufklapp-Zeichens lagen in `RepoTree.css`, obwohl `TreeToggle` ein eigenes Bauteil ist. Auf der Prüfseite fehlten deshalb alle Zeichen im Bibliotheks-Baum. Sie liegen jetzt beim Bauteil.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/files/TreeToggle.tsx",
     "line_from": 1,
     "line_to": 10,
     "anchor_text": "import type { ReactElement } from 'react';\nimport './TreeToggle.css';\n\ninterface TreeToggleProps {\n  /** `null`: die Zeile klappt nicht; der Platz bleibt, damit die Spalten fluchten. */\n  open: boolean | null;\n}\n\n/** Das Dreieck einer Baumzeile (Stile: `.repo-tree__toggle`). */\nexport function TreeToggle({ open }: TreeToggleProps): ReactElement {"
    },
    {
     "number": 6,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null,
     "screen": {
      "name": "Bibliothek: Übersicht und Baum",
      "deviation": "Schmal hat auch die Übersicht „← Bibliothek“ (im Entwurf führt von dort kein Weg zurück); Beispieldaten sind nachgestellt.",
      "shots": 5,
      "label": "1366 · dunkel",
      "image": "bilder/p3-6-1.png"
     }
    },
    {
     "number": 7,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null,
     "screen": {
      "name": "Bibliothek: Datei-Ansicht",
      "deviation": "Bis Phase 4 zeigt auch jede bearbeitbare Datei nur die Ansicht; der Rahmeninhalt ist ein Platzhalter.",
      "shots": 4,
      "label": "1366 · hell",
      "image": "bilder/p3-7-1.png"
     }
    },
    {
     "number": 8,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null,
     "screen": {
      "name": "Bibliothek: Suche und Zustände",
      "deviation": "Beim Laden bleibt die rechte Seite leer, statt eine leere Übersicht zu zeigen.",
      "shots": 5,
      "label": "Suche mit „im Text“",
      "image": "bilder/p3-8-1.png"
     }
    },
    {
     "number": 9,
     "tool": "note",
     "note_kind": "risk",
     "resolves": null,
     "text": "Nicht in der laufenden App gelaufen: Seitenleisten-Knopf, die Befehle `vault_tree`/`vault_find`/`vault_open`, die Vorschau unter `/bibliothek/` samt der Frage, ob `galerie.html` ohne `?view=1` ihr CSS lädt, und das Nachladen bei `vault://changed`. Die Fotos stammen von einer Prüfseite mit nachgestelltem Core; der Rahmen zeigt dort einen Platzhalter. `pnpm tauri dev` liefe gegen die echte Datenbank.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryPreviewFrame.tsx",
     "line_from": 28,
     "line_to": 70,
     "anchor_text": "\n  // Die Adresse gilt nur bis zum Ende der App, deshalb wird sie bei jedem Öffnen neu geholt.\n  useEffect(() => {\n    const controller = new AbortController();\n    vaultPreviewUrl(path)\n      .then((url: string) => {\n        if (!controller.signal.aborted) {\n          setLoaded({ path, url, error: null });\n        }\n      })\n      .catch((reason: unknown) => {\n        console.error('Vorschau-Adresse nicht geholt', reason);\n        if (!controller.signal.aborted) {\n          setLoaded({ path, url: null, error: commandErrorText(reason) });\n        }\n      });\n    return (): void => {\n      controller.abort();\n    };\n  }, [path]);\n\n  if (loaded === null || loaded.path !== path) {\n    return <p className=\"library__frame-note\">Ansicht wird geladen …</p>;\n  }\n  if (loaded.url === null) {\n    return (\n      <p className=\"library__frame-note library__frame-note--error\" role=\"alert\">\n        {loaded.error}\n      </p>\n    );\n  }\n  const source: string = mode === 'viewer' ? `${loaded.url}${VIEWER_QUERY}` : loaded.url;\n  return (\n    <iframe\n      key={`${source}|${String(stamp)}`}\n      className=\"library__frame\"\n      src={source}\n      // Ohne `allow-same-origin`: die Seite erreicht den Verwalter nicht. Kein `srcdoc` — das erbte die App-CSP.\n      sandbox=\"allow-scripts\"\n      title={`Ansicht ${fileNameOf(path)}`}\n    />\n  );\n}"
    }
   ]
  },
  {
   "key": "4",
   "title": "Oberfläche: Editor, Speichern, Entwürfe",
   "tidy": {
    "result": "Die Phase macht die Bibliothek bearbeitbar: Dateien lassen sich im CodeMirror-Editor ändern, Entwürfe bleiben bis zum Speichern oder Verwerfen erhalten, und Ungespeichertes ist überall markiert. Speichern, Konflikt- und Spiegelfehler sind abgefangen und sichtbar.",
    "way": [
     {
      "text": "Plan, Phase, Findings und Code-Stil gelesen, bevor Pakete oder Code angefasst wurden.",
      "files": [],
      "detour": false,
      "stop": null
     },
     {
      "text": "CodeMirror-Pakete in exakt gepinnten Versionen installiert; lang-markdown auf 6.5.2 gehalten, weil 6.5.3 unter die Alterssperre fiel.",
      "files": [
       "package.json"
      ],
      "detour": false,
      "stop": 2
     },
     {
      "text": "Entwurfsablage, Speichern und Editor-Logik gebaut; der Entwurf entsteht beim Tippen und verschwindet, sobald der Text dem Plattenstand gleicht.",
      "files": [
       "src/lib/libraryDrafts.ts",
       "src/stores/library.ts",
       "src/features/vault/useLibraryFile.ts"
      ],
      "detour": false,
      "stop": 0
     },
     {
      "text": "Editor-Setup mit HighlightStyle gebaut, damit Überschriften Farbe und Fettdruck zugleich behalten.",
      "files": [
       "src/features/vault/editor/setup.ts"
      ],
      "detour": false,
      "stop": 1
     },
     {
      "text": "Datei-Ansicht, Meta-Zeile, Vorschau und Konfliktdialog gebaut; der Editor bleibt in der Vorschau eingehängt.",
      "files": [
       "src/features/vault/LibraryFileView.tsx",
       "src/features/vault/LibraryConflictDialog.tsx"
      ],
      "detour": false,
      "stop": 3
     },
     {
      "text": "Ungespeichert-Marken in Baum, Übersicht und Seitenleiste eingebaut, ohne dass Tippen Baum oder Seitenleiste neu zeichnet.",
      "files": [
       "src/features/vault/libraryRows.ts",
       "src/features/vault/LibraryOverview.tsx",
       "src/features/vault/LibraryTree.tsx"
      ],
      "detour": false,
      "stop": 4
     },
     {
      "text": "Listenzeichen in der Markdown-Vorschau per CSS wiederhergestellt; nur für die Bibliothek-Vorschau behoben.",
      "files": [
       "src/features/vault/LibraryMarkdownPreview.css"
      ],
      "detour": false,
      "stop": 5
     },
     {
      "text": "Statuszeile zeigt nach gescheitertem Spiegeln Abgleich gescheitert statt gespiegelt; danach Prüfkette, Fotos und Doku nachgezogen und committet.",
      "files": [
       "src/features/vault/LibraryToolbar.tsx"
      ],
      "detour": false,
      "stop": 3
     }
    ],
    "stops": [
     {
      "title": "Entwurf, Verfall und Speichern",
      "kind": "data",
      "look": "Prüfen, ob Verworfen · Rückgängig auch beim Weitertippen verfällt und ob ein Entwurf bei unlesbarer Datei bearbeitbar bleibt.",
      "ids": [
       "n1",
       "n4"
      ]
     },
     {
      "title": "Editor-Stil und Tastenkürzel",
      "kind": "ui",
      "look": "Überschriften zeigen Farbe und Fettdruck zusammen; Strg H ist selbst belegt, das Suchpaket bindet nur Strg F.",
      "ids": [
       "n2"
      ]
     },
     {
      "title": "Pakete fest gepinnt",
      "kind": "sec",
      "look": "Je eine Version von state, language und @lezer/highlight; lang-markdown bleibt auf 6.5.2 wegen der Alterssperre.",
      "ids": [
       "n3"
      ]
     },
     {
      "title": "Konflikt und Spiegel-Fehler",
      "kind": "flow",
      "look": "Gelöschte Datei: Dialog ohne Uhrzeit und ohne Neu laden; nach gescheitertem Spiegeln steht Abgleich gescheitert in der Statuszeile.",
      "ids": [
       "n5",
       "n7"
      ]
     },
     {
      "title": "Ungespeichert-Marken überall",
      "kind": "ui",
      "look": "Punkt an Datei, Ordner, Übersicht, Trefferzeile und Knopf Bibliothek; verwaiste Entwürfe bleiben über die Übersicht erreichbar.",
      "ids": [
       "n6"
      ]
     },
     {
      "title": "Listenzeichen in der Vorschau",
      "kind": "ui",
      "look": "Listen ohne Punkte und Nummern; die Korrektur gilt nur für die Bibliothek, Chat und andere Stellen mit Markdown sind ungeprüft.",
      "ids": [
       "n8"
      ]
     }
    ],
    "explain": [],
    "explain_stops": []
   },
   "checks": {
    "by": "#7 Umsetzung",
    "sources": [],
    "chain": null,
    "tests": null,
    "coverage": null,
    "mutation": null,
    "gaps": []
   },
   "entries": [
    {
     "number": 1,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Ein Entwurf entsteht erst beim Tippen und verschwindet, sobald der Text wieder dem Plattenstand gleicht. Tippen wird 300 ms entprellt nach `localStorage` geschrieben, ein wegfallender Entwurf sofort, damit nach schnellem Beenden nichts Gespeichertes wieder auftaucht.\n\n**Abweichung:** „Verworfen · Rückgängig“ verfällt nicht erst beim Öffnen einer anderen Datei, sondern auch beim Weitertippen. Sonst überschriebe „Rückgängig“ das neu Getippte.",
     "caption": null,
     "mermaid": null,
     "path": "src/stores/library.ts",
     "line_from": 195,
     "line_to": 216,
     "anchor_text": "          : { ...state.drafts, [path]: { ...base, text } };\n      // Wer nach dem Verwerfen weitertippt, soll das Neue nicht durch „Rückgängig“ verlieren.\n      return { drafts, lastDiscarded: null };\n    });\n  },\n  receiveFile: (file: LibraryLoadedFile): void => {\n    set((state: LibraryState) => {\n      const draft: LibraryDraft | undefined = state.drafts[file.path];\n      const previous: LibraryLoadedFile | null = keptFor(state.loaded, file.path);\n      const isReplaced: boolean =\n        draft === undefined && previous !== null && previous.text !== file.text;\n      return {\n        loaded: file,\n        loadError: null,\n        drafts: draft?.text === file.text ? withoutDraft(state.drafts, file.path) : state.drafts,\n        contentVersion: isReplaced ? state.contentVersion + 1 : state.contentVersion,\n      };\n    });\n  },\n  failLoad: (path: string, message: string): void => {\n    set((state: LibraryState) => ({\n      loadError: { path, message },"
    },
    {
     "number": 2,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "`HighlightStyle` übernimmt je Tag nur die letzte Regel (`tagHighlighter` in `@lezer/highlight` überschreibt). Wie im Entwurf notiert hätten Überschriften deshalb ihre Farbe verloren, nun stehen Farbe und Fettdruck in einem Eintrag. Strg H ist selbst belegt, weil das Suchpaket nur Strg F bindet.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/editor/setup.ts",
     "line_from": 76,
     "line_to": 96,
     "anchor_text": "  { tag: [tags.comment, tags.quote], color: 'var(--color-code-comment)' },\n  { tag: [tags.number, tags.bool, tags.atom], color: 'var(--color-code-number)' },\n  {\n    tag: [tags.function(tags.variableName), tags.link, tags.url],\n    color: 'var(--color-code-function)',\n  },\n  {\n    tag: [tags.typeName, tags.className, tags.propertyName, tags.attributeName],\n    color: 'var(--color-code-type)',\n  },\n  { tag: [tags.variableName, tags.monospace], color: 'var(--color-code-variable)' },\n  { tag: tags.strong, fontWeight: '700' },\n  { tag: tags.emphasis, fontStyle: 'italic' },\n]);\n\nconst SEARCH_MATCH = 'color-mix(in srgb, var(--color-status-waiting) 24%, transparent)';\nconst ACTIVE_LINE = 'color-mix(in srgb, var(--color-bg-hover) 60%, transparent)';\n\n/** Nur Tokens der App: Hell und Dunkel wechseln damit ohne zweites Theme. */\nexport const editorTheme: Extension = EditorView.theme({\n  '&': {"
    },
    {
     "number": 3,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Exakt gepinnt, je genau eine Version von `state`, `language` und `@lezer/highlight` (`pnpm why`). `lang-markdown` steht auf 6.5.2, weil 6.5.3 jünger als einen Tag war und unter die Alterssperre von pnpm fiel.",
     "caption": null,
     "mermaid": null,
     "path": "package.json",
     "line_from": 1,
     "line_to": 40,
     "anchor_text": "{\n  \"name\": \"verwalter\",\n  \"private\": true,\n  \"version\": \"0.77.0\",\n  \"packageManager\": \"pnpm@12.6.0\",\n  \"type\": \"module\",\n  \"scripts\": {\n    \"dev\": \"vite\",\n    \"build\": \"tsc -p tsconfig.json --noEmit && vite build\",\n    \"lint\": \"eslint . --max-warnings 0\",\n    \"typecheck\": \"tsc -p tsconfig.json --noEmit && tsc -p tsconfig.node.json --noEmit\",\n    \"format\": \"prettier --write src\",\n    \"format:check\": \"prettier --check src\",\n    \"bindings\": \"cargo run --manifest-path src-tauri/Cargo.toml --example gen-bindings\",\n    \"rust:fmt\": \"cargo fmt --manifest-path src-tauri/Cargo.toml --check\",\n    \"rust:clippy\": \"cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings\",\n    \"check\": \"pnpm lint && pnpm typecheck && pnpm format:check && pnpm build && pnpm rust:fmt && pnpm rust:clippy\",\n    \"tauri\": \"tauri\"\n  },\n  \"dependencies\": {\n    \"@codemirror/autocomplete\": \"6.20.4\",\n    \"@codemirror/commands\": \"6.11.2\",\n    \"@codemirror/lang-css\": \"6.3.1\",\n    \"@codemirror/lang-html\": \"6.4.12\",\n    \"@codemirror/lang-javascript\": \"6.2.5\",\n    \"@codemirror/lang-json\": \"6.0.2\",\n    \"@codemirror/lang-markdown\": \"6.5.2\",\n    \"@codemirror/lang-python\": \"6.2.1\",\n    \"@codemirror/lang-xml\": \"6.1.0\",\n    \"@codemirror/lang-yaml\": \"6.1.3\",\n    \"@codemirror/language\": \"6.13.1\",\n    \"@codemirror/search\": \"6.7.3\",\n    \"@codemirror/state\": \"6.7.6\",\n    \"@codemirror/view\": \"6.44.2\",\n    \"@lezer/highlight\": \"1.2.5\",\n    \"@tanstack/react-virtual\": \"^3.14.13\",\n    \"@tauri-apps/api\": \"^2\",\n    \"@tauri-apps/plugin-dialog\": \"^2.8.0\",\n    \"@tauri-apps/plugin-opener\": \"^2.6.0\",\n    \"@xterm/addon-fit\": \"0.11.0\","
    },
    {
     "number": 4,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Der Editor bleibt in der Vorschau eingehängt und ist nur ausgeblendet, damit Rückgängig-Verlauf und Cursor den Wechsel überstehen. CodeMirror lädt per `lazy` erst mit der ersten bearbeitbaren Datei, nicht beim App-Start. Strg S greift auch außerhalb des Editors. Ein Entwurf bleibt bearbeitbar, selbst wenn die Datei auf der Platte inzwischen zu groß oder nicht lesbar ist.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryFileView.tsx",
     "line_from": 218,
     "line_to": 245,
     "anchor_text": "    );\n  }\n\n  function renderPreview(): ReactElement {\n    if (isMarkdown) {\n      return <LibraryMarkdownPreview path={file.path} />;\n    }\n    return (\n      <LibraryHtmlPreview\n        key={file.path}\n        path={file.path}\n        stamp={file.modifiedMs}\n        hasDraft={hasDraft}\n      />\n    );\n  }\n\n  function renderBody(): ReactElement {\n    if (isEditable) {\n      return renderEditable();\n    }\n    if (previewMode !== null) {\n      return <LibraryPreviewFrame path={file.path} mode={previewMode} stamp={file.modifiedMs} />;\n    }\n    return (\n      <div className=\"library__empty\">\n        <b>Keine Ansicht für diesen Typ</b>\n        <p>Mit „Extern öffnen“ geht die Datei im Standardprogramm auf.</p>"
    },
    {
     "number": 5,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Gelöschte Datei: Fehlt die Datei auf der Platte (`modifiedMs` 0), nennt der Dialog das ohne Uhrzeit und lässt „Neu laden“ weg, weil es nichts zu laden gibt. „Neu laden, meine verwerfen“ liest erst und verwirft nur bei Erfolg. Der verworfene Text bleibt über „Rückgängig“ erreichbar.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryConflictDialog.tsx",
     "line_from": 30,
     "line_to": 60,
     "anchor_text": "      </h3>\n      <p className=\"library-conflict__text\">\n        <b>{name}</b>{' '}\n        {isMissing\n          ? 'gibt es seit dem Öffnen nicht mehr — gelöscht oder umbenannt von einem Agenten, Google Drive oder einem anderen Programm.'\n          : `ist seit dem Öffnen woanders gespeichert worden (${changedText(modifiedMs, new Date())}) — von einem Agenten, Google Drive oder einem anderen Programm.`}\n      </p>\n      <p className=\"library-conflict__text\">Deine Änderungen sind noch nicht gespeichert.</p>\n      <div className=\"library-conflict__actions\">\n        <button\n          type=\"button\"\n          className=\"library__button library__button--quiet\"\n          onClick={closeConflict}\n        >\n          Abbrechen\n        </button>\n        {!isMissing && (\n          <button\n            type=\"button\"\n            className=\"library__button library__button--danger\"\n            onClick={(): void => {\n              reloadDiscardingDraft(path);\n            }}\n          >\n            Neu laden, meine verwerfen\n          </button>\n        )}\n        <button\n          type=\"button\"\n          className=\"library__button library__button--primary\"\n          onClick={(): void => {"
    },
    {
     "number": 6,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "„ungespeichert“ steht an Datei, Ordner-Eintrag, Übersicht, Trefferzeile und als Punkt am Knopf „Bibliothek“. Die Oberflächen abonnieren nur Pfade bzw. die Anzahl, nicht den Entwurfstext: Tippen zeichnet weder Baum noch Seitenleiste neu. Ein Entwurf, dessen Datei aus dem Baum verschwunden ist, bleibt über die Übersicht erreichbar und lässt sich dort kopieren oder verwerfen; sonst bliebe der Punkt für immer stehen. Prüfkette (Lint, Typen, Format, Build, rustfmt, clippy) ist grün. Der Editor ist ein eigenes Paket von 640 kB, das erst mit der ersten bearbeitbaren Datei lädt.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryOverview.tsx",
     "line_from": 40,
     "line_to": 75,
     "anchor_text": "  const recent: LibraryEntry[] = useMemo(() => recentEntries(tree), [tree]);\n  const now = new Date();\n\n  function renderItem({ artifact, file }: LibraryEntry, description: string): ReactElement {\n    return (\n      <li key={file.path}>\n        <button\n          type=\"button\"\n          className=\"library__recent\"\n          title={file.path}\n          onClick={(): void => {\n            onOpenFile(file.path);\n          }}\n        >\n          <LibraryKindMark path={file.path} />\n          <span className=\"library__recent-title\">\n            {artifact.title}\n            {artifact.isFolder && (\n              <span className=\"library__recent-inner\">\n                {' '}\n                · {pathInArtifact(artifact, file.path)}\n              </span>\n            )}\n          </span>\n          <span className=\"library__recent-description\">{description}</span>\n          <span className=\"library__recent-when\">{changedText(file.modifiedMs, now)}</span>\n        </button>\n      </li>\n    );\n  }\n\n  // Auch ein Entwurf ohne Datei im Baum muss erreichbar bleiben, sonst ließe er sich nie verwerfen.\n  function renderUnsaved(path: string): ReactElement {\n    const entry: LibraryEntry | null = findLibraryFile(tree, path);\n    if (entry !== null) {\n      return renderItem(entry, UNSAVED_TEXT);"
    },
    {
     "number": 7,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Aus der Sichtprüfung: Scheiterte das Spiegeln beim Speichern, stand oben weiter „gespiegelt“, direkt über der Fehlerleiste. Die Statuszeile zeigt jetzt wie im Entwurf „Abgleich gescheitert“, bis erneut gespiegelt wird oder eine andere Datei offen ist.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryToolbar.tsx",
     "line_from": 40,
     "line_to": 66,
     "anchor_text": "  const saveMirrorError: string | null = useLibraryStore((state) =>\n    state.lastSaved?.mirror.state === 'failed' && !state.lastSaved.isMirrorRetried\n      ? state.lastSaved.mirror.message\n      : null,\n  );\n  const filter: string = useLibraryStore((state) => state.filter);\n  const setFilter = useLibraryStore((state) => state.setFilter);\n  const showTree = useLibraryStore((state) => state.showTree);\n  const focusFilterTick: number = useLibraryStore((state) => state.focusFilterTick);\n\n  useEffect(() => {\n    if (focusFilterTick > 0) {\n      inputRef.current?.select();\n    }\n  }, [focusFilterTick]);\n\n  function renderState(): ReactElement {\n    // Scheitert das Spiegeln beim Speichern, stünde hier sonst „gespiegelt“ über der Fehlerleiste.\n    const failure: string | null = mirrorError ?? saveMirrorError;\n    if (failure !== null) {\n      return (\n        <span className=\"library__state library__state--error\" title={failure}>\n          Abgleich gescheitert\n        </span>\n      );\n    }\n    if (unsavedCount > 0) {"
    },
    {
     "number": 8,
     "tool": "note",
     "note_kind": "risk",
     "resolves": null,
     "text": "Die Markdown-Vorschau zeigte Listen ohne Punkte und Nummern: Die Grundstile von Tailwind entfernen sie, `src/components/Markdown.css` stellt sie nicht wieder her. Hier ist das nur für die Bibliothek-Vorschau behoben. Nach dem CSS zu urteilen fehlen die Zeichen auch überall sonst, wo `<Markdown>` benutzt wird, etwa im Chat (dort nicht angesehen, nicht geändert).",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryMarkdownPreview.css",
     "line_from": 7,
     "line_to": 16,
     "anchor_text": "    /* Die Grundstile von Tailwind nehmen Listen die Zeichen. In einer Datei der Bibliothek sind\n       Schrittnummern Inhalt. Aufgabenlisten bleiben ohne: ihre eigene Regel steht am Eintrag. */\n    ul {\n      list-style: disc;\n    }\n\n    ol {\n      list-style: decimal;\n    }\n  }"
    },
    {
     "number": 9,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "Prüfseite mit der echten Oberfläche und nachgestelltem Core, nicht die laufende App; die App-Seitenleiste ist nicht im Bild. Im Bild „ungespeichert“ steht „Neu“ vor dem Frontmatter, deshalb ist es dort als Überschrift eingefärbt.",
     "caption": null,
     "mermaid": null,
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null,
     "screen": {
      "name": "Datei bearbeiten",
      "deviation": "„Löschen“ folgt in Phase 5; hinter „gespiegelt nach ~\\.claude“ steht keine Uhrzeit (die Zeit steht bei „✓ gespeichert“).",
      "shots": 3,
      "label": "1366 · dunkel",
      "image": "bilder/p4-9-1.png"
     }
    },
    {
     "number": 10,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "Der Inhalt des HTML-Rahmens ist ein Platzhalter der Prüfseite; in der App liefert ihn der Artefakt-Server.",
     "caption": null,
     "mermaid": null,
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null,
     "screen": {
      "name": "Vorschau (Markdown, HTML)",
      "deviation": "Markdown nutzt das vorhandene Bauteil der App: Überschriften kleiner als im Entwurf.",
      "shots": 2,
      "label": "Markdown · dunkel",
      "image": "bilder/p4-10-1.png"
     }
    },
    {
     "number": 11,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null,
     "screen": {
      "name": "Konflikt beim Speichern",
      "deviation": "Gibt es die Datei nicht mehr, fehlt „Neu laden“ und der Text sagt das; ohne Entwurfsbild, der Dialog erscheint dort erst nach Klick.",
      "shots": 3,
      "label": "1366 · hell",
      "image": "bilder/p4-11-1.png"
     }
    },
    {
     "number": 12,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null,
     "screen": {
      "name": "Spiegeln scheitert",
      "deviation": "Fehlersatz kommt vom Core; das Entwurfsbild zeigt den Zustand vor dem Speichern.",
      "shots": 1,
      "label": "1366 · dunkel",
      "image": "bilder/p4-12-1.png"
     }
    },
    {
     "number": 13,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "Die Beispieldatei ist kurz, deshalb zeigt das Sprung-Bild nur den Cursor auf Zeile 12, nicht das Zentrieren.",
     "caption": null,
     "mermaid": null,
     "path": null,
     "line_from": null,
     "line_to": null,
     "anchor_text": null,
     "screen": {
      "name": "Übersicht mit Ungespeichertem und Sprung zur Fundstelle",
      "deviation": "Der Punkt am Knopf „Bibliothek“ ist nicht fotografiert: die App-Seitenleiste gehört nicht zur Prüfseite.",
      "shots": 2,
      "label": "Übersicht · dunkel",
      "image": "bilder/p4-13-1.png"
     }
    }
   ]
  },
  {
   "key": "5",
   "title": "Oberfläche: Neue Datei und Löschen",
   "tidy": {
    "result": "Phase 5 ergänzt den Bibliotheksbaum um „Neue Datei“ (Plus am Ordner) und Löschen mit einer Rückgängig-Leiste. Anlegen, Löschen und Zurückholen wurden bisher nur auf einer Prüfseite mit nachgestelltem Kern gesehen, nicht in der echten App.",
    "way": [
     {
      "text": "Plan, Stand, Projektregeln und Entwurfs-Hinweise gelesen; Bausteine und Stile gesichtet.",
      "files": [],
      "detour": false,
      "stop": null
     },
     {
      "text": "Kern-Verhalten nach Anlegen und Löschen geprüft: Schreib- und Löschbefehle sowie Baum und Schreibprüfung im Kern gelesen.",
      "files": [],
      "detour": false,
      "stop": null
     },
     {
      "text": "Überlagerung für angelegte und gelöschte Dateien, Namensprüfung und Store-Erweiterung umgesetzt.",
      "files": [
       "src/features/vault/libraryPending.ts",
       "src/features/vault/libraryPaths.ts",
       "src/stores/library.ts"
      ],
      "detour": false,
      "stop": 0
     },
     {
      "text": "Löschen mit Rückgängig-Leiste und Dialog „Neue Datei“ samt Stil gebaut.",
      "files": [
       "src/features/vault/libraryRemove.ts",
       "src/features/vault/LibraryUndoBar.tsx",
       "src/features/vault/LibraryNewFileDialog.tsx",
       "src/features/vault/LibraryNewFileDialog.css"
      ],
      "detour": false,
      "stop": 1
     },
     {
      "text": "Baum, Zeilen und Ansicht für Plus- und Mülleimer-Knopf angepasst.",
      "files": [
       "src/features/vault/libraryRows.ts",
       "src/features/vault/LibraryTree.tsx",
       "src/features/vault/LibraryView.tsx",
       "src/features/vault/LibraryFileView.tsx"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Prüfkette grün; Prüfseite aus Phase 4 kopiert und um Anlegen und Löschen erweitert.",
      "files": [
       "edit.py"
      ],
      "detour": false,
      "stop": 3
     },
     {
      "text": "Entwurfsfotos neu erstellt, weil ihnen eine Datendatei fehlte; das Löschen-Foto entspricht der Umsetzung.",
      "files": [],
      "detour": false,
      "stop": null
     },
     {
      "text": "Plan-Dokumente, STATE.md und code-map nachgezogen; Phase 5 committet und gepusht.",
      "files": [
       "STATE.md",
       "docs/code-map.md"
      ],
      "detour": false,
      "stop": null
     }
    ],
    "stops": [
     {
      "title": "Überlagerung bis zur Index-Bestätigung",
      "kind": "data",
      "look": "Prüfen, ob Baum, Übersicht und Editor nach Anlegen und Löschen sofort übereinstimmen, bevor der Abgleich läuft.",
      "ids": [
       "n1"
      ]
     },
     {
      "title": "„Rückgängig“ holt Entwurf zurück",
      "kind": "flow",
      "look": "Ob die Leiste ankündigt, dass ein ungespeicherter Entwurf bei weiterem Löschen oder Verlassen des Bereichs endgültig verloren geht.",
      "ids": [
       "n2"
      ]
     },
     {
      "title": "Namensprüfung spiegelt den Kern",
      "kind": "sec",
      "look": "Ob Endungsliste und Existenzprüfung ohne Groß-/Kleinschreibung mit dem Kern übereinstimmen und der Kern das letzte Wort behält.",
      "ids": [
       "n3"
      ]
     },
     {
      "title": "Anlegen nur auf Prüfseite gesehen",
      "kind": "flow",
      "look": "Anlegen, Löschen und Zurückholen einmal in der echten App mit Papierkorb, Spiegeln und Index durchspielen.",
      "ids": [
       "n4"
      ]
     }
    ],
    "explain": [],
    "explain_stops": []
   },
   "checks": {
    "by": "#8 Umsetzung",
    "sources": [],
    "chain": {
     "command": "check.ps1",
     "ok": true
    },
    "tests": null,
    "coverage": null,
    "mutation": null,
    "gaps": []
   },
   "entries": [
    {
     "number": 1,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Angelegte und gelöschte Dateien liegen als Überlagerung über dem Index-Baum, bis der neue Index sie bestätigt; so stehen Baum, Übersicht und Editor sofort richtig. Der Abgleich läuft erst, nachdem der neue Baum angezeigt ist, sonst könnte der Editor für ein Bild ohne Datei dastehen.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/libraryPending.ts",
     "line_from": 41,
     "line_to": 41,
     "anchor_text": "export function withPendingChanges("
    },
    {
     "number": 2,
     "tool": "note",
     "note_kind": "risk",
     "resolves": null,
     "text": "„Rückgängig“ holt auch den ungespeicherten Entwurf zurück, und die Leiste sagt das an. Ersetzt ein weiteres Löschen die Leiste oder wird der Bereich verlassen, ist der Entwurf endgültig weg; die Datei selbst liegt noch 30 Tage im Papierkorb.",
     "caption": null,
     "mermaid": null,
     "path": "src/stores/library.ts",
     "line_from": 432,
     "line_to": 446,
     "anchor_text": "  finishRestore: (trashId: string): void => {\n    set((state: LibraryState) => {\n      const removal: LibraryDeletion | null = deletionOf(state.removal, trashId);\n      if (removal === null) {\n        return {};\n      }\n      const { deleted, draft } = removal;\n      return {\n        removal: null,\n        drafts: draft === null ? state.drafts : { ...state.drafts, [deleted.path]: draft },\n      };\n    });\n  },\n  blockRestore: (trashId: string): void => {\n    set((state: LibraryState) => {"
    },
    {
     "number": 3,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Die Namensprüfung im Dialog spiegelt die Endungsliste des Kerns, damit „Anlegen“ gar nicht erst Abgelehntes anbietet; ob es die Datei schon gibt, wird ohne Groß-/Kleinschreibung geprüft, wie Windows es sieht. Das letzte Wort hat der Kern: er legt nur an, wenn nichts da ist.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/libraryPaths.ts",
     "line_from": 112,
     "line_to": 112,
     "anchor_text": "export function validateNewName("
    },
    {
     "number": 4,
     "tool": "note",
     "note_kind": "risk",
     "resolves": null,
     "text": "Anlegen, Löschen und Zurückholen liefen nie in der echten App. Gesehen wurden sie nur auf einer Prüfseite mit nachgestelltem Kern, also ohne Papierkorb, Spiegeln und Index.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/libraryRemove.ts",
     "line_from": 12,
     "line_to": 35,
     "anchor_text": "const deletingPaths = new Set<string>();\n\n/** Verschiebt eine Datei ohne Rückfrage in den Papierkorb; die Leiste bietet „Rückgängig“. Während\n *  ihres Speicherns passiert nichts. */\nexport function deleteLibraryFile({ artifact, file }: LibraryEntry): void {\n  const { path } = file;\n  if (deletingPaths.has(path) || useLibraryStore.getState().savingPath === path) {\n    return;\n  }\n  deletingPaths.add(path);\n  deleteVaultFile(path)\n    .then((deleted: VaultDeleted) => {\n      useLibraryStore.getState().removeFile(deleted, { artifact, file });\n    })\n    .catch((reason: unknown) => {\n      console.error('Datei der Bibliothek nicht gelöscht', reason);\n      useLibraryStore\n        .getState()\n        .failDelete(`„${fileNameOf(path)}“ nicht gelöscht: ${commandErrorText(reason)}`);\n    })\n    .finally(() => {\n      deletingPaths.delete(path);\n    });\n}"
    },
    {
     "number": 5,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryTree.tsx",
     "line_from": 271,
     "line_to": 271,
     "anchor_text": "  function renderAction(row: LibraryRow | undefined, index: number): ReactElement | null {",
     "screen": {
      "name": "Baum und Dateikopf: Plus und Mülleimer",
      "deviation": "Keine im Aufbau; Beispieldaten und Rahmen (Seitenleiste) unterscheiden sich vom Entwurf.",
      "shots": 4,
      "label": "1366 · dunkel (Ordner fokussiert)",
      "image": "bilder/p5-5-1.png"
     }
    },
    {
     "number": 6,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryNewFileDialog.tsx",
     "line_from": 30,
     "line_to": 70,
     "anchor_text": "export function LibraryNewFileDialog({\n  artifact,\n  folder,\n  existingPaths,\n  onClose,\n}: LibraryNewFileDialogProps): ReactElement {\n  const [name, setName] = useState<string>('');\n  const [isCreating, setIsCreating] = useState<boolean>(false);\n  /** Warum der Kern nicht angelegt hat; endet mit dem nächsten Tippen. */\n  const [refusal, setRefusal] = useState<string | null>(null);\n  const check: NewNameCheck = validateNewName(folder, name.trim(), existingPaths);\n  const isError: boolean = refusal !== null || check.state === 'invalid';\n  const canCreate: boolean = check.state === 'valid' && refusal === null && !isCreating;\n\n  async function create(path: string): Promise<void> {\n    const outcome: VaultWriteOutcome = await writeVaultText({\n      path,\n      text: '',\n      expectedHash: null,\n      force: false,\n      lineEnding: 'lf',\n      bom: false,\n    });\n    if (outcome.kind !== 'saved') {\n      // Ohne `expectedHash` gibt es kein `changed`; übrig ist `exists`.\n      setRefusal(NAME_TAKEN_TEXT);\n      setIsCreating(false);\n      return;\n    }\n    const entry: LibraryEntry = {\n      artifact,\n      file: { path, size: outcome.size, modifiedMs: outcome.modifiedMs, editable: true },\n    };\n    onClose();\n    const store = useLibraryStore.getState();\n    store.expand(revealKeysOf(entry));\n    store.showArrivedFile(entry, 'created', outcome.mirror);\n    if (outcome.environment !== null) {\n      useEnvironmentStore.getState().setStatus(outcome.environment);\n    }\n  }",
     "screen": {
      "name": "Dialog „Neue Datei“",
      "deviation": "Fokusring in der Akzentfarbe der App statt Blau.",
      "shots": 3,
      "label": "1366 · hell, gültig",
      "image": "bilder/p5-6-1.png"
     }
    },
    {
     "number": 7,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": "src/stores/library.ts",
     "line_from": 364,
     "line_to": 364,
     "anchor_text": "  showArrivedFile: (",
     "screen": {
      "name": "Neu angelegte Datei",
      "deviation": "Datei steht in der Sortierung des Baums, nicht am Ende; Editor-Inhalt und Größe stammen vom nachgestellten Kern.",
      "shots": 2,
      "label": "1366 · dunkel",
      "image": "bilder/p5-7-1.png"
     }
    },
    {
     "number": 8,
     "tool": "screen",
     "note_kind": null,
     "resolves": null,
     "text": "",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryUndoBar.tsx",
     "line_from": 23,
     "line_to": 70,
     "anchor_text": "export function LibraryUndoBar({\n  placement,\n}: {\n  placement: 'detail' | 'tree';\n}): ReactElement | null {\n  const removal: LibraryRemoval | null = useLibraryStore((state) => state.removal);\n  if (removal === null) {\n    return null;\n  }\n  const className = `library__bar library__undo--${placement}`;\n\n  if (removal.kind === 'restoreBlocked') {\n    return (\n      <p className={className} role=\"status\">\n        {RESTORE_BLOCKED_TEXT}\n      </p>\n    );\n  }\n  if (removal.kind === 'deleteFailed') {\n    return (\n      <p className={`${className} library__bar--error`} role=\"alert\">\n        {removal.message}\n      </p>\n    );\n  }\n  const { deleted, draft, isRestoring, error } = removal;\n  return (\n    <div className={className} role=\"status\">\n      <span\n        className=\"library__bar-text\"\n        title={deleted.mirrorCopy.state === 'kept' ? deleted.mirrorCopy.reason : undefined}\n      >\n        <b>Gelöscht:</b> {deleted.path}\n        {mirrorCopyText(deleted.mirrorCopy)}\n        {draft !== null && ' · samt ungespeicherten Änderungen'}\n        {error !== null && <span className=\"library__undo-error\"> · {error}</span>}\n      </span>\n      <button\n        type=\"button\"\n        className=\"library__button library__button--small\"\n        disabled={isRestoring}\n        onClick={undoLibraryDelete}\n      >\n        {isRestoring ? 'Holt zurück …' : 'Rückgängig'}\n      </button>\n    </div>\n  );\n}",
     "screen": {
      "name": "Leiste „Gelöscht … Rückgängig“",
      "deviation": "Zusätzlich zum Entwurf: schmal auch über dem Baum, Hinweise für abweichende Kopie, Entwurf, blockiertes Zurückholen und Löschfehler.",
      "shots": 6,
      "label": "1366 · dunkel",
      "image": "bilder/p5-8-1.png"
     }
    }
   ]
  },
  {
   "key": "6",
   "title": "Suchdialog entfernen, Ctrl K umstellen",
   "tidy": {
    "result": "Phase 6 stellt Ctrl K so um, dass es das Suchfeld der Bibliothek fokussiert, und entfernt den alten Suchdialog samt nur von ihm genutzten Helfern. Die Bindings bleiben unverändert; in der echten App ist nichts davon ausgeführt.",
    "way": [
     {
      "text": "Stand, Plan und Phase 6 gelesen sowie Fokus-Stellen und Dialog-Erwähnungen gesucht.",
      "files": [],
      "detour": false,
      "stop": null
     },
     {
      "text": "Ctrl K ruft jetzt openLibrary() und focusFilter() auf; der Fokus-Zähler wurde durch eine offene Bitte ersetzt, die das Feld löscht.",
      "files": [
       "src/app/App.tsx",
       "src/app/Sidebar.tsx",
       "src/stores/library.ts",
       "src/features/vault/LibraryToolbar.tsx"
      ],
      "detour": false,
      "stop": 0
     },
     {
      "text": "Dialog-Dateien, Befehl vault_preview mit image_data_url, Helfer in vaultGroups.ts und VaultIcons.tsx entfernt; lib.rs und vault.ts angepasst.",
      "files": [
       "src-tauri/src/lib.rs",
       "src/lib/vault.ts",
       "src/features/vault/vaultGroups.ts"
      ],
      "detour": false,
      "stop": 1
     },
     {
      "text": "Kommentare, Glossar und Code-Karte an den neuen Stand angepasst.",
      "files": [
       "src-tauri/src/commands/vault.rs",
       "docs/glossary.md"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Prüfkette zweimal gelaufen; dazwischen wurde vault.rs geändert.",
      "files": [
       "src-tauri/src/commands/vault.rs"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Review-Notizen geschrieben und Phase 6 committet; Oberflächen-Code gegen die Abnahmekriterien geprüft.",
      "files": [],
      "detour": false,
      "stop": null
     },
     {
      "text": "Zusammengeklebte Glossarzeile getrennt und Commit ergänzt.",
      "files": [
       "docs/glossary.md"
      ],
      "detour": false,
      "stop": null
     },
     {
      "text": "Plan ins Archiv verschoben, Abschluss eingetragen und das Release v0.78.0 gebaut, committet, getaggt und gepusht.",
      "files": [
       "docs/archive/2026-11/2026-11-25_bibliothek-bearbeiten/README.md",
       "package.json",
       "src-tauri/tauri.conf.json",
       "src-tauri/Cargo.toml"
      ],
      "detour": false,
      "stop": null
     }
    ],
    "stops": [
     {
      "title": "Ctrl K fokussiert das Suchfeld",
      "kind": "flow",
      "look": "Prüfen, ob Ctrl K das Suchfeld auch bei offenem Bereich fokussiert und die Bitte danach wirklich gelöscht wird.",
      "ids": [
       "n1",
       "n2"
      ]
     },
     {
      "title": "Suchdialog und tote Helfer entfernt",
      "kind": "sec",
      "look": "Prüfen, ob `vault_get` ohne `vault_preview` auskommt und keine Aufrufer der entfernten Helfer übrig sind.",
      "ids": [
       "n3"
      ]
     },
     {
      "title": "Ctrl K bei offenem Dialog ungeprüft",
      "kind": "ui",
      "look": "Ctrl K bei offenem Archiv-Dialog in der App ansehen; bisher nur durch die Prüfkette belegt.",
      "ids": [
       "n4"
      ]
     }
    ],
    "explain": [
     {
      "id": "d1",
      "text": "Die Diffs archivieren den Plan „Bibliothek ansehen und bearbeiten“ (Release v0.78.0) und setzen STATE.md auf „kein aktiver Plan“. Dazu entfallen der alte Suchdialog samt Helfern, und Ctrl K fokussiert das Suchfeld über eine offene Bitte im Store statt über einen Zähler."
     }
    ],
    "explain_stops": [
     {
      "id": "d1",
      "group": "0"
     }
    ]
   },
   "checks": {
    "by": "#9 Umsetzung",
    "sources": [],
    "chain": null,
    "tests": null,
    "coverage": null,
    "mutation": null,
    "gaps": []
   },
   "entries": [
    {
     "number": 1,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Ctrl K ruft jetzt `openLibrary()` und `focusFilter()`, statt den Suchdialog zu öffnen. Der Zweig bleibt wie bisher an „Ordner gesetzt und Schalter an“ gebunden, wie der Knopf in der Seitenleiste.",
     "caption": null,
     "mermaid": null,
     "path": "src/app/App.tsx",
     "line_from": 255,
     "line_to": 271,
     "anchor_text": "  }, [openNewSession]);\n\n  useEffect(() => {\n    if (!hasVault) {\n      return undefined;\n    }\n    function handleKeyDown(event: KeyboardEvent): void {\n      if (event.ctrlKey && !event.shiftKey && !event.altKey && event.key.toLowerCase() === 'k') {\n        event.preventDefault();\n        openLibrary();\n        useLibraryStore.getState().focusFilter();\n      }\n    }\n    window.addEventListener('keydown', handleKeyDown);\n    return (): void => {\n      window.removeEventListener('keydown', handleKeyDown);\n    };"
    },
    {
     "number": 2,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Der vorbereitete Zähler `focusFilterTick` blieb nach dem ersten Ctrl K größer 0: jedes spätere Öffnen der Bibliothek per Knopf hätte beim Einhängen des Suchfelds erneut den Fokus gezogen. Jetzt ist es eine offene Bitte, die das Feld erfüllt (`focus` + `select`) und dann löscht.",
     "caption": null,
     "mermaid": null,
     "path": "src/features/vault/LibraryToolbar.tsx",
     "line_from": 48,
     "line_to": 58,
     "anchor_text": "  const isFilterFocusPending: boolean = useLibraryStore((state) => state.isFilterFocusPending);\n  const clearFilterFocus = useLibraryStore((state) => state.clearFilterFocus);\n\n  useEffect(() => {\n    if (isFilterFocusPending) {\n      inputRef.current?.focus();\n      inputRef.current?.select();\n      clearFilterFocus();\n    }\n  }, [isFilterFocusPending, clearFilterFocus]);\n"
    },
    {
     "number": 3,
     "tool": "note",
     "note_kind": "why",
     "resolves": null,
     "text": "Mit dem Dialog fallen sieben Dateien (samt `useVaultSearch.ts`, ohne Aufrufer), der Befehl `vault_preview` mit `image_data_url` (`vault_get` nutzt eigenen Code) und die nur vom Dialog genutzten Helfer in `vaultGroups.ts` und `VaultIcons.tsx`. Die Bindings ändern sich nicht.",
     "caption": null,
     "mermaid": null,
     "path": "src-tauri/src/lib.rs",
     "line_from": 321,
     "line_to": 323,
     "anchor_text": "            commands::vault::vault_find,\n            commands::vault::vault_open,\n            commands::vault::vault_tree,"
    },
    {
     "number": 4,
     "tool": "note",
     "note_kind": "risk",
     "resolves": null,
     "text": "Belegt nur durch die Prüfkette, nicht in der App ausgeführt. Ist ein anderer Dialog offen (etwa das Archiv), wechselt Ctrl K die Ansicht dahinter, der Dialog bleibt offen; der alte Suchdialog legte sich darüber.",
     "caption": null,
     "mermaid": null,
     "path": "src/app/App.tsx",
     "line_from": 255,
     "line_to": 271,
     "anchor_text": "  }, [openNewSession]);\n\n  useEffect(() => {\n    if (!hasVault) {\n      return undefined;\n    }\n    function handleKeyDown(event: KeyboardEvent): void {\n      if (event.ctrlKey && !event.shiftKey && !event.altKey && event.key.toLowerCase() === 'k') {\n        event.preventDefault();\n        openLibrary();\n        useLibraryStore.getState().focusFilter();\n      }\n    }\n    window.addEventListener('keydown', handleKeyDown);\n    return (): void => {\n      window.removeEventListener('keydown', handleKeyDown);\n    };"
    }
   ]
  },
  {
   "key": "7",
   "title": "Abschluss",
   "tidy": null,
   "checks": null,
   "entries": []
  }
 ]
};
