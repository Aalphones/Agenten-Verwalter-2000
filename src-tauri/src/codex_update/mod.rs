//! Version von Codex: der Verwalter startet `codex.exe` aus der VS-Code-Erweiterung `openai.chatgpt`.
//! Die jüngste stabile Version kommt aus dem VS-Code-Marketplace, aktualisiert wird über
//! `code --install-extension` (VS Code legt die neue Version neben die alte, die laufende
//! `codex.exe` bleibt dabei ungestört).
pub mod model;

use std::cmp::Ordering;
use std::env;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::agents::codex::{extension_version_of, find_codex};
use crate::cli_update::model::CliUpdateOutcome;
use crate::cli_update::{UPDATE_TIMEOUT, compare_versions, run_program, tail};
use crate::codex::models::CodexService;
use model::CodexVersionStatus;

pub const CODEX_UPDATE_CHANGED_EVENT: &str = "codex-update://changed";
const QUERY_URL: &str = "https://marketplace.visualstudio.com/_apis/public/gallery/extensionquery";
const EXTENSION_ID: &str = "openai.chatgpt";
const PLATFORM: &str = "win32-x64";
const PRE_RELEASE_KEY: &str = "Microsoft.VisualStudio.Code.PreRelease";
/// Die Antwort mit allen Versionen ist rund 3 MB groß und braucht einige Sekunden.
const LATEST_TIMEOUT: Duration = Duration::from_secs(25);
const NOT_FROM_EXTENSION: &str =
    "Codex stammt nicht aus der VS-Code-Erweiterung; der Verwalter kann es nicht aktualisieren.";
const NO_CODE_CLI: &str = "Die Kommandozeile von VS Code (code) wurde nicht gefunden; der Verwalter kann Codex nicht aktualisieren.";

/// Liest die Versionen und stößt die Aktualisierung an; installiert wird von VS Code.
pub struct CodexUpdateService {
    state: Mutex<UpdateState>,
}

struct UpdateState {
    is_updating: bool,
    last_update: Option<CliUpdateOutcome>,
}

impl Default for CodexUpdateService {
    fn default() -> Self {
        CodexUpdateService::new()
    }
}

impl CodexUpdateService {
    pub fn new() -> CodexUpdateService {
        CodexUpdateService {
            state: Mutex::new(UpdateState {
                is_updating: false,
                last_update: None,
            }),
        }
    }

    /// Liest installierte und jüngste Version neu; blockiert bis zu `LATEST_TIMEOUT`. Ohne gefundenes
    /// Codex ist alles leer, die Oberfläche blendet die Zeile dann aus.
    pub fn load(&self) -> CodexVersionStatus {
        let exe = find_codex();
        let installed: Option<String> = exe.as_deref().and_then(extension_version_of);
        let note: Option<String> = match (&exe, &installed) {
            (None, _) => None,
            (Some(_), None) => Some(NOT_FROM_EXTENSION.to_owned()),
            (Some(_), Some(_)) if find_code().is_none() => Some(NO_CODE_CLI.to_owned()),
            (Some(_), Some(_)) => None,
        };
        let (latest, latest_error) = if installed.is_some() {
            match read_latest() {
                Ok(version) => (Some(version), None),
                Err(error) => (None, Some(error)),
            }
        } else {
            (None, None)
        };
        let has_update = match (&installed, &latest) {
            (Some(current), Some(newest)) => compare_versions(newest, current) == Ordering::Greater,
            _ => false,
        };
        let state = self.lock();
        CodexVersionStatus {
            installed,
            latest,
            has_update,
            can_update: exe.is_some() && note.is_none(),
            is_updating: state.is_updating,
            last_update: state.last_update.clone(),
            note,
            latest_error,
        }
    }

    /// Startet die Aktualisierung und kehrt sofort zurück; Anfang und Ende meldet
    /// `codex-update://changed`. Nie zwei Aktualisierungen gleichzeitig.
    pub fn update(&self, app: &AppHandle) {
        {
            let mut state = self.lock();
            if state.is_updating {
                return;
            }
            state.is_updating = true;
        }
        emit_changed(app);
        let worker_app = app.clone();
        let spawned = thread::Builder::new()
            .name("codex-update".to_owned())
            .spawn(move || {
                let outcome = run_update();
                worker_app
                    .state::<CodexUpdateService>()
                    .finish_update(&worker_app, outcome);
            });
        if let Err(error) = spawned {
            self.finish_update(
                app,
                CliUpdateOutcome {
                    succeeded: false,
                    output: format!("Aktualisierung startet nicht: {error}"),
                },
            );
        }
    }

