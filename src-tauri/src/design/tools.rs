//! Werkzeuge des Design-Baukastens im MCP-Zugang (ADR 046, ADR 090): `design_create` legt einen
//! Entwurf aus Mustervorlage und Kopiersatz an, `design_sync` gleicht eine Projektkopie mit der
//! Bibliothek ab, `design_check` prüft einen Entwurf in der Prüf-Ansicht. Geschrieben wird nur in
//! Repositories des Vorhabens und in dessen Artefakte-Ordner (`paths`).
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tauri::AppHandle;

use super::candidates::{self, Operation, OperationCheck, Proposal};
use super::check::{self, Rules};
use super::copy;
use super::create::{self, CreateInput, Page};
use super::paths::{self, Roots};
use crate::background::scratchpad;
use crate::db::design_candidates::CandidateKind;
use crate::mcp_access::tools::{ToolCall, ToolResult, ToolSet, ToolSpec};
use crate::vault::tools::VaultTools;

const CREATE: &str = "design_create";
const SYNC: &str = "design_sync";
const CHECK: &str = "design_check";

const CREATE_DESCRIPTION: &str = "Legt einen Oberflächen-Entwurf aus dem Design-Baukasten der Bibliothek an: die Seite aus einer Mustervorlage (oder vorlage.html) und daneben _baukasten/ mit Stilen und Skripten. Der Zielordner muss neu oder leer sein. Ziel: artefakte/<name> (erscheint im Reiter „Artefakte“) oder <Repository>/<Ordner>.";
const SYNC_DESCRIPTION: &str = "Gleicht die Projektkopie des Design-Baukastens (<ziel>/baukasten/ und <ziel>/muster/<name>/) mit der Bibliothek ab. Mit nur_vergleich=true wird nichts geschrieben; es kommt je abweichender Datei eine Zeile oder „keine Abweichung“.";
const CHECK_DESCRIPTION: &str = "Prüft einen Entwurf in der Prüf-Ansicht des Verwalters: 17 Regeln je Breite und Thema (Vorgabe 390, 860, 1366, 1440 px; hell, dunkel). Ergebnis: je Befund eine Zeile „R<regel> <breiten> <themen> <selektor> — <satz>“, höchstens 40, dazu die Menge CSS und Skript. Mit bilder=true liegt je Breite und Thema ein PNG im Scratchpad der Session.";
const PROPOSE: &str = "design_propose";
const PROPOSE_DESCRIPTION: &str = "Legt einen Vorschlag für den Design-Baukasten der Bibliothek ab (schreibt nichts in die Bibliothek; der Benutzer übernimmt oder verwirft ihn dort). Schlage vor, statt lokal nachzubauen, wenn (1) beim Entwerfen oder Umsetzen einer Oberfläche ein allgemein brauchbares Bauteil fehlt oder nicht taugt, (2) eine Rückmeldung des Benutzers zu einer Oberfläche allgemein gilt — auch ein Kommentar an einem Entwurf im Reiter „Artefakte“ —, (3) ein freigegebener Entwurf einen neuen Bildschirmtyp zeigt, (4) design_sync eine Abweichung in einer Projektkopie meldet. Projektbezogenes gehört ins Projekt. Jede Operation ändert eine Datei unter _vault/design/ (neu, ersetzen mit genau einmal vorkommendem alt-Text, anhaengen); das Ergebnis nennt je Operation, ob sie zum heutigen Stand passt. Ablauf und Zielorte: vault_get _vault/design/README.md, Abschnitt „Rückfluss“.";
/// Steht in den Server-Anweisungen des MCP-Zugangs (`initialize`); dieselben vier Auslöser wie in
/// `PROPOSE_DESCRIPTION`.
const INSTRUCTIONS: &str = "Design-Baukasten: Schlage mit design_propose vor, statt lokal nachzubauen, wenn (1) beim Entwerfen oder Umsetzen einer Oberfläche ein allgemein brauchbares Bauteil fehlt oder nicht taugt, (2) eine Rückmeldung des Benutzers zu einer Oberfläche allgemein gilt — auch ein Kommentar an einem Entwurf im Reiter „Artefakte“ —, (3) ein freigegebener Entwurf einen neuen Bildschirmtyp zeigt, (4) design_sync eine Abweichung in einer Projektkopie meldet. Projektbezogenes gehört ins Projekt. Ablauf und Zielorte: vault_get _vault/design/README.md, Abschnitt „Rückfluss“.";
const NO_DIFFERENCE: &str = "keine Abweichung";

