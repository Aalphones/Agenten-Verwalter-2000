//! Diagnose-Protokoll (ADR 098): `<Datenordner>\logs\verwalter.log` hält fest, wer wie lange auf die
//! Datenbank oder eine Session gewartet hat, wann Hauptfaden und Anzeige standen und wie voll die
//! Speicherzusage war.
//!
//! Inhaltsregel: nur Zeiten, Zahlen, Zustände, Kennungen und Fundstellen im Code — nie Chat-Text,
//! Prompts, Dateiinhalte, Befehlszeilen von Agenten oder Werte von Umgebungsvariablen.
//!
//! Bei erschöpfter Speicherzusage scheitern Prozessstarts und Speicheranforderungen: die Datei wird
//! beim Start geöffnet und bleibt offen; im Fehlerfall entsteht kein neuer Faden und kein neues Handle.
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use tauri::AppHandle;

pub const MAX_LOG_BYTES: u64 = 5 * 1024 * 1024;
pub const SLOW_WAIT: Duration = Duration::from_millis(250);
pub const SLOW_HOLD: Duration = Duration::from_millis(500);
pub const WATCHDOG_INTERVAL: Duration = Duration::from_secs(2);
pub const WATCHDOG_LATE: Duration = Duration::from_secs(1);

const LOGS_FOLDER: &str = "logs";
const LOG_STEM: &str = "verwalter";
#[cfg(windows)]
const STDERR_STEM: &str = "stderr";
/// Aufgehobene ältere Dateien neben der laufenden: `verwalter.1.log`, `verwalter.2.log`.
const LOG_KEPT_FILES: u32 = 2;
#[cfg(windows)]
const STDERR_KEPT_FILES: u32 = 1;
const UNKNOWN_WHAT: &str = "unbekannt";
const MAX_WHAT_CHARS: usize = 40;

struct LogState {
    /// `None`, wenn das Wiederöffnen nach einer Rotation scheiterte: dann schweigt das Protokoll.
    file: Option<File>,
    folder: PathBuf,
    written: u64,
}

static LOG: OnceLock<Mutex<LogState>> = OnceLock::new();
/// Hält das Handle der Fehlerausgabe bis zum Prozessende gültig.
#[cfg(windows)]
static STDERR_FILE: OnceLock<File> = OnceLock::new();

pub fn logs_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(LOGS_FOLDER)
}

/// Öffnet `<data_dir>/logs/verwalter.log`; mit `redirect_stderr` landet die Fehlerausgabe in `logs/stderr.log`.
pub fn init(data_dir: &Path, redirect_stderr: bool) {
    let folder = logs_dir(data_dir);
    if let Err(error) = fs::create_dir_all(&folder) {
        eprintln!("Diagnose-Protokoll nicht angelegt: {error}");
        return;
    }
    rotate_if_full(&folder, LOG_STEM, LOG_KEPT_FILES);
    let file = match open_append(&log_path(&folder, LOG_STEM)) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("Diagnose-Protokoll nicht geöffnet: {error}");
            return;
        }
    };
    let written = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let state = LogState {
        file: Some(file),
        folder: folder.clone(),
        written,
    };
    if LOG.set(Mutex::new(state)).is_err() {
        return;
    }
    if redirect_stderr {
        redirect_stderr_to_file(&folder);
    }
}

/// Eine Zeile; tut nichts vor `init`. Gerät nie in Panik, meldet keinen Fehler.
pub fn log(area: &str, text: &str) {
    let Some(log) = LOG.get() else {
        return;
    };
    let line = format_line(area, text);
    let mut state = log.lock().unwrap_or_else(PoisonError::into_inner);
    write_line(&mut state, &line);
}

/// Zeile für eine langsame Sperre, nur wenn eine Schwelle erreicht ist. `held = None`: nur Wartezeit.
pub fn slow_lock(area: &str, caller: &Location<'_>, waited: Duration, held: Option<Duration>) {
    let held_slow = held.is_some_and(|duration: Duration| duration >= SLOW_HOLD);
    if waited < SLOW_WAIT && !held_slow {
        return;
    }
    let place = format!("{}:{}", caller.file(), caller.line());
    match held {
        Some(held) => log(
            area,
            &format!(
                "gewartet {} ms, gehalten {} ms — {place}",
                waited.as_millis(),
                held.as_millis()
            ),
        ),
        None => log(
            area,
            &format!("gewartet {} ms — {place}", waited.as_millis()),
        ),
    }
}

/// Die Startzeile: Version, WebView2 und Prozesskennung.
pub fn log_start(app: &AppHandle) {
    let webview = tauri::webview_version().unwrap_or_else(|_| UNKNOWN_WHAT.to_owned());
    log(
        "start",
        &format!(
            "Verwalter {}, WebView2 {webview}, PID {}",
            app.package_info().version,
            std::process::id()
        ),
    );
}

/// Eine Panik steht danach im Protokoll; der vorher gesetzte Hook läuft weiter.
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info: &std::panic::PanicHookInfo<'_>| {
        log("panik", &info.to_string());
        previous(info);
    }));
}

