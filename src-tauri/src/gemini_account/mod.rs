//! Google-Konto von Gemini: gelesen über `agy login --status`, angemeldet über `agy login` in
//! einem eigenen Fenster (ADR 103).
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager};

use crate::account::model::{AccountInfo, AccountStatus};
use crate::agents::availability::AvailabilityService;
use crate::cli_update::tail;
use crate::gemini::cli;
use crate::gemini::models::GeminiService;
use crate::processes::show_console;
use crate::usage::UsageService;
use crate::usage::model::UsageProvider;

pub const GEMINI_ACCOUNT_CHANGED_EVENT: &str = "gemini-account://changed";

const STATUS_TIMEOUT: Duration = Duration::from_secs(15);
const LOGOUT_TIMEOUT: Duration = Duration::from_secs(30);
const LOGIN_TIMEOUT: Duration = Duration::from_secs(10 * 60);
const POLL_INTERVAL: Duration = Duration::from_millis(200);
const SIGNED_IN: &str = "Signed in as ";
const SIGNED_OUT: &str = "not signed in";

/// Das Konto gehört `agy`, nicht der App: die App liest nur, was `agy` darüber sagt.
pub struct GeminiAccountService {
    state: Mutex<AccountState>,
}

struct AccountState {
    info: Option<AccountInfo>,
    error: Option<String>,
    is_logging_in: bool,
}

impl Default for GeminiAccountService {
    fn default() -> Self {
        GeminiAccountService::new()
    }
}

impl GeminiAccountService {
    pub fn new() -> GeminiAccountService {
        GeminiAccountService {
            state: Mutex::new(AccountState {
                info: None,
                error: None,
                is_logging_in: false,
            }),
        }
    }

    /// Liest das Konto neu und blockiert dabei bis zu `STATUS_TIMEOUT`.
    pub fn load(&self) -> AccountStatus {
        self.store(read_account())
    }

    /// Startet die Anmeldung (bei bestehender vorher die Abmeldung) und kehrt sofort zurück;
    /// Anfang, Ende und neues Konto meldet `gemini-account://changed`. Nie zwei zugleich.
    pub fn login(&self, app: &AppHandle) {
        {
            let mut state = self.lock();
            if state.is_logging_in {
                return;
            }
            state.is_logging_in = true;
        }
        emit_changed(app);
        let worker_app = app.clone();
        let spawned = thread::Builder::new()
            .name("gemini-account-login".to_owned())
            .spawn(move || {
                let outcome = run_login();
                worker_app
                    .state::<GeminiAccountService>()
                    .finish_login(&worker_app, outcome);
            });
        if let Err(error) = spawned {
            self.finish_login(app, Err(format!("Anmeldung startet nicht: {error}")));
        }
    }

    fn finish_login(&self, app: &AppHandle, outcome: Result<(), String>) {
        self.lock().is_logging_in = false;
        // Auch nach einem Abbruch neu lesen: beim Kontowechsel ist das alte schon abgemeldet.
        let account: AccountStatus = self.store(read_account());
        if let Err(error) = outcome {
            self.lock().error = Some(error);
        }
        emit_changed(app);
        app.state::<AvailabilityService>()
            .apply_gemini_account(app, &account);
        app.state::<GeminiService>().invalidate();
        app.state::<UsageService>()
            .refresh(app, UsageProvider::Gemini, true);
    }

    fn store(&self, result: Result<AccountInfo, String>) -> AccountStatus {
        let mut state = self.lock();
        match result {
            Ok(info) => {
                state.info = Some(info);
                state.error = None;
            }
            Err(error) => state.error = Some(error),
        }
        AccountStatus {
            info: state.info.clone(),
            error: state.error.clone(),
            is_logging_in: state.is_logging_in,
        }
    }

    fn lock(&self) -> MutexGuard<'_, AccountState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Das angemeldete Konto laut `agy`; blockiert bis zu `STATUS_TIMEOUT`.
pub fn read_account() -> Result<AccountInfo, String> {
    read_status(&cli::require_exe()?)
}

fn read_status(exe: &Path) -> Result<AccountInfo, String> {
    let finished = cli::run(exe, &["login", "--status"], STATUS_TIMEOUT)?;
    parse_status(finished.succeeded, &finished.output)
}

/// Angemeldet: Exit 0 und `Signed in as <Adresse> (<Verfahren>).`; abgemeldet: `not signed in`.
/// Alles andere ist ein Fehler und lässt den letzten Stand stehen. Einen Tarif nennt `agy` nicht.
fn parse_status(succeeded: bool, output: &str) -> Result<AccountInfo, String> {
    let signed_in: Option<&str> = output
        .lines()
        .find_map(|line: &str| line.split_once(SIGNED_IN))
        .map(|(_, rest)| rest)
        .filter(|_| succeeded);
    if let Some(rest) = signed_in {
        let (email, method) = rest.split_once(" (").unwrap_or((rest, ""));
        return Ok(AccountInfo {
            logged_in: true,
            email: Some(email.trim().to_owned()),
            org_name: None,
            plan: None,
            auth_method: method.split_once(')').map(|(method, _)| method.to_owned()),
        });
    }
    if output.contains(SIGNED_OUT) {
        return Ok(AccountInfo {
            logged_in: false,
            email: None,
            org_name: None,
            plan: None,
            auth_method: None,
        });
    }
    Err(tail(output))
}

/// „Konto wechseln“ meldet erst ab; `agy login` läuft dann in einem eigenen Fenster, damit der
/// Benutzer sieht, was es fragt. Schließen des Fensters bricht ab.
fn run_login() -> Result<(), String> {
    let exe = cli::require_exe()?;
    if read_status(&exe).is_ok_and(|account: AccountInfo| account.logged_in) {
        let finished = cli::run(&exe, &["logout"], LOGOUT_TIMEOUT)?;
        if !finished.succeeded {
            return Err(format!("Abmelden gescheitert: {}", tail(&finished.output)));
        }
    }
    let mut command = cli::command(&exe);
    command.arg("login");
    show_console(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| format!("Gemini-Kommandozeile startet nicht: {error}"))?;
    let deadline = Instant::now() + LOGIN_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(()),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Anmeldung nicht innerhalb von {} Minuten abgeschlossen",
                    LOGIN_TIMEOUT.as_secs() / 60
                ));
            }
            Ok(None) => thread::sleep(POLL_INTERVAL),
            Err(error) => return Err(format!("Anmeldung nicht abgewartet: {error}")),
        }
    }
}

fn emit_changed(app: &AppHandle) {
    if let Err(error) = app.emit(GEMINI_ACCOUNT_CHANGED_EVENT, ()) {
        eprintln!("Gemini-Konto-Ereignis nicht gesendet: {error}");
    }
}
