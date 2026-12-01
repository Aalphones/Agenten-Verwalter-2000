//! Welche Betriebsarten sich neben Claude wählen lassen: Codex und die mit LM Studio (ADR 079).
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use ts_rs::TS;

use crate::account::model::{AccountInfo, AccountStatus};
use crate::agents::codex::find_codex;
use crate::codex_account::CodexAccountService;
use crate::lmstudio;
use crate::usage;

pub const AVAILABILITY_CHANGED_EVENT: &str = "availability://changed";
/// So lange gilt die letzte Antwort von LM Studio, wenn niemand ausdrücklich neu fragt.
const LOCAL_CHECK_INTERVAL: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentAvailability {
    /// `codex.exe` gefunden und ein ChatGPT-Konto angemeldet.
    pub codex: bool,
    /// LM Studio nennt seine Modelle.
    pub local: bool,
}

/// „Codex nutzbar“: `codex.exe` gefunden und ein ChatGPT-Konto angemeldet.
pub fn is_codex_account_usable(account: &AccountStatus) -> bool {
    let is_logged_in: bool = account
        .info
        .as_ref()
        .is_some_and(|info: &AccountInfo| info.logged_in);
    is_logged_in && find_codex().is_some()
}

#[derive(Default)]
pub struct AvailabilityService {
    state: Mutex<AvailabilityState>,
}

#[derive(Default)]
struct AvailabilityState {
    current: AgentAvailability,
    local_checked: Option<Instant>,
}

impl AvailabilityService {
    pub fn new() -> AvailabilityService {
        AvailabilityService::default()
    }

    /// Der Stand beider. Fragt LM Studio, wenn dessen letzte Antwort älter als
    /// `LOCAL_CHECK_INTERVAL` ist oder `refresh` gilt, und blockiert dabei bis zu 3 s.
    pub fn snapshot(&self, app: &AppHandle, refresh: bool) -> AgentAvailability {
        let is_due = refresh
            || self
                .lock()
                .local_checked
                .is_none_or(|checked: Instant| checked.elapsed() >= LOCAL_CHECK_INTERVAL);
        if is_due {
            // Ohne Sperre: die Frage an LM Studio darf andere Leser nicht aufhalten.
            let is_running: bool = lmstudio::list().error.is_none();
            self.change(app, |state: &mut AvailabilityState| {
                state.current.local = is_running;
                state.local_checked = Some(Instant::now());
            });
        }
        self.lock().current
    }

    /// Der Stand zu Codex aus dem Zwischenspeicher, ohne etwas zu fragen.
    pub fn is_codex_usable(&self) -> bool {
        self.lock().current.codex
    }

    /// Liest das Codex-Konto im Hintergrund neu und kehrt sofort zurück.
    pub fn refresh_codex(&self, app: &AppHandle) {
        let worker_app = app.clone();
        let spawned = thread::Builder::new()
            .name("availability-codex".to_owned())
            .spawn(move || {
                let account: AccountStatus = worker_app.state::<CodexAccountService>().load();
                worker_app
                    .state::<AvailabilityService>()
                    .apply_codex_account(&worker_app, &account);
            });
        if let Err(error) = spawned {
            eprintln!("Prüfung, ob Codex nutzbar ist, startet nicht: {error}");
        }
    }

    /// Übernimmt einen eben gelesenen Stand des Codex-Kontos.
    pub fn apply_codex_account(&self, app: &AppHandle, account: &AccountStatus) {
        let is_usable: bool = is_codex_account_usable(account);
        let has_changed: bool = self.change(app, |state: &mut AvailabilityState| {
            state.current.codex = is_usable;
        });
        // Der Eintrag für Codex in der Kontingent-Übersicht kommt und geht mit der Verfügbarkeit.
        if has_changed {
            usage::emit_changed(app);
        }
    }

    /// Wendet `apply` an und meldet `availability://changed`, wenn sich der Stand dabei ändert.
    fn change(&self, app: &AppHandle, apply: impl FnOnce(&mut AvailabilityState)) -> bool {
        let has_changed: bool = {
            let mut state = self.lock();
            let before: AgentAvailability = state.current;
            apply(&mut state);
            state.current != before
        };
        if has_changed && let Err(error) = app.emit(AVAILABILITY_CHANGED_EVENT, ()) {
            eprintln!("Verfügbarkeits-Ereignis nicht gesendet: {error}");
        }
        has_changed
    }

    fn lock(&self) -> MutexGuard<'_, AvailabilityState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