/// Ein Faden schickt alle 2 s einen leeren Auftrag an den Hauptfaden und meldet, wenn der zu spät antwortet.
pub fn start_watchdog(app: AppHandle) {
    let spawned = thread::Builder::new()
        .name("diagnostics-watchdog".to_owned())
        .spawn(move || watch_main_thread(&app));
    if let Err(error) = spawned {
        eprintln!("Diagnose-Wächter startet nicht: {error}");
    }
}

/// Prüft den Namen einer Meldung der Oberfläche: Kleinbuchstaben und Bindestrich, höchstens 40 Zeichen.
pub fn sanitize_what(what: &str) -> &str {
    let valid = !what.is_empty()
        && what.chars().count() <= MAX_WHAT_CHARS
        && what
            .chars()
            .all(|character: char| character.is_ascii_lowercase() || character == '-');
    if valid { what } else { UNKNOWN_WHAT }
}

fn watch_main_thread(app: &AppHandle) {
    loop {
        thread::sleep(WATCHDOG_INTERVAL);
        let (sender, receiver) = mpsc::channel::<()>();
        let sent = Instant::now();
        let queued = app.run_on_main_thread(move || {
            let _ = sender.send(());
        });
        if queued.is_err() {
            return;
        }
        match receiver.recv_timeout(WATCHDOG_LATE) {
            Ok(()) => {}
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {
                log(
                    "hauptfaden",
                    &format!("blockiert seit über {} s", WATCHDOG_LATE.as_secs()),
                );
                if receiver.recv().is_err() {
                    return;
                }
                log(
                    "hauptfaden",
                    &format!("wieder frei nach {} ms", sent.elapsed().as_millis()),
                );
            }
        }
    }
}

fn format_line(area: &str, text: &str) -> String {
    let stamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    let flat = text.replace(['\r', '\n'], " ");
    format!("{stamp} [{area}] {flat}\n")
}

fn write_line(state: &mut LogState, line: &str) {
    if state.written >= MAX_LOG_BYTES {
        rotate_open_log(state);
    }
    let Some(file) = state.file.as_mut() else {
        return;
    };
    if file.write_all(line.as_bytes()).is_ok() {
        state.written += line.len() as u64;
    }
}

/// Schließt die Datei, schiebt die Rotation durch und öffnet eine neue `verwalter.log`.
fn rotate_open_log(state: &mut LogState) {
    state.file = None;
    rotate_files(&state.folder, LOG_STEM, LOG_KEPT_FILES);
    state.file = open_append(&log_path(&state.folder, LOG_STEM)).ok();
    state.written = 0;
}

fn rotate_if_full(folder: &Path, stem: &str, kept: u32) {
    let size = fs::metadata(log_path(folder, stem)).map_or(0, |meta| meta.len());
    if size >= MAX_LOG_BYTES {
        rotate_files(folder, stem, kept);
    }
}

/// `<stem>.log` wird zu `<stem>.1.log`, dieses zu `<stem>.2.log` usw.; die Datei über `kept` hinaus fällt weg.
fn rotate_files(folder: &Path, stem: &str, kept: u32) {
    let oldest = numbered_path(folder, stem, kept);
    let _ = fs::remove_file(&oldest);
    for index in (1..kept).rev() {
        let _ = fs::rename(
            numbered_path(folder, stem, index),
            numbered_path(folder, stem, index + 1),
        );
    }
    let _ = fs::rename(log_path(folder, stem), numbered_path(folder, stem, 1));
}

fn log_path(folder: &Path, stem: &str) -> PathBuf {
    folder.join(format!("{stem}.log"))
}

fn numbered_path(folder: &Path, stem: &str, index: u32) -> PathBuf {
    folder.join(format!("{stem}.{index}.log"))
}

fn open_append(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

/// Danach schreibt jedes `eprintln!` des Prozesses nach `stderr.log`.
#[cfg(windows)]
fn redirect_stderr_to_file(folder: &Path) {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};

    rotate_if_full(folder, STDERR_STEM, STDERR_KEPT_FILES);
    let file = match open_append(&log_path(folder, STDERR_STEM)) {
        Ok(file) => file,
        Err(error) => {
            log("start", &format!("stderr.log nicht geöffnet: {error}"));
            return;
        }
    };
    if STDERR_FILE.set(file).is_err() {
        return;
    }
    let Some(file) = STDERR_FILE.get() else {
        return;
    };
    // SAFETY: das Handle gehört `STDERR_FILE`, das bis zum Prozessende lebt; `SetStdHandle` merkt
    // sich nur den Wert.
    let redirected = unsafe { SetStdHandle(STD_ERROR_HANDLE, file.as_raw_handle()) };
    if redirected == 0 {
        log("start", "Fehlerausgabe nicht umgeleitet");
    }
}

/// Auf anderen Systemen wirkungslos.
#[cfg(not(windows))]
fn redirect_stderr_to_file(_folder: &Path) {}
