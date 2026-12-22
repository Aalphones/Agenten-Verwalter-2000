//! Neuaufbau der Anzeige: beendet Windows einen Prozess der WebView2, lädt der Faden `ui-recovery`
//! die Oberfläche neu oder baut das Hauptfenster neu auf und hält einen Hinweis für die Oberfläche
//! fest. Faden, Kanal und Zustand entstehen beim Start: bei erschöpfter Speicherzusage scheitert
//! jeder neue Faden. Entscheidung und verworfene Wege: ADR 099.
#[cfg(windows)]
mod webview;

/// Ohne WebView2 gibt es kein Ereignis `ProcessFailed`; `watch` kehrt vorher zurück.
#[cfg(not(windows))]
mod webview {
    use std::sync::mpsc::Sender;

    use tauri::WebviewWindow;

    use super::RecoveryKind;

    pub fn attach(_window: &WebviewWindow, _sender: Sender<RecoveryKind>) -> Result<(), String> {
        Ok(())
    }

    pub fn navigate_raw(_window: &WebviewWindow, _url: &str) -> Result<(), String> {
        Ok(())
    }
}

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Manager, Url, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use ts_rs::TS;

use crate::db::Database;
use crate::diagnostics;
use crate::memory::MemoryService;
use crate::sessions::registry::SessionRegistry;
use crate::skins::icon::{MAIN_WINDOW_LABEL, apply_with};

/// Meldungen, die so kurz nacheinander eintreffen, gelten als ein Ausfall.
const BATCH_WAIT: Duration = Duration::from_secs(1);
/// Zeitraum des Schleifenschutzes.
const LOOP_WINDOW: Duration = Duration::from_secs(120);
/// Ab so vielen Wiederherstellungen im Zeitraum stellt der Faden nicht mehr von selbst wieder her.
const LOOP_LIMIT: usize = 2;
/// So lange wartet der Neuaufbau, bis das alte Fenster verschwunden ist.
const DESTROY_TIMEOUT: Duration = Duration::from_secs(5);
const DESTROY_POLL: Duration = Duration::from_millis(100);
/// Länger verhindert der Merker „Neuaufbau läuft“ das Beenden der App nicht.
const REBUILD_GUARD: Duration = Duration::from_secs(10);
/// Nur im Debug-Bau: `renderer` oder `browser` löst 20 s nach dem Start einen Ausfall aus.
const TEST_VARIABLE: &str = "VERWALTER_RECOVERY_TEST";
const TEST_DELAY: Duration = Duration::from_secs(20);
/// Adressen, mit denen WebView2 den Ausfall des Renderers bzw. des Browser-Prozesses auslöst.
const TEST_URL_RENDERER: &str = "edge://kill";
const TEST_URL_BROWSER: &str = "edge://inducebrowsercrashforrealz";

