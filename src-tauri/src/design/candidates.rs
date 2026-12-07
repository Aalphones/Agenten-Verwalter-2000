//! Design-Vorschläge (ADR 091): der Agent legt mit `design_propose` Änderungen am Design-Baukasten
//! der Bibliothek als Vorschlag ab; geschrieben wird erst, wenn der Benutzer sie übernimmt. Die
//! Übernahme prüft alle Operationen, bevor sie eine Datei anfasst, hält den Stand davor fest und
//! lässt sich zurücknehmen, solange niemand die Dateien seitdem geändert hat.
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use ts_rs::TS;

use crate::db::Database;
use crate::db::design_candidates::{
    self as store, CandidateKind, CandidateRow, CandidateStatus, Decision, NewCandidate,
};
use crate::error::CommandError;
use crate::implementation::now_ms;
use crate::vault::{
    self, edit,
    library::VaultLayout,
    model::{LineEnding, VaultText, VaultWrite, VaultWriteOutcome},
    resolve::sentence,
};

/// Ereignis an die Oberfläche, wenn sich Vorschläge ändern.
pub const CHANGED_EVENT: &str = "design://candidates";

const MAX_OPERATIONS: usize = 30;
const MAX_TOTAL_BYTES: usize = 200 * 1024;
const MAX_TITLE_CHARS: usize = 200;
const INDEX_TIMEOUT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(50);
/// Berührt eine Operation einen dieser Ordner, ist `INDEX.md` danach neu zu erzeugen.
const INDEX_TRIGGERS: [&str; 2] = ["baukasten/kit/", "baukasten/galerie/"];
const FITS: &str = "passt";

/// Übernahme und Rücknahme laufen nacheinander: beide lesen und schreiben dieselben Dateien.
static DECIDING: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum OperationKind {
    Neu,
    Ersetzen,
    Anhaengen,
}

/// Eine Änderung an einer Datei der Bibliothek; `pfad` ist relativ zu `_vault/design/`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Operation {
    pub pfad: String,
    pub art: OperationKind,
    /// Nur bei `ersetzen`: der Text, der genau einmal in der Datei stehen muss.
    #[serde(default)]
    pub alt: Option<String>,
    pub text: String,
}

/// Ergebnis der Prüfung einer Operation gegen den heutigen Stand der Bibliothek.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OperationCheck {
    pub ok: bool,
    pub message: String,
}

/// Ein Vorschlag, wie ihn die Oberfläche sieht; `checks` ist nur bei offenen gefüllt.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DesignCandidate {
    #[ts(type = "number")]
    pub id: i64,
    pub project_id: String,
    pub session_id: String,
    pub created_at: f64,
    pub kind: CandidateKind,
    pub title: String,
    pub reason: String,
    pub operations: Vec<Operation>,
    pub preview_path: Option<String>,
    pub status: CandidateStatus,
    pub result_text: Option<String>,
    pub decided_at: Option<f64>,
    pub checks: Vec<OperationCheck>,
}

/// Eingaben von `design_propose`, schon als Werte.
pub struct Proposal {
    pub kind: CandidateKind,
    pub title: String,
    pub reason: String,
    pub operations: Vec<Operation>,
    pub preview: Option<String>,
}

/// Was `design_propose` zurückgibt.
pub struct Proposed {
    pub id: i64,
    pub checks: Vec<OperationCheck>,
}