pub struct DesignTools;

impl ToolSet for DesignTools {
    fn prefix(&self) -> &'static str {
        "design_"
    }

    fn tools(&self) -> Vec<ToolSpec> {
        vec![
            ToolSpec {
                name: CREATE,
                description: CREATE_DESCRIPTION,
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "ziel": { "type": "string", "description": "Entwurfsordner: artefakte/<name> oder <Repository>/<Ordner>; darf nicht existieren oder muss leer sein." },
                        "muster": { "type": "string", "description": "Name einer Mustervorlage der Bibliothek (z. B. liste-detail) oder Repo-Pfad eines Musterordners; ohne Angabe vorlage.html." },
                        "theme": { "type": "string", "description": "Repo-Pfad einer theme.css; ohne Angabe bleibt sie leer." },
                        "projekt": { "type": "string", "description": "Repo-Pfad des Projekt-Bauteilordners (*.css und *.js darin kommen unter _baukasten/projekt/)." }
                    },
                    "required": ["ziel"],
                    "additionalProperties": false
                }),
            },
            ToolSpec {
                name: SYNC,
                description: SYNC_DESCRIPTION,
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "ziel": { "type": "string", "description": "Projekt-Designordner als <Repository>/<Pfad>, z. B. facepass/docs/_design." },
                        "nur_vergleich": { "type": "boolean", "description": "true: nur vergleichen, nichts schreiben." }
                    },
                    "required": ["ziel"],
                    "additionalProperties": false
                }),
            },
            ToolSpec {
                name: CHECK,
                description: CHECK_DESCRIPTION,
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "datei": { "type": "string", "description": "Entwurfsseite: artefakte/… oder <Repository>/…" },
                        "regeln": { "type": "string", "description": "Repo-Pfad einer pruefregeln.json (Breiten, Themen, Ausnahmen, Grenzen)." },
                        "adresse": { "type": "string", "description": "Anhang der Adresse, z. B. ?variante=leer." },
                        "bilder": { "type": "boolean", "description": "true: je Breite und Thema ein PNG im Scratchpad der Session." }
                    },
                    "required": ["datei"],
                    "additionalProperties": false
                }),
            },
            ToolSpec {
                name: PROPOSE,
                description: PROPOSE_DESCRIPTION,
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "art": { "type": "string", "enum": ["bauteil", "regel", "muster", "grundsatz"], "description": "Was der Vorschlag ändert." },
                        "titel": { "type": "string", "description": "Ein Satz, was sich ändert (höchstens 200 Zeichen)." },
                        "begruendung": { "type": "string", "description": "Warum; was gefehlt hat oder welche Rückmeldung dahintersteht." },
                        "operationen": {
                            "type": "array",
                            "description": "1 bis 30 Änderungen, zusammen höchstens 200 KB.",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "pfad": { "type": "string", "description": "Datei relativ zu _vault/design/, z. B. baukasten/kit/eingabe.css." },
                                    "art": { "type": "string", "enum": ["neu", "ersetzen", "anhaengen"] },
                                    "alt": { "type": "string", "description": "Nur bei ersetzen: Text, der genau einmal in der Datei steht." },
                                    "text": { "type": "string", "description": "Neuer Inhalt (neu), Ersatz für alt (ersetzen) oder Anhang." }
                                },
                                "required": ["pfad", "art", "text"],
                                "additionalProperties": false
                            }
                        },
                        "vorschau": { "type": "string", "description": "Seite relativ zu _vault/design/, die in der Vorschau geöffnet wird; Pflicht bei bauteil (Galerie-Seite der Gruppe) und muster (die Muster-Seite)." }
                    },
                    "required": ["art", "titel", "begruendung", "operationen"],
                    "additionalProperties": false
                }),
            },
        ]
    }

    fn call(&self, call: &ToolCall) -> ToolResult {
        let outcome: Result<String, String> = match call.name {
            CREATE => run_create(call),
            SYNC => run_sync(call),
            CHECK => run_check(call),
            PROPOSE => run_propose(call),
            other => Err(format!("Unbekanntes Werkzeug: {other}")),
        };
        match outcome {
            Ok(text) => ToolResult::Ok {
                text,
                structured: None,
            },
            Err(text) => ToolResult::Err(text),
        }
    }

    fn offered(&self, app: &AppHandle) -> bool {
        VaultTools.offered(app)
    }

    fn instructions(&self) -> Option<&'static str> {
        Some(INSTRUCTIONS)
    }

    fn unavailable_message(&self) -> &'static str {
        VaultTools.unavailable_message()
    }
}