const DIALOG_TITLE: &str = "Agenten Verwalter 2000";
const DIALOG_LOOP_LEAD: &str = "Die Anzeige wurde dreimal kurz hintereinander beendet, meist weil Windows der Speicher ausgeht.";
const DIALOG_ADVICE: &str = "Sessions und Agenten laufen weiter. Beende Programme, die viel Speicher brauchen, und lade dann neu. ‚App beenden‘ stoppt die laufenden Agenten; die Sessions bleiben erhalten.";
const DIALOG_RELOAD: &str = "Erneut laden";
const DIALOG_EXIT: &str = "App beenden";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RecoveryKind {
    Renderer,
    Browser,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryNotice {
    /// Zeitpunkt des Ausfalls, Millisekunden seit Epoche.
    pub at: f64,
    pub kind: RecoveryKind,
    /// Speicherzusage in Prozent beim Ausfall; `None` ohne Messung.
    pub percent: Option<u8>,
    /// Die Session, die die Oberfläche beim Ausfall zeigte.
    pub session_id: Option<String>,
}

#[derive(Default)]
struct Inner {
    /// Noch nicht von der Oberfläche abgeholt.
    notice: Option<RecoveryNotice>,
    /// Wiederherstellungen der letzten `LOOP_WINDOW`.
    recoveries: Vec<Instant>,
    /// Beginn eines laufenden Neuaufbaus des Fensters.
    rebuilding_since: Option<Instant>,
    /// Adresse der Oberfläche, gemerkt beim ersten `take_notice`.
    start_url: Option<Url>,
    /// Sender für die Handler an den Fenstern; steht ab `watch`.
    sender: Option<Sender<RecoveryKind>>,
}

/// Zustand der Wiederherstellung, über `app.manage` beim Start angelegt.
#[derive(Default)]
pub struct RecoveryState {
    inner: Mutex<Inner>,
}

impl RecoveryState {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Liefert den Hinweis genau einmal und merkt sich beim ersten Aufruf die Adresse, die
    /// `window` zeigt: zu diesem Zeitpunkt ist das sicher die Oberfläche.
    pub fn take_notice(&self, window: &WebviewWindow) -> Option<RecoveryNotice> {
        let mut inner = self.lock();
        if inner.start_url.is_none()
            && let Ok(url) = window.url()
        {
            inner.start_url = Some(url);
        }
        inner.notice.take()
    }

    fn sender(&self) -> Option<Sender<RecoveryKind>> {
        self.lock().sender.clone()
    }

    fn start_url(&self) -> Option<Url> {
        self.lock().start_url.clone()
    }

    fn set_notice(&self, notice: RecoveryNotice) {
        self.lock().notice = Some(notice);
    }

    /// Wahr, wenn im Zeitraum des Schleifenschutzes schon `LOOP_LIMIT` Wiederherstellungen liefen.
    fn is_looping(&self) -> bool {
        let mut inner = self.lock();
        inner
            .recoveries
            .retain(|at: &Instant| at.elapsed() < LOOP_WINDOW);
        inner.recoveries.len() >= LOOP_LIMIT
    }

    fn record_recovery(&self) {
        self.lock().recoveries.push(Instant::now());
    }

    fn clear_recoveries(&self) {
        self.lock().recoveries.clear();
    }

    fn set_rebuilding(&self, is_rebuilding: bool) {
        self.lock().rebuilding_since = if is_rebuilding {
            Some(Instant::now())
        } else {
            None
        };
    }
}

/// Wahr, solange das Hauptfenster neu aufgebaut wird (höchstens `REBUILD_GUARD`); dann darf das
/// Verschwinden des alten Fensters die App nicht beenden.
pub fn is_rebuilding(app: &AppHandle) -> bool {
    let Some(state) = app.try_state::<RecoveryState>() else {
        return false;
    };
    state
        .lock()
        .rebuilding_since
        .is_some_and(|since: Instant| since.elapsed() < REBUILD_GUARD)
}

/// Startet den Faden `ui-recovery` und hängt am Hauptfenster den Handler für `ProcessFailed` ein.
/// Setzt voraus, dass `RecoveryState` schon verwaltet wird. Außerhalb von Windows tut es nichts.
pub fn watch(app: &AppHandle) {
    if !cfg!(windows) {
        return;
    }
    let Some(state) = app.try_state::<RecoveryState>() else {
        diagnostics::log("anzeige", "Wiederherstellung nicht bereit: Zustand fehlt");
        return;
    };
    let (sender, receiver) = mpsc::channel::<RecoveryKind>();
    state.lock().sender = Some(sender.clone());
    let worker_app = app.clone();
    let spawned = thread::Builder::new()
        .name("ui-recovery".to_owned())
        .spawn(move || run(&worker_app, &receiver));
    if let Err(error) = spawned {
        diagnostics::log(
            "anzeige",
            &format!("Faden ui-recovery nicht gestartet: {error}"),
        );
        return;
    }
    match app.get_webview_window(MAIN_WINDOW_LABEL) {
        Some(window) => attach_logged(&window, sender),
        None => diagnostics::log("anzeige", "Hauptfenster fehlt, kein Handler eingehängt"),
    }
    start_test_trigger(app);
}

fn attach_logged(window: &WebviewWindow, sender: Sender<RecoveryKind>) {
    if let Err(error) = webview::attach(window, sender) {
        diagnostics::log("anzeige", &format!("Handler nicht eingehängt: {error}"));
    }
}

/// Wartet auf Meldungen der Handler; eine Meldung und alle, die binnen `BATCH_WAIT` folgen, sind
/// ein Ausfall. Ist eine davon `Browser`, gilt `Browser`.
fn run(app: &AppHandle, receiver: &Receiver<RecoveryKind>) {
    while let Ok(first) = receiver.recv() {
        thread::sleep(BATCH_WAIT);
        let mut kind = first;
        while let Ok(next) = receiver.try_recv() {
            if next == RecoveryKind::Browser {
                kind = RecoveryKind::Browser;
            }
        }
        handle_failure(app, kind);
    }
}

fn handle_failure(app: &AppHandle, kind: RecoveryKind) {
    let Some(state) = app.try_state::<RecoveryState>() else {
        return;
    };
    state.set_notice(notice_now(app, kind));
    if state.is_looping() {
        diagnostics::log(
            "anzeige",
            "dritter Ausfall binnen 120 s, keine Wiederherstellung ohne Zutun",
        );
        ask_and_recover(
            app,
            &state,
            kind,
            format!("{DIALOG_LOOP_LEAD} {DIALOG_ADVICE}"),
        );
        return;
    }
    recover(app, &state, kind);
}

/// Stellt wieder her; scheitert der Neuaufbau, entscheidet der Benutzer im nativen Fenster.
fn recover(app: &AppHandle, state: &RecoveryState, kind: RecoveryKind) {
    state.record_recovery();
    if kind == RecoveryKind::Renderer && reload(app, state) {
        return;
    }
    if let Err(error) = rebuild(app, state) {
        diagnostics::log("anzeige", &format!("Fenster nicht neu aufgebaut: {error}"));
        let text = format!("Die Anzeige ließ sich nicht neu aufbauen: {error}. {DIALOG_ADVICE}");
        ask_and_recover(app, state, RecoveryKind::Browser, text);
    }
}

/// Natives Fenster statt der WebView: „Erneut laden“ leert den Schleifenschutz und stellt wieder
/// her, „App beenden“ beendet die App. Blockiert den Faden `ui-recovery`, nie den Hauptfaden.
fn ask_and_recover(app: &AppHandle, state: &RecoveryState, kind: RecoveryKind, text: String) {
    let should_reload = app
        .dialog()
        .message(text)
        .title(DIALOG_TITLE)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            DIALOG_RELOAD.to_owned(),
            DIALOG_EXIT.to_owned(),
        ))
        .blocking_show();
    if !should_reload {
        diagnostics::log("anzeige", "Benutzer beendet die App nach dem Ausfall");
        app.exit(0);
        return;
    }
    diagnostics::log("anzeige", "Benutzer lädt nach dem Ausfall erneut");
    state.clear_recoveries();
    recover(app, state, kind);
}