/// Stand einer Datei vor der Übernahme, dazu der Hash danach: damit prüft die Rücknahme, ob
/// jemand sie seitdem angefasst hat.
#[derive(Debug, Serialize, Deserialize)]
struct Snapshot {
    path: String,
    before: Option<Original>,
    after_hash: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Original {
    text: String,
    line_ending: LineEnding,
    bom: bool,
}

// -------------------------------------------------------------- Bibliothek

/// Der Ordner der Bibliothek, in dem `design/` liegt, und wie er heißt.
pub struct Library {
    root: PathBuf,
    layout: VaultLayout,
    /// `_vault/design` oder bei einem reinen Vault `design`; Pfade der Operationen hängen daran.
    prefix: &'static str,
}

impl Library {
    fn open(app: &AppHandle) -> Result<Library, String> {
        let status = vault::status(app);
        let (Some(dir), Some(layout)) = (status.dir, status.layout) else {
            return Err(
                "Keine Bibliothek eingerichtet (Einstellungen → Skills & Umgebung → Bibliothek)."
                    .to_owned(),
            );
        };
        Library::at(PathBuf::from(dir), layout)
    }

    /// Die Bibliothek im Ordner `root` mit dem Aufbau `layout`.
    pub fn at(root: PathBuf, layout: VaultLayout) -> Result<Library, String> {
        let prefix = if root.join("_vault").join("design").is_dir() {
            "_vault/design"
        } else if root.join("design").is_dir() {
            "design"
        } else {
            return Err("Die Bibliothek hat keinen Ordner design.".to_owned());
        };
        Ok(Library {
            root,
            layout,
            prefix,
        })
    }

    /// Pfad relativ zur Bibliothek für einen Pfad relativ zu `design/`.
    pub fn full_path(&self, design_path: &str) -> String {
        format!("{}/{design_path}", self.prefix)
    }

    fn design_dir(&self) -> PathBuf {
        self.root.join(self.prefix)
    }
}

/// Eine Datei, die eine Operation berührt: Stand auf der Platte und Stand nach den Operationen.
struct Touched {
    /// Relativ zur Bibliothek.
    path: String,
    original: Option<VaultText>,
    current: Option<String>,
}

/// Wendet Operationen im Speicher an, ohne etwas zu schreiben. Mehrere Operationen auf dieselbe
/// Datei bauen aufeinander auf.
struct Simulation<'a> {
    library: &'a Library,
    files: Vec<Touched>,
}