// ---------------------------------------------------------------- Eingaben

fn text_arg(arguments: &Value, key: &str) -> Result<Option<String>, String> {
    match arguments.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.trim().is_empty() => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{key} muss ein Text sein.")),
    }
}

fn required_text(arguments: &Value, key: &str) -> Result<String, String> {
    text_arg(arguments, key)?.ok_or_else(|| format!("{key} fehlt."))
}

fn bool_arg(arguments: &Value, key: &str) -> Result<bool, String> {
    match arguments.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(_) => Err(format!("{key} muss true oder false sein.")),
    }
}

fn roots_of(call: &ToolCall) -> Result<Roots, String> {
    paths::roots(call.app, call.session_id)
}

// ------------------------------------------------------------- design_create

fn run_create(call: &ToolCall) -> Result<String, String> {
    let ziel = required_text(call.arguments, "ziel")?;
    let muster = text_arg(call.arguments, "muster")?;
    let theme = text_arg(call.arguments, "theme")?;
    let projekt = text_arg(call.arguments, "projekt")?;
    let roots = roots_of(call)?;
    let design_dir = paths::design_dir(call.app)?;

    let target = paths::resolve_target(&ziel, &roots)?.path;
    if target.is_file() {
        return Err(format!(
            "„{ziel}“ ist eine Datei; erwartet wird ein neuer oder leerer Ordner."
        ));
    }
    if target.is_dir()
        && fs::read_dir(&target)
            .map_err(|error| error.to_string())?
            .next()
            .is_some()
    {
        return Err(format!(
            "Der Ordner „{ziel}“ ist nicht leer; design_create überschreibt nichts. Anderen Namen wählen."
        ));
    }

    let page = load_page(&design_dir, &roots, muster.as_deref())?;
    let theme_file = theme
        .map(|path| existing_file(&roots, &path, "theme"))
        .transpose()?;
    let projekt_dir = projekt
        .map(|path| existing_dir(&roots, &path, "projekt"))
        .transpose()?;
    let page_name = page.name.clone();
    let created = create::run(CreateInput {
        design_dir: &design_dir,
        target: &target,
        page,
        theme: theme_file.as_deref(),
        projekt: projekt_dir.as_deref(),
    })?;
    let version = copy::version(&design_dir).unwrap_or_default();
    Ok(format!(
        "Entwurf angelegt in {ziel}: Seite {page_name}, Baukasten {version}, {} Dateien:\n{}",
        created.len(),
        created
            .iter()
            .map(|file| format!("- {file}"))
            .collect::<Vec<_>>()
            .join("\n")
    ))
}

/// Die Seite: ein Name unter `muster/` der Bibliothek, sonst der Repo-Pfad eines Musterordners.
fn load_page(design_dir: &Path, roots: &Roots, muster: Option<&str>) -> Result<Page, String> {
    let Some(muster) = muster else {
        return create::library_page(design_dir, None);
    };
    let is_name = !muster.contains('/') && !muster.contains('\\');
    if is_name && design_dir.join("muster").join(muster).is_dir() {
        return create::library_page(design_dir, Some(muster));
    }
    if is_name {
        return Err(format!(
            "Kein Muster „{muster}“ in der Bibliothek; vorhanden: {}.",
            library_muster_names(design_dir).join(", ")
        ));
    }
    let folder = existing_dir(roots, muster, "muster")?;
    let name = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or("Der Name des Musterordners fehlt.")?;
    create::folder_page(&folder, &name)
}