/// Lädt die Oberfläche im bestehenden Fenster neu; `false`, wenn das nicht geht.
fn reload(app: &AppHandle, state: &RecoveryState) -> bool {
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        diagnostics::log("anzeige", "Hauptfenster fehlt, baue es neu auf");
        return false;
    };
    let result = match state.start_url() {
        Some(url) => window.navigate(url),
        None => window.reload(),
    };
    match result {
        Ok(()) => {
            diagnostics::log("anzeige", "neu geladen");
            true
        }
        Err(error) => {
            diagnostics::log(
                "anzeige",
                &format!("Neuladen gescheitert, baue das Fenster neu auf: {error}"),
            );
            false
        }
    }
}

/// Lage, Größe und „maximiert“ des Hauptfensters vor dem Neuaufbau.
struct Placement {
    position: Option<tauri::PhysicalPosition<i32>>,
    size: Option<tauri::PhysicalSize<u32>>,
    is_maximized: bool,
}

impl Placement {
    fn read(window: &WebviewWindow) -> Placement {
        Placement {
            position: window.outer_position().ok(),
            size: window.inner_size().ok(),
            is_maximized: window.is_maximized().unwrap_or(false),
        }
    }

    fn restore(&self, window: &WebviewWindow) {
        if self.is_maximized {
            let _ = window.maximize();
            return;
        }
        if let Some(position) = self.position {
            let _ = window.set_position(position);
        }
        if let Some(size) = self.size {
            let _ = window.set_size(size);
        }
    }
}