impl<'a> Simulation<'a> {
    fn new(library: &'a Library) -> Simulation<'a> {
        Simulation {
            library,
            files: Vec::new(),
        }
    }

    /// Prüft alle Operationen der Reihe nach; eine unpassende ändert nichts am Stand.
    fn run(
        library: &'a Library,
        operations: &[Operation],
    ) -> (Simulation<'a>, Vec<OperationCheck>) {
        let mut simulation = Simulation::new(library);
        let checks = operations
            .iter()
            .map(|operation: &Operation| match simulation.apply(operation) {
                Ok(()) => OperationCheck {
                    ok: true,
                    message: FITS.to_owned(),
                },
                Err(message) => OperationCheck { ok: false, message },
            })
            .collect();
        (simulation, checks)
    }

    fn apply(&mut self, operation: &Operation) -> Result<(), String> {
        let index = self.touch(&operation.pfad)?;
        let file = &mut self.files[index];
        match operation.art {
            OperationKind::Neu => {
                if file.current.is_some() {
                    return Err(format!("{}: Die Datei gibt es schon.", operation.pfad));
                }
                file.current = Some(operation.text.replace("\r\n", "\n"));
            }
            OperationKind::Ersetzen => {
                let current = file
                    .current
                    .as_deref()
                    .ok_or_else(|| format!("{}: Die Datei fehlt.", operation.pfad))?;
                let old = operation
                    .alt
                    .as_deref()
                    .map(|text: &str| text.replace("\r\n", "\n"))
                    .filter(|text: &String| !text.is_empty())
                    .ok_or_else(|| format!("{}: alt fehlt für ersetzen.", operation.pfad))?;
                match current.matches(old.as_str()).count() {
                    1 => {
                        file.current = Some(current.replacen(
                            old.as_str(),
                            &operation.text.replace("\r\n", "\n"),
                            1,
                        ));
                    }
                    0 => {
                        return Err(format!(
                            "{}: Der alt-Text steht nicht in der Datei.",
                            operation.pfad
                        ));
                    }
                    count => {
                        return Err(format!(
                            "{}: Der alt-Text steht {count}-mal in der Datei, muss aber genau einmal stehen.",
                            operation.pfad
                        ));
                    }
                }
            }
            OperationKind::Anhaengen => {
                let current = file
                    .current
                    .as_mut()
                    .ok_or_else(|| format!("{}: Die Datei fehlt.", operation.pfad))?;
                current.push_str(&operation.text.replace("\r\n", "\n"));
            }
        }
        Ok(())
    }

    /// Der Eintrag der Datei; beim ersten Zugriff aus dem Stand der Platte.
    fn touch(&mut self, design_path: &str) -> Result<usize, String> {
        let path = self.library.full_path(design_path);
        if let Some(index) = self
            .files
            .iter()
            .position(|file: &Touched| file.path == path)
        {
            return Ok(index);
        }
        let target = edit::path_allowed(&self.library.root, self.library.layout, &path)
            .map_err(|message: String| format!("{design_path}: {message}"))?;
        if !edit::is_editable(&path) {
            return Err(format!(
                "{design_path}: Dateien dieser Art bearbeitet der Verwalter nicht."
            ));
        }
        let original = if target.exists() {
            if !target.is_file() {
                return Err(format!("{design_path}: Das ist ein Ordner."));
            }
            let text = edit::read_text(&self.library.root, self.library.layout, &path)
                .map_err(|error: CommandError| format!("{design_path}: {}", sentence(error)))?;
            Some(text)
        } else {
            None
        };
        let current = original.as_ref().map(|text: &VaultText| text.text.clone());
        self.files.push(Touched {
            path,
            original,
            current,
        });
        Ok(self.files.len() - 1)
    }

    fn file(&self, path: &str) -> Option<&Touched> {
        self.files.iter().find(|file: &&Touched| file.path == path)
    }
}

// ---------------------------------------------------------------- Vorschlag

/// Speichert den Vorschlag (auch mit unpassenden Operationen: der Benutzer sieht sie) und prüft
/// ihn gegen den heutigen Stand.
pub fn propose(app: &AppHandle, session_id: &str, proposal: Proposal) -> Result<Proposed, String> {
    validate(&proposal)?;
    let library = Library::open(app)?;
    let (simulation, checks) = Simulation::run(&library, &proposal.operations);
    if let Some(preview) = &proposal.preview {
        check_preview(&library, &simulation, preview)?;
    } else if matches!(
        proposal.kind,
        CandidateKind::Bauteil | CandidateKind::Muster
    ) {
        return Err(
            "vorschau fehlt: bei bauteil die Galerie-Seite der Gruppe, bei muster die Muster-Seite."
                .to_owned(),
        );
    }
    let database = database(app).map_err(sentence)?;
    let operations_json = serde_json::to_string(&proposal.operations)
        .map_err(|error: serde_json::Error| error.to_string())?;
    let id = database
        .with(|connection| {
            let project_id = store::project_of_session(connection, session_id)?
                .ok_or_else(|| CommandError::SessionNotFound(session_id.to_owned()))?;
            store::insert(
                connection,
                &NewCandidate {
                    project_id,
                    session_id: session_id.to_owned(),
                    created_at: now_ms(),
                    kind: proposal.kind,
                    title: proposal.title.clone(),
                    reason: proposal.reason.clone(),
                    operations_json,
                    preview_path: proposal.preview.clone(),
                },
            )
        })
        .map_err(sentence)?;
    announce(app);
    Ok(Proposed { id, checks })
}

fn validate(proposal: &Proposal) -> Result<(), String> {
    if proposal.title.trim().is_empty() || proposal.title.chars().count() > MAX_TITLE_CHARS {
        return Err(format!(
            "titel muss ein Satz mit höchstens {MAX_TITLE_CHARS} Zeichen sein."
        ));
    }
    if proposal.reason.trim().is_empty() {
        return Err("begruendung fehlt.".to_owned());
    }
    if proposal.operations.is_empty() || proposal.operations.len() > MAX_OPERATIONS {
        return Err(format!(
            "operationen: 1 bis {MAX_OPERATIONS} Einträge erlaubt, gegeben {}.",
            proposal.operations.len()
        ));
    }
    let total: usize = proposal
        .operations
        .iter()
        .map(|operation: &Operation| {
            operation.text.len() + operation.alt.as_ref().map_or(0, String::len)
        })
        .sum();
    if total > MAX_TOTAL_BYTES {
        return Err(format!(
            "operationen zusammen {} KB; erlaubt sind höchstens {} KB.",
            total / 1024,
            MAX_TOTAL_BYTES / 1024
        ));
    }
    Ok(())
}

/// Die Vorschau muss eine Datei sein, die es in der Bibliothek gibt oder die der Vorschlag anlegt.
fn check_preview(
    library: &Library,
    simulation: &Simulation<'_>,
    preview: &str,
) -> Result<(), String> {
    let path = library.full_path(preview);
    edit::path_allowed(&library.root, library.layout, &path)
        .map_err(|message: String| format!("vorschau: {message}"))?;
    let is_created = simulation
        .file(&path)
        .is_some_and(|file: &Touched| file.current.is_some());
    let exists = library.root.join(&path).is_file();
    if is_created || exists {
        return Ok(());
    }
    Err(format!(
        "vorschau: „{preview}“ gibt es weder in der Bibliothek noch legt der Vorschlag sie an."
    ))
}

// ------------------------------------------------------------------ Ansicht

pub fn list(
    app: &AppHandle,
    status: Option<CandidateStatus>,
) -> Result<Vec<DesignCandidate>, CommandError> {
    let rows = database(app)?.with(|connection| store::list(connection, status))?;
    rows.into_iter()
        .map(|row: CandidateRow| view(app, row, false))
        .collect()
}

pub fn get(app: &AppHandle, id: i64) -> Result<DesignCandidate, CommandError> {
    let row = load(app, id)?;
    view(app, row, true)
}

fn load(app: &AppHandle, id: i64) -> Result<CandidateRow, CommandError> {
    database(app)?
        .with(|connection| store::get(connection, id))?
        .ok_or_else(|| CommandError::Internal(format!("Vorschlag {id} gibt es nicht.")))
}

fn view(
    app: &AppHandle,
    row: CandidateRow,
    with_checks: bool,
) -> Result<DesignCandidate, CommandError> {
    let operations: Vec<Operation> = parse_operations(&row.operations_json)?;
    let checks = if with_checks && row.status == CandidateStatus::Offen {
        match Library::open(app) {
            Ok(library) => Simulation::run(&library, &operations).1,
            Err(message) => operations
                .iter()
                .map(|_| OperationCheck {
                    ok: false,
                    message: message.clone(),
                })
                .collect(),
        }
    } else {
        Vec::new()
    };
    Ok(DesignCandidate {
        id: row.id,
        project_id: row.project_id,
        session_id: row.session_id,
        created_at: row.created_at,
        kind: row.kind,
        title: row.title,
        reason: row.reason,
        operations,
        preview_path: row.preview_path,
        status: row.status,
        result_text: row.result_text,
        decided_at: row.decided_at,
        checks,
    })
}

fn parse_operations(json: &str) -> Result<Vec<Operation>, CommandError> {
    serde_json::from_str(json)
        .map_err(|error: serde_json::Error| CommandError::Database(error.to_string()))
}

/// Pfad der Vorschau relativ zur Bibliothek, für die Adresse im Artefakt-Server.
pub fn preview_library_path(app: &AppHandle, id: i64) -> Result<String, CommandError> {
    let row = load(app, id)?;
    let preview = row
        .preview_path
        .ok_or_else(|| CommandError::Internal("Dieser Vorschlag hat keine Vorschau.".to_owned()))?;
    let library = Library::open(app).map_err(CommandError::Internal)?;
    Ok(library.full_path(&preview))
}

/// Der Inhalt von `library_path` (relativ zur Bibliothek) mit den Operationen eines offenen
/// Vorschlags; `None`, wenn der Vorschlag die Datei nicht berührt, nicht offen oder unbekannt ist.
pub fn preview_text(app: &AppHandle, id: i64, library_path: &str) -> Option<String> {
    let row = load(app, id).ok()?;
    if row.status != CandidateStatus::Offen {
        return None;
    }
    let operations = parse_operations(&row.operations_json).ok()?;
    let library = Library::open(app).ok()?;
    let (simulation, _) = Simulation::run(&library, &operations);
    simulation.file(library_path)?.current.clone()
}

// ------------------------------------------------- Übernahme und Rücknahme

/// Übernimmt einen offenen Vorschlag in die Bibliothek.
pub fn apply(app: &AppHandle, id: i64) -> Result<DesignCandidate, CommandError> {
    let _deciding = DECIDING.lock().unwrap_or_else(PoisonError::into_inner);
    let row = load(app, id)?;
    require_status(&row, CandidateStatus::Offen, "offen")?;
    let operations = parse_operations(&row.operations_json)?;
    let library = Library::open(app).map_err(CommandError::Internal)?;
    let applied = match write_operations(&library, &operations) {
        Ok(applied) => applied,
        Err(message) => {
            remember_failure(app, id, &message)?;
            return Err(CommandError::Internal(message));
        }
    };
    decide(
        app,
        id,
        &Decision {
            status: CandidateStatus::Uebernommen,
            before_json: Some(&applied.before_json),
            result_text: Some(&applied.summary),
            decided_at: Some(now_ms()),
        },
    )?;
    vault::spawn_scan(app);
    get(app, id)
}

/// Was die Übernahme geschrieben hat.
pub struct Applied {
    /// Stand jeder berührten Datei vor der Übernahme; die Rücknahme liest ihn.
    pub before_json: String,
    /// Ein Satz fürs Ergebnis, auch zum `INDEX.md`.
    pub summary: String,
}

/// Prüft alle Operationen gegen den Stand der Bibliothek, schreibt erst dann und erzeugt danach
/// bei Bedarf `INDEX.md` neu. Eine unpassende Operation oder ein Fehler beim Schreiben lässt die
/// Bibliothek unverändert.
pub fn write_operations(library: &Library, operations: &[Operation]) -> Result<Applied, String> {
    let (simulation, checks) = Simulation::run(library, operations);
    let problems: Vec<String> = checks
        .iter()
        .filter(|check: &&OperationCheck| !check.ok)
        .map(|check: &OperationCheck| format!("- {}", check.message))
        .collect();
    if !problems.is_empty() {
        return Err(format!(
            "Nicht übernommen, nichts geschrieben:\n{}",
            problems.join("\n")
        ));
    }
    let snapshots = write_all(library, &simulation)?;
    let mut summary = format!("{} Dateien geschrieben.", snapshots.len());
    if touches_index_folders(&snapshots) {
        summary.push(' ');
        summary.push_str(&rebuild_index(library));
    }
    let before_json =
        serde_json::to_string(&snapshots).map_err(|error: serde_json::Error| error.to_string())?;
    Ok(Applied {
        before_json,
        summary,
    })
}

/// Verwirft einen offenen Vorschlag.
pub fn reject(app: &AppHandle, id: i64) -> Result<DesignCandidate, CommandError> {
    let _deciding = DECIDING.lock().unwrap_or_else(PoisonError::into_inner);
    let row = load(app, id)?;
    require_status(&row, CandidateStatus::Offen, "offen")?;
    decide(
        app,
        id,
        &Decision {
            status: CandidateStatus::Verworfen,
            before_json: None,
            result_text: None,
            decided_at: Some(now_ms()),
        },
    )?;
    get(app, id)
}

/// Stellt die Dateien vor der Übernahme wieder her — nur wenn keine seitdem geändert wurde.
pub fn revert(app: &AppHandle, id: i64) -> Result<DesignCandidate, CommandError> {
    let _deciding = DECIDING.lock().unwrap_or_else(PoisonError::into_inner);
    let row = load(app, id)?;
    require_status(&row, CandidateStatus::Uebernommen, "übernommen")?;
    let library = Library::open(app).map_err(CommandError::Internal)?;
    let before_json = row
        .before_json
        .as_deref()
        .ok_or_else(|| CommandError::Internal("Der Stand vor der Übernahme fehlt.".to_owned()))?;
    let summary = restore_files(&library, before_json).map_err(CommandError::Internal)?;
    decide(
        app,
        id,
        &Decision {
            status: CandidateStatus::Zurueckgenommen,
            before_json: None,
            result_text: Some(&summary),
            decided_at: Some(now_ms()),
        },
    )?;
    vault::spawn_scan(app);
    get(app, id)
}

/// Stellt den Stand vor der Übernahme her (`Applied::before_json`) und erzeugt bei Bedarf
/// `INDEX.md` neu. Hat jemand eine der Dateien seitdem geändert, passiert nichts und die Dateien
/// stehen in der Meldung.
pub fn restore_files(library: &Library, before_json: &str) -> Result<String, String> {
    let snapshots: Vec<Snapshot> = serde_json::from_str(before_json)
        .map_err(|error: serde_json::Error| format!("Stand vor der Übernahme unlesbar: {error}"))?;
    let changed: Vec<&str> = snapshots
        .iter()
        .filter(|snapshot: &&Snapshot| !is_unchanged(library, snapshot))
        .map(|snapshot: &Snapshot| snapshot.path.as_str())
        .collect();
    if !changed.is_empty() {
        return Err(format!(
            "Rücknahme nicht möglich: Diese Dateien wurden seit der Übernahme geändert oder fehlen:\n{}",
            changed
                .iter()
                .map(|path: &&str| format!("- {path}"))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    let problems = restore(library, &snapshots);
    if !problems.is_empty() {
        return Err(format!("Rücknahme unvollständig:\n{}", problems.join("\n")));
    }
    let mut summary = format!("{} Dateien zurückgesetzt.", snapshots.len());
    if touches_index_folders(&snapshots) {
        summary.push(' ');
        summary.push_str(&rebuild_index(library));
    }
    Ok(summary)
}

/// Ob eine der Dateien in `baukasten/kit/` oder `baukasten/galerie/` liegt.
fn touches_index_folders(snapshots: &[Snapshot]) -> bool {
    snapshots.iter().any(|snapshot: &Snapshot| {
        INDEX_TRIGGERS
            .iter()
            .any(|trigger: &&str| snapshot.path.contains(&format!("/{trigger}")))
    })
}

fn require_status(
    row: &CandidateRow,
    wanted: CandidateStatus,
    name: &str,
) -> Result<(), CommandError> {
    if row.status == wanted {
        return Ok(());
    }
    Err(CommandError::Internal(format!(
        "Der Vorschlag {} ist nicht {name}.",
        row.id
    )))
}

/// Ein gescheiterter Versuch hält den Grund fest; der Vorschlag bleibt offen.
fn remember_failure(app: &AppHandle, id: i64, message: &str) -> Result<(), CommandError> {
    decide(
        app,
        id,
        &Decision {
            status: CandidateStatus::Offen,
            before_json: None,
            result_text: Some(message),
            decided_at: None,
        },
    )
}

fn decide(app: &AppHandle, id: i64, decision: &Decision<'_>) -> Result<(), CommandError> {
    database(app)?.with(|connection| store::set_status(connection, id, decision))?;
    announce(app);
    Ok(())
}

/// Schreibt jede geänderte Datei, eine nach der anderen. Scheitert eine, kommt das schon
/// Geschriebene zurück und der Grund geht als Text hinaus.
fn write_all(library: &Library, simulation: &Simulation<'_>) -> Result<Vec<Snapshot>, String> {
    let mut written: Vec<Snapshot> = Vec::new();
    for file in &simulation.files {
        let Some(text) = &file.current else {
            continue;
        };
        if file
            .original
            .as_ref()
            .map(|original: &VaultText| &original.text)
            == Some(text)
        {
            continue;
        }
        match write_file(library, file, text) {
            Ok(snapshot) => written.push(snapshot),
            Err(message) => {
                let problems = restore(library, &written);
                let mut full = format!("{}: {message}", file.path);
                if !problems.is_empty() {
                    full.push_str(&format!(
                        "\nZurücksetzen unvollständig:\n{}",
                        problems.join("\n")
                    ));
                } else if !written.is_empty() {
                    full.push_str(&format!(
                        "\nBereits geschriebene Dateien ({}) sind zurückgesetzt.",
                        written.len()
                    ));
                }
                return Err(full);
            }
        }
    }
    Ok(written)
}

fn write_file(library: &Library, file: &Touched, text: &str) -> Result<Snapshot, String> {
    if file.original.is_none() {
        let target = edit::path_allowed(&library.root, library.layout, &file.path)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|error: std::io::Error| format!("Ordner nicht angelegt: {error}"))?;
        }
    }
    let request = VaultWrite {
        path: file.path.clone(),
        text: text.to_owned(),
        expected_hash: file
            .original
            .as_ref()
            .map(|original: &VaultText| original.hash.clone()),
        force: false,
        line_ending: file
            .original
            .as_ref()
            .map_or(LineEnding::Lf, |original: &VaultText| original.line_ending),
        bom: file
            .original
            .as_ref()
            .is_some_and(|original: &VaultText| original.bom),
    };
    match edit::write_text(&library.root, library.layout, &request).map_err(sentence)? {
        VaultWriteOutcome::Saved { hash, .. } => Ok(Snapshot {
            path: file.path.clone(),
            before: file.original.as_ref().map(|original: &VaultText| Original {
                text: original.text.clone(),
                line_ending: original.line_ending,
                bom: original.bom,
            }),
            after_hash: hash,
        }),
        VaultWriteOutcome::Exists => Err("Die Datei gibt es inzwischen schon.".to_owned()),
        VaultWriteOutcome::Changed { .. } => Err("Die Datei wurde inzwischen geändert.".to_owned()),
    }
}

fn is_unchanged(library: &Library, snapshot: &Snapshot) -> bool {
    edit::read_text(&library.root, library.layout, &snapshot.path)
        .is_ok_and(|text: VaultText| text.hash == snapshot.after_hash)
}

/// Stellt die Dateien vor der Übernahme her, die letzte zuerst; gibt je Fehler eine Zeile zurück.
fn restore(library: &Library, snapshots: &[Snapshot]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    for snapshot in snapshots.iter().rev() {
        let outcome = match &snapshot.before {
            Some(original) => rewrite(library, snapshot, original),
            None => remove(library, &snapshot.path),
        };
        if let Err(message) = outcome {
            problems.push(format!("- {}: {message}", snapshot.path));
        }
    }
    problems
}

fn rewrite(library: &Library, snapshot: &Snapshot, original: &Original) -> Result<(), String> {
    let request = VaultWrite {
        path: snapshot.path.clone(),
        text: original.text.clone(),
        expected_hash: Some(snapshot.after_hash.clone()),
        force: false,
        line_ending: original.line_ending,
        bom: original.bom,
    };
    match edit::write_text(&library.root, library.layout, &request).map_err(sentence)? {
        VaultWriteOutcome::Saved { .. } => Ok(()),
        VaultWriteOutcome::Exists | VaultWriteOutcome::Changed { .. } => {
            Err("Die Datei wurde inzwischen geändert.".to_owned())
        }
    }
}

/// Löscht eine Datei, die die Übernahme angelegt hat, und die Ordner, die dadurch leer werden
/// (nie `design/` selbst).
fn remove(library: &Library, path: &str) -> Result<(), String> {
    let target = edit::path_allowed(&library.root, library.layout, path)?;
    fs::remove_file(&target)
        .map_err(|error: std::io::Error| format!("Datei nicht gelöscht: {error}"))?;
    let stop = library.design_dir();
    let mut folder: Option<&Path> = target.parent();
    while let Some(current) = folder {
        if current == stop || !current.starts_with(&stop) || fs::remove_dir(current).is_err() {
            break;
        }
        folder = current.parent();
    }
    Ok(())
}

// ----------------------------------------------------------------- Index

/// Lässt `werkzeuge/index.py` laufen und sagt in einem Satz, wie es ausging; ein Fehler dabei macht
/// die Übernahme nicht rückgängig.
fn rebuild_index(library: &Library) -> String {
    let design_dir = library.design_dir();
    let script = design_dir.join("werkzeuge").join("index.py");
    if !script.is_file() {
        return "INDEX.md nicht neu erzeugt: werkzeuge/index.py fehlt.".to_owned();
    }
    let mut command = Command::new("python");
    command
        .arg(&script)
        .current_dir(&design_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::processes::hide_console(&mut command);
    let manual = format!("von Hand: python {}", script.display());
    match run_with_timeout(command, INDEX_TIMEOUT) {
        Ok((true, _)) => "INDEX.md neu erzeugt.".to_owned(),
        Ok((false, output)) => format!(
            "INDEX.md nicht neu erzeugt: index.py endete mit Fehler ({}); {manual}",
            last_line(&output)
        ),
        Err(message) => format!("INDEX.md nicht neu erzeugt: {message}; {manual}"),
    }
}

/// Startet den Prozess und wartet höchstens `timeout`; `Ok((erfolgreich, Ausgabe))`.
fn run_with_timeout(mut command: Command, timeout: Duration) -> Result<(bool, String), String> {
    let mut child = command
        .spawn()
        .map_err(|error: std::io::Error| format!("Python nicht gestartet ({error})"))?;
    let readers: Vec<thread::JoinHandle<String>> = [
        child.stdout.take().map(spawn_reader),
        child.stderr.take().map(spawn_reader),
    ]
    .into_iter()
    .flatten()
    .collect();
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() >= deadline => break None,
            Ok(None) => thread::sleep(POLL),
            Err(error) => return Err(format!("Python nicht abgefragt ({error})")),
        }
    };
    let Some(status) = status else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!(
            "index.py brauchte länger als {} s",
            timeout.as_secs()
        ));
    };
    let output: String = readers
        .into_iter()
        .map(|reader: thread::JoinHandle<String>| reader.join().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    Ok((status.success(), output))
}

fn spawn_reader<R: Read + Send + 'static>(mut pipe: R) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

fn last_line(output: &str) -> String {
    let line = output
        .lines()
        .rev()
        .find(|line: &&str| !line.trim().is_empty())
        .unwrap_or("keine Ausgabe");
    line.chars().take(200).collect()
}

// ----------------------------------------------------------------- Zugriff

fn database(app: &AppHandle) -> Result<std::sync::Arc<Database>, CommandError> {
    app.try_state::<std::sync::Arc<Database>>()
        .map(|state| state.inner().clone())
        .ok_or_else(|| CommandError::Internal("Datenbank nicht bereit.".to_owned()))
}

/// Sagt der Oberfläche, dass sich Vorschläge geändert haben.
fn announce(app: &AppHandle) {
    if let Err(error) = app.emit(CHANGED_EVENT, ()) {
        eprintln!("Ereignis {CHANGED_EVENT} nicht gesendet: {error}");
    }
}