    fn finish_update(&self, app: &AppHandle, outcome: CliUpdateOutcome) {
        // Das neue `codex.exe` kennt womöglich andere Modelle: die Liste neu holen lassen.
        if outcome.succeeded
            && let Some(models) = app.try_state::<CodexService>()
        {
            models.invalidate();
        }
        {
            let mut state = self.lock();
            state.is_updating = false;
            state.last_update = Some(outcome);
        }
        emit_changed(app);
    }

    fn lock(&self) -> MutexGuard<'_, UpdateState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn run_update() -> CliUpdateOutcome {
    let Some(code) = find_code() else {
        return CliUpdateOutcome {
            succeeded: false,
            output: NO_CODE_CLI.to_owned(),
        };
    };
    match run_program(
        &code,
        "Code",
        &["--install-extension", EXTENSION_ID, "--force"],
        UPDATE_TIMEOUT,
    ) {
        Ok(finished) => CliUpdateOutcome {
            succeeded: finished.succeeded,
            output: tail(&finished.output),
        },
        Err(error) => CliUpdateOutcome {
            succeeded: false,
            output: error,
        },
    }
}

/// Die Kommandozeile von VS Code: `PATH`, dann die üblichen Installationsorte. Ein Skript (`code.cmd`),
/// kein Programm — sicher, weil die Argumente fest sind.
fn find_code() -> Option<PathBuf> {
    let name = if cfg!(windows) { "code.cmd" } else { "code" };
    if let Some(search_path) = env::var_os("PATH")
        && let Some(found) = env::split_paths(&search_path)
            .map(|dir: PathBuf| dir.join(name))
            .find(|path: &PathBuf| path.is_file())
    {
        return Some(found);
    }
    [
        env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("Programs")),
        env::var_os("ProgramFiles").map(PathBuf::from),
    ]
    .into_iter()
    .flatten()
    .map(|base: PathBuf| base.join("Microsoft VS Code").join("bin").join(name))
    .find(|path: &PathBuf| path.is_file())
}

fn read_latest() -> Result<String, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(LATEST_TIMEOUT))
        .build()
        .into();
    // Flag 17: alle Versionen samt Merkmalen — nur so lassen sich Vorabversionen ausfiltern; „nur die
    // jüngste“ (Flag 512) liefert ausschließlich die Vorabversion.
    let request: Value = json!({
        "filters": [{
            "criteria": [
                { "filterType": 7, "value": EXTENSION_ID },
                { "filterType": 8, "value": "Microsoft.VisualStudio.Code" },
            ],
            "pageSize": 1,
        }],
        "flags": 17,
    });
    let mut response = agent
        .post(QUERY_URL)
        .header("Accept", "application/json;api-version=3.0-preview.1")
        .header("Content-Type", "application/json")
        .send(request.to_string())
        .map_err(|error: ureq::Error| format!("Abfrage der jüngsten Version scheitert: {error}"))?;
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|error: ureq::Error| format!("Antwort des Marketplace nicht lesbar: {error}"))?;
    let value: Value =
        serde_json::from_str(&body).map_err(|_| "Antwort des Marketplace unlesbar".to_owned())?;
    newest_stable(&value).ok_or_else(|| "Marketplace nennt keine stabile Version".to_owned())
}

/// Die höchste Version für Windows x64 ohne das Vorabversions-Merkmal.
fn newest_stable(answer: &Value) -> Option<String> {
    answer
        .pointer("/results/0/extensions/0/versions")?
        .as_array()?
        .iter()
        .filter(|entry: &&Value| {
            entry
                .get("targetPlatform")
                .and_then(Value::as_str)
                .is_none_or(|platform: &str| platform == PLATFORM)
        })
        .filter(|entry: &&Value| !is_pre_release(entry))
        .filter_map(|entry: &Value| entry.get("version").and_then(Value::as_str))
        .max_by(|left: &&str, right: &&str| compare_versions(left, right))
        .map(str::to_owned)
}

fn is_pre_release(entry: &Value) -> bool {
    entry
        .get("properties")
        .and_then(Value::as_array)
        .is_some_and(|properties: &Vec<Value>| {
            properties.iter().any(|property: &Value| {
                property.get("key").and_then(Value::as_str) == Some(PRE_RELEASE_KEY)
                    && property.get("value").and_then(Value::as_str) == Some("true")
            })
        })
}

fn emit_changed(app: &AppHandle) {
    if let Err(error) = app.emit(CODEX_UPDATE_CHANGED_EVENT, ()) {
        eprintln!("Update-Ereignis für Codex nicht gesendet: {error}");
    }
}