fn rebuild(app: &AppHandle, state: &RecoveryState) -> Result<(), String> {
    state.set_rebuilding(true);
    let result = rebuild_window(app, state);
    state.set_rebuilding(false);
    result
}

/// Zerstört das Hauptfenster und baut es aus der Konfiguration mit demselben Namen neu: an `main`
/// hängen die Rechte der Oberfläche (`capabilities/default.json`).
fn rebuild_window(app: &AppHandle, state: &RecoveryState) -> Result<(), String> {
    let config = app
        .config()
        .app
        .windows
        .first()
        .cloned()
        .ok_or("kein Fenster in der Konfiguration")?;
    let mut placement: Option<Placement> = None;
    if let Some(old) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        placement = Some(Placement::read(&old));
        old.destroy()
            .map_err(|error| format!("altes Fenster nicht geschlossen: {error}"))?;
    }
    let started = Instant::now();
    while app.get_webview_window(MAIN_WINDOW_LABEL).is_some() {
        if started.elapsed() >= DESTROY_TIMEOUT {
            return Err("altes Fenster nach 5 s noch offen".to_owned());
        }
        thread::sleep(DESTROY_POLL);
    }
    let window = WebviewWindowBuilder::from_config(app, &config)
        .and_then(|builder| builder.build())
        .map_err(|error| format!("Fenster nicht angelegt: {error}"))?;
    if let Some(placement) = placement {
        placement.restore(&window);
    }
    if let Some(database) = app.try_state::<std::sync::Arc<Database>>() {
        apply_with(app, &database);
    }
    if let Some(sender) = state.sender() {
        attach_logged(&window, sender);
    }
    diagnostics::log("anzeige", "Fenster neu aufgebaut");
    Ok(())
}

fn notice_now(app: &AppHandle, kind: RecoveryKind) -> RecoveryNotice {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed: Duration| elapsed.as_millis() as f64)
        .unwrap_or(0.0);
    let percent = app
        .try_state::<MemoryService>()
        .and_then(|memory| memory.load())
        .map(|snapshot| snapshot.percent);
    let session_id = app
        .try_state::<SessionRegistry>()
        .and_then(|registry| registry.viewed());
    RecoveryNotice {
        at,
        kind,
        percent,
        session_id,
    }
}

/// Nur im Debug-Bau und mit `VERWALTER_RECOVERY_TEST`: lenkt das Hauptfenster nach `TEST_DELAY`
/// auf die Adresse, die den gewünschten Ausfall auslöst.
fn start_test_trigger(app: &AppHandle) {
    if !cfg!(debug_assertions) {
        return;
    }
    let url = match std::env::var(TEST_VARIABLE).ok().as_deref() {
        Some("renderer") => TEST_URL_RENDERER,
        Some("browser") => TEST_URL_BROWSER,
        _ => return,
    };
    let trigger_app = app.clone();
    let spawned = thread::Builder::new()
        .name("ui-recovery-test".to_owned())
        .spawn(move || {
            thread::sleep(TEST_DELAY);
            let Some(window) = trigger_app.get_webview_window(MAIN_WINDOW_LABEL) else {
                return;
            };
            diagnostics::log("anzeige", &format!("Test-Auslöser: {url}"));
            if let Err(error) = webview::navigate_raw(&window, url) {
                diagnostics::log("anzeige", &format!("Test-Auslöser gescheitert: {error}"));
            }
        });
    if let Err(error) = spawned {
        diagnostics::log(
            "anzeige",
            &format!("Test-Auslöser nicht gestartet: {error}"),
        );
    }
}