fn library_muster_names(design_dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(design_dir.join("muster"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn existing_file(roots: &Roots, input: &str, what: &str) -> Result<PathBuf, String> {
    let path = paths::resolve_target(input, roots)?.path;
    path.is_file()
        .then_some(path)
        .ok_or_else(|| format!("{what}: „{input}“ ist keine vorhandene Datei."))
}

fn existing_dir(roots: &Roots, input: &str, what: &str) -> Result<PathBuf, String> {
    let path = paths::resolve_target(input, roots)?.path;
    path.is_dir()
        .then_some(path)
        .ok_or_else(|| format!("{what}: „{input}“ ist kein vorhandener Ordner."))
}

// -------------------------------------------------------------- design_sync

fn run_sync(call: &ToolCall) -> Result<String, String> {
    let ziel = required_text(call.arguments, "ziel")?;
    let only_compare = bool_arg(call.arguments, "nur_vergleich")?;
    let roots = roots_of(call)?;
    let design_dir = paths::design_dir(call.app)?;
    let target = paths::resolve_target(&ziel, &roots)?.path;
    if target.exists() && !target.is_dir() {
        return Err(format!("„{ziel}“ ist kein Ordner."));
    }
    let version = copy::version(&design_dir)?;
    let report = copy::sync(&design_dir, &target, only_compare)?;
    if report.differing == 0 {
        return Ok(format!("{NO_DIFFERENCE} (Baukasten {version}, {ziel})."));
    }
    let head = if only_compare {
        format!(
            "{} Abweichungen gegen Baukasten {version} (nichts geschrieben):",
            report.differing
        )
    } else {
        format!(
            "Abgeglichen mit Baukasten {version}, {} Dateien betroffen:",
            report.differing
        )
    };
    let mut lines: Vec<String> = report
        .lines
        .iter()
        .take(60)
        .map(|line| format!("- {line}"))
        .collect();
    if report.lines.len() > 60 {
        lines.push(format!("- … und {} weitere", report.lines.len() - 60));
    }
    Ok(format!("{head}\n{}", lines.join("\n")))
}

// ------------------------------------------------------------- design_check

fn run_check(call: &ToolCall) -> Result<String, String> {
    let datei = required_text(call.arguments, "datei")?;
    let regeln = text_arg(call.arguments, "regeln")?;
    let adresse = text_arg(call.arguments, "adresse")?;
    let bilder = bool_arg(call.arguments, "bilder")?;
    let roots = roots_of(call)?;
    let design_dir = paths::design_dir(call.app)?;

    let target = paths::resolve_target(&datei, &roots)?;
    if !target.path.is_file() {
        return Err(format!("„{datei}“ ist keine vorhandene Datei."));
    }
    let query = clean_query(adresse.as_deref())?;
    let rules_text = match regeln {
        Some(path) => {
            let file = existing_file(&roots, &path, "regeln")?;
            Some(
                fs::read_to_string(&file)
                    .map_err(|error| format!("regeln nicht lesbar: {error}"))?,
            )
        }
        None => None,
    };
    let rules = Rules::parse(rules_text.as_deref())?;
    let script = fs::read_to_string(design_dir.join("baukasten/kit/pruefung.js"))
        .map_err(|error| format!("pruefung.js nicht lesbar: {error}"))?;

    let (folder, file) = page_folder(&target.root, &target.path)?;
    let stem = target.path.file_stem().map_or_else(
        || "entwurf".to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    );
    let images_dir = if bilder {
        Some(
            scratchpad::prepare(&roots.workspace, call.session_id)
                .map_err(|error| format!("Scratchpad nicht angelegt: {error}"))?,
        )
    } else {
        None
    };
    let outcome = check::run(
        call.app,
        &check::Page {
            folder: &folder,
            file: &file,
            query: &query,
            script: &script,
        },
        &rules,
        images_dir.as_deref(),
        &stem,
    )?;

    let mut out: Vec<String> = Vec::new();
    let total = outcome.lines.len();
    if total == 0 {
        out.push(format!(
            "Keine Befunde (Regeln {}, {} Breiten × {} Themen).",
            outcome.version,
            rules.widths.len(),
            rules.themes.len()
        ));
    } else {
        out.push(format!("{total} Befunde (Regeln {}):", outcome.version));
        out.extend(outcome.lines.iter().take(check::MAX_LINES).cloned());
        if total > check::MAX_LINES {
            out.push(format!("… und {} weitere", total - check::MAX_LINES));
        }
    }
    out.push(format!(
        "Menge: CSS {} Zeilen, Skript {} Zeilen",
        outcome.css, outcome.script
    ));
    out.extend(outcome.notes.iter().cloned());
    if !outcome.images.is_empty() {
        out.push("Bilder:".to_owned());
        out.extend(
            outcome
                .images
                .iter()
                .map(|image| format!("- {}", image.display())),
        );
    }
    Ok(out.join("\n"))
}

// ----------------------------------------------------------- design_propose

fn run_propose(call: &ToolCall) -> Result<String, String> {
    let kind_text = required_text(call.arguments, "art")?;
    let kind: CandidateKind =
        serde_json::from_value(Value::String(kind_text.clone())).map_err(|_| {
            format!("art „{kind_text}“ unbekannt; erlaubt: bauteil, regel, muster, grundsatz.")
        })?;
    let operations: Vec<Operation> = serde_json::from_value(
        call.arguments
            .get("operationen")
            .cloned()
            .ok_or("operationen fehlt.")?,
    )
    .map_err(|error: serde_json::Error| format!("operationen ungültig: {error}"))?;
    let proposal = Proposal {
        kind,
        title: required_text(call.arguments, "titel")?,
        reason: required_text(call.arguments, "begruendung")?,
        operations,
        preview: text_arg(call.arguments, "vorschau")?,
    };
    let count = proposal.operations.len();
    let proposed = candidates::propose(call.app, call.session_id, proposal)?;
    let fitting = proposed
        .checks
        .iter()
        .filter(|check: &&OperationCheck| check.ok)
        .count();
    let mut lines: Vec<String> = vec![format!(
        "Vorschlag {} gespeichert (offen); {fitting} von {count} Operationen passen zum heutigen Stand der Bibliothek.",
        proposed.id
    )];
    lines.extend(proposed.checks.iter().enumerate().map(
        |(index, check): (usize, &OperationCheck)| format!("{}. {}", index + 1, check.message),
    ));
    if fitting < count {
        lines.push(
            "Unpassende Operationen stehen so im Vorschlag; der Benutzer sieht sie und die Übernahme schreibt dann nichts. Mit einem neuen Vorschlag berichtigen."
                .to_owned(),
        );
    }
    Ok(lines.join("\n"))
}

/// Erlaubt Buchstaben, Ziffern und `_ - . = & %` im Anhang der Adresse; ein führendes `?` fällt weg.
fn clean_query(input: Option<&str>) -> Result<String, String> {
    let query = input.unwrap_or_default().trim().trim_start_matches('?');
    let allowed =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '=' | '&' | '%');
    if query.chars().all(allowed) {
        Ok(query.to_owned())
    } else {
        Err("adresse darf nur einen Anhang wie ?variante=leer enthalten (kein #, keine Leerzeichen).".to_owned())
    }
}

/// Ordner, in dem `_baukasten/` und weitere Verweise der Seite auflösen, und die Seite darin.
/// Verweise mit `../` rücken den Ordner so viele Ebenen nach oben, höchstens bis zur Wurzel.
fn page_folder(root: &Path, file: &Path) -> Result<(PathBuf, String), String> {
    let html = fs::read_to_string(file).unwrap_or_default();
    let mut folder = file
        .parent()
        .ok_or("Die Seite hat keinen Ordner.")?
        .to_path_buf();
    for _ in 0..parent_levels(&html) {
        match folder.parent() {
            Some(parent) if parent.starts_with(root) => folder = parent.to_path_buf(),
            _ => break,
        }
    }
    let relative = file
        .strip_prefix(&folder)
        .map_err(|_| "Die Seite liegt nicht im Entwurfsordner.".to_owned())?;
    let relative = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/");
    Ok((folder, relative))
}

/// Die längste Folge `../` hinter `"` oder `'` in der Seite, höchstens 6.
fn parent_levels(html: &str) -> usize {
    let mut most = 0;
    for quote in ['"', '\''] {
        for (index, _) in html.match_indices(quote) {
            let mut rest = &html[index + 1..];
            let mut count = 0;
            while let Some(next) = rest.strip_prefix("../") {
                count += 1;
                rest = next;
            }
            most = most.max(count);
        }
    }
    most.min(6)
}
