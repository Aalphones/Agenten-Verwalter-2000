//! Version von `agy`: installiert aus `agy --version`, die neueste aus dem Manifest des
//! Installers, aktualisiert über `agy update`. Der Verwalter lädt selbst nichts herunter.
pub mod model;

use std::cmp::Ordering;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

use crate::agents::gemini::find_agy;
use crate::cli_update::model::CliUpdateOutcome;
use crate::cli_update::{
    Finished, UPDATE_TIMEOUT, compare_versions, parse_installed, run_command, tail,
};
use crate::gemini::cli;
use crate::gemini::models::GeminiService;
use model::GeminiVersionStatus;

pub const GEMINI_UPDATE_CHANGED_EVENT: &str = "gemini-update://changed";
/// Die Adresse steht im Installationsskript `https://antigravity.google/cli/install.ps1`.
const MANIFEST_URL: &str =
    "https://antigravity-cli-auto-updater-974169037036.us-central1.run.app/manifests";
const PLATFORM: &str = if cfg!(target_arch = "aarch64") {
    "windows_arm64"
} else {
    "windows_amd64"
};
const VERSION_TIMEOUT: Duration = Duration::from_secs(15);
const LATEST_TIMEOUT: Duration = Duration::from_secs(10);
const LOCKED_HINT: &str = "Vielleicht hält eine laufende Gemini-Session die Datei fest.";

/// Liest die Versionen und stößt die Aktualisierung an; installiert wird von `agy`.
pub struct GeminiUpdateService {
    state: Mutex<UpdateState>,
}

struct UpdateState {
    is_updating: bool,
    last_update: Option<CliUpdateOutcome>,
}

impl Default for GeminiUpdateService {
    fn default() -> Self {
        GeminiUpdateService::new()
    }
}

impl GeminiUpdateService {
    pub fn new() -> GeminiUpdateService {
        GeminiUpdateService {
            state: Mutex::new(UpdateState {
                is_updating: false,
                last_update: None,
            }),
        }
    }

    /// Liest installierte und neueste Version neu; blockiert bis zu `VERSION_TIMEOUT` plus
    /// `LATEST_TIMEOUT`. Ohne `agy` ist alles leer, die Oberfläche blendet die Zeile dann aus.
    pub fn load(&self) -> GeminiVersionStatus {
        let exe = find_agy();
        let (installed, note) = match exe.as_deref().map(read_installed) {
            Some(Ok(version)) => (Some(version), None),
            Some(Err(error)) => (None, Some(error)),
            None => (None, None),
        };
        let (latest, latest_error) = match exe.as_ref().map(|_| read_latest()) {
            Some(Ok(version)) => (Some(version), None),
            Some(Err(error)) => (None, Some(error)),
            None => (None, None),
        };
        let has_update = match (&installed, &latest) {
            (Some(current), Some(newest)) => has_update(current, newest),
            _ => false,
        };
        let state = self.lock();
        GeminiVersionStatus {
            installed,
            latest,
            has_update,
            can_update: exe.is_some(),
            is_updating: state.is_updating,
            last_update: state.last_update.clone(),
            note,
            latest_error,
        }
    }

    /// Startet `agy update` und kehrt sofort zurück; Anfang und Ende meldet
    /// `gemini-update://changed`. Nie zwei Aktualisierungen gleichzeitig.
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
            .name("gemini-update".to_owned())
            .spawn(move || {
                let outcome = run_update();
                worker_app
                    .state::<GeminiUpdateService>()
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
        // Die neue Version kennt womöglich andere Modelle: die Liste neu holen lassen.
        if outcome.succeeded
            && let Some(models) = app.try_state::<GeminiService>()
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

pub fn read_installed(exe: &Path) -> Result<String, String> {
    let finished = cli::run(exe, &["--version"], VERSION_TIMEOUT)?;
    parse_installed(&finished.stdout)
        .ok_or_else(|| "Antwort von `agy --version` unlesbar".to_owned())
}

/// Das Manifest dieser Plattform, unverändert.
pub fn read_manifest() -> Result<String, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(LATEST_TIMEOUT))
        .build()
        .into();
    let mut response = agent
        .get(format!("{MANIFEST_URL}/{PLATFORM}.json"))
        .call()
        .map_err(|error: ureq::Error| format!("Abfrage der neuesten Version scheitert: {error}"))?;
    response
        .body_mut()
        .read_to_string()
        .map_err(|error: ureq::Error| format!("Manifest nicht lesbar: {error}"))
}

pub fn manifest_version(manifest: &str) -> Result<String, String> {
    let value: Value =
        serde_json::from_str(manifest).map_err(|_| "Manifest unlesbar".to_owned())?;
    value["version"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "Manifest nennt keine Version".to_owned())
}

pub fn has_update(installed: &str, latest: &str) -> bool {
    compare_versions(latest, installed) == Ordering::Greater
}

fn read_latest() -> Result<String, String> {
    manifest_version(&read_manifest()?)
}

fn run_update() -> CliUpdateOutcome {
    let exe = match cli::require_exe() {
        Ok(exe) => exe,
        Err(error) => {
            return CliUpdateOutcome {
                succeeded: false,
                output: error,
            };
        }
    };
    let before: Option<String> = read_installed(&exe).ok();
    let latest: Option<String> = read_latest().ok();
    let mut command = std::process::Command::new(&exe);
    // Die einzige Stelle, an der `agy` sich selbst ersetzen soll.
    command
        .arg("update")
        .env_remove(cli::AUTO_UPDATE_OFF_VARIABLE);
    let finished = run_command(command, "Gemini", UPDATE_TIMEOUT);
    // Ein selbst ersetzendes Programm liegt womöglich an neuer Stelle.
    let after = read_installed(&find_agy().unwrap_or(exe));
    judge(before.as_deref(), latest.as_deref(), after.ok(), finished)
}

/// Beleg statt Exit-Code: Gab es eine neuere Version, zählt nur, ob sich die installierte
/// geändert hat.
fn judge(
    before: Option<&str>,
    latest: Option<&str>,
    after: Option<String>,
    finished: Result<Finished, String>,
) -> CliUpdateOutcome {
    let (succeeded, output) = match finished {
        Ok(finished) => (finished.succeeded, tail(&finished.output)),
        Err(error) => (false, error),
    };
    let was_outdated = matches!(
        (before, latest),
        (Some(current), Some(newest)) if has_update(current, newest)
    );
    if !was_outdated {
        return CliUpdateOutcome { succeeded, output };
    }
    if after
        .as_deref()
        .is_some_and(|version: &str| Some(version) != before)
    {
        return CliUpdateOutcome {
            succeeded: true,
            output,
        };
    }
    CliUpdateOutcome {
        succeeded: false,
        output: format!("{output}\n{LOCKED_HINT}"),
    }
}

fn emit_changed(app: &AppHandle) {
    if let Err(error) = app.emit(GEMINI_UPDATE_CHANGED_EVENT, ()) {
        eprintln!("Update-Ereignis für Gemini nicht gesendet: {error}");
    }
}
