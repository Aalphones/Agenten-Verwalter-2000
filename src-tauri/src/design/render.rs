//! Die Prüf-Ansicht: lädt eine Entwurfsseite in fester Breite in einer versteckten WebView2 des
//! Verwalters, lässt `pruefung.js` laufen und macht ein Bild. Der Weg über Chrome headless
//! (`werkzeuge/pruefe.py` der Bibliothek) bleibt das Terminal-Werkzeug; warum die WebView2 hier
//! gewinnt, steht in ADR 090.
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

/// Länger wartet die Prüfung nicht auf das Ergebnis.
pub const TIMEOUT: Duration = Duration::from_secs(15);
/// Abstand der Nachfragen, ob `pruefung.js` fertig ist (es startet 500 ms nach `load`).
const POLL: Duration = Duration::from_millis(100);

/// Was geprüft wird.
pub struct CheckInput<'a> {
    /// Entwurfsordner; `_baukasten/` muss darin relativ auflösen.
    pub folder: &'a Path,
    /// Seite im Ordner, Trenner `/`.
    pub file: &'a str,
    pub width: u32,
    pub height: u32,
    /// `hell` oder `dunkel`.
    pub theme: &'a str,
    /// Inhalt einer `pruefregeln.json` (Optionen von `pruefung.js`).
    pub rules_json: &'a str,
    /// Inhalt von `baukasten/kit/pruefung.js`.
    pub script: &'a str,
    /// Weitere Teile der Adresse nach `thema=…`, ohne `?` (z. B. `variante=leer`); darf leer sein.
    pub extra_query: &'a str,
}

/// Das Ergebnis eines Laufs.
pub struct RenderOutcome {
    /// `window.__uiPruefung`: `{regeln, befunde, menge}`.
    pub report: Value,
    /// `window.innerWidth` im Lauf.
    pub inner_width: u32,
    /// Bild der Seite; `None`, wenn der Weg keines lieferte.
    pub png: Option<Vec<u8>>,
    pub millis: u64,
}

/// Anzahl verschiedener Farben im Bild, gezählt bis `limit` (dann Abbruch). Fehler beim
/// Lesen zählen als 0.
pub fn distinct_colors(png: &[u8], limit: usize) -> usize {
    let mut reader = match png::Decoder::new(png).read_info() {
        Ok(reader) => reader,
        Err(_) => return 0,
    };
    let mut buffer = vec![0u8; reader.output_buffer_size()];
    let Ok(info) = reader.next_frame(&mut buffer) else {
        return 0;
    };
    let step = info.color_type.samples() * (info.bit_depth as usize / 8).max(1);
    let mut seen: Vec<&[u8]> = Vec::new();
    for pixel in buffer[..info.buffer_size()].chunks_exact(step) {
        if !seen.contains(&pixel) {
            seen.push(pixel);
            if seen.len() >= limit {
                break;
            }
        }
    }
    seen.len()
}

/// Init-Skript für die WebView2: Optionen, Thema, dann `pruefung.js`, das sich 500 ms nach `load`
/// selbst startet.
fn init_script(theme: &str, rules_json: &str, script: &str) -> String {
    let attribute = if theme == "dunkel" { "dark" } else { "light" };
    let rules = if rules_json.trim().is_empty() {
        "{}"
    } else {
        rules_json
    };
    format!(
        "window.__uiPruefRegeln = {rules};\n\
         (function () {{ var set = function () {{ try {{ document.documentElement.setAttribute('data-theme', '{attribute}'); }} catch (e) {{}} }}; set(); document.addEventListener('DOMContentLoaded', set); }})();\n\
         {script}\n"
    )
}

#[cfg(windows)]
pub use webview::check_webview;

/// Ohne WebView2 gibt es keine Prüf-Ansicht im Verwalter.
#[cfg(not(windows))]
pub fn check_webview(
    _app: &tauri::AppHandle,
    _input: &CheckInput,
) -> Result<RenderOutcome, String> {
    Err("Die Prüf-Ansicht über WebView2 gibt es nur unter Windows".to_owned())
}

#[cfg(windows)]
mod webview {
    use std::ffi::c_void;
    use std::sync::mpsc;
    use std::time::Instant;

    use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
    use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG;
    use webview2_com::{CapturePreviewCompletedHandler, ExecuteScriptCompletedHandler};
    use windows::Win32::Foundation::E_POINTER;
    use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
    use windows::Win32::UI::Shell::SHCreateMemStream;
    use windows::core::HSTRING;

    use super::{CheckInput, POLL, RenderOutcome, TIMEOUT, init_script};
    use crate::artifacts::server::ArtifactServer;
    use crate::design::DesignFolders;

    /// Schließt das Fenster auf jedem Weg.
    struct Closing(WebviewWindow);

    impl Drop for Closing {
        fn drop(&mut self) {
            let _ = self.0.destroy();
        }
    }

    /// Prüft `input.file` in einer versteckten WebView2 der Größe `width × height`. Nicht auf dem
    /// Haupt-Thread aufrufen: das Fenster entsteht dort, der Aufrufer wartet.
    pub fn check_webview(app: &AppHandle, input: &CheckInput) -> Result<RenderOutcome, String> {
        let started = Instant::now();
        let folders = app
            .try_state::<DesignFolders>()
            .ok_or("Entwurfsordner nicht bereit")?;
        let server = app
            .try_state::<ArtifactServer>()
            .ok_or(crate::artifacts::server::SERVER_MISSING)?;
        let handle = folders.register(input.folder)?;
        let query = if input.extra_query.is_empty() {
            format!("thema={}", input.theme)
        } else {
            format!("thema={}&{}", input.theme, input.extra_query)
        };
        let url: tauri::Url = server
            .design_url(&handle, input.file, &query)
            .parse()
            .map_err(|error| format!("Adresse unlesbar: {error}"))?;
        let label = format!("design-pruefung-{}", uuid::Uuid::new_v4().simple());
        let window = WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
            .visible(false)
            .focused(false)
            .skip_taskbar(true)
            .inner_size(f64::from(input.width), f64::from(input.height))
            .initialization_script(init_script(input.theme, input.rules_json, input.script))
            .build()
            .map_err(|error| format!("Fenster nicht angelegt: {error}"))?;
        let window = Closing(window);

        let probe =
            "({w: window.innerWidth, h: window.innerHeight, r: window.__uiPruefung || null})";
        let (report, inner_width) = loop {
            let answer = execute(&window.0, probe)?;
            if let Some(report) = answer.get("r").filter(|report| !report.is_null()) {
                let width = answer
                    .get("w")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0);
                break (report.clone(), u32::try_from(width).unwrap_or(0));
            }
            if started.elapsed() > TIMEOUT {
                return Err(
                    "Zeitlimit: die Seite hat nicht geprüft (lädt nicht oder Skriptfehler)"
                        .to_owned(),
                );
            }
            std::thread::sleep(POLL);
        };
        let png = capture(&window.0).map(Some)?;
        Ok(RenderOutcome {
            report,
            inner_width,
            png,
            millis: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        })
    }

    /// Führt `script` in der Seite aus und gibt das JSON seines Werts zurück.
    fn execute(window: &WebviewWindow, script: &str) -> Result<serde_json::Value, String> {
        let (sender, receiver) = mpsc::channel::<Result<String, String>>();
        let script = script.to_owned();
        window
            .with_webview(move |webview| {
                let failed = sender.clone();
                let result = (|| -> windows::core::Result<()> {
                    // SAFETY: Aufruf auf dem UI-Thread, der Controller gehört dem Fenster.
                    unsafe {
                        let core = webview.controller().CoreWebView2()?;
                        let handler =
                            ExecuteScriptCompletedHandler::create(Box::new(move |status, text| {
                                let _ = sender
                                    .send(status.map(|()| text).map_err(|error| error.to_string()));
                                Ok(())
                            }));
                        core.ExecuteScript(&HSTRING::from(script), &handler)
                    }
                })();
                if let Err(error) = result {
                    let _ = failed.send(Err(error.to_string()));
                }
            })
            .map_err(|error| format!("Fenster nicht erreichbar: {error}"))?;
        let text = receiver
            .recv_timeout(TIMEOUT)
            .map_err(|_| "Zeitlimit beim Ausführen des Skripts".to_owned())??;
        serde_json::from_str(&text).map_err(|error| format!("Antwort unlesbar: {error}"))
    }

    /// Bild der Seite als PNG über `CapturePreview`.
    fn capture(window: &WebviewWindow) -> Result<Vec<u8>, String> {
        let (sender, receiver) = mpsc::channel::<Result<Vec<u8>, String>>();
        window
            .with_webview(move |webview| {
                let failed = sender.clone();
                let result = (|| -> windows::core::Result<()> {
                    // SAFETY: Aufruf auf dem UI-Thread, der Controller gehört dem Fenster.
                    unsafe {
                        let core = webview.controller().CoreWebView2()?;
                        let stream = SHCreateMemStream(None)
                            .ok_or_else(|| windows::core::Error::from(E_POINTER))?;
                        let reader = stream.clone();
                        let handler =
                            CapturePreviewCompletedHandler::create(Box::new(move |status| {
                                let bytes = status
                                    .map_err(|error| error.to_string())
                                    .and_then(|()| read_stream(&reader));
                                let _ = sender.send(bytes);
                                Ok(())
                            }));
                        core.CapturePreview(
                            COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                            &stream,
                            &handler,
                        )
                    }
                })();
                if let Err(error) = result {
                    let _ = failed.send(Err(error.to_string()));
                }
            })
            .map_err(|error| format!("Fenster nicht erreichbar: {error}"))?;
        receiver
            .recv_timeout(TIMEOUT)
            .map_err(|_| "Zeitlimit beim Bild".to_owned())?
    }

    /// Den ganzen Inhalt eines Datenstroms lesen.
    fn read_stream(stream: &IStream) -> Result<Vec<u8>, String> {
        // SAFETY: `stream` ist ein lebender Speicherstrom; Puffer und Länge passen zusammen.
        unsafe {
            stream
                .Seek(0, STREAM_SEEK_SET, None)
                .map_err(|error| error.to_string())?;
            let mut stat = STATSTG::default();
            stream
                .Stat(&mut stat, STATFLAG_NONAME)
                .map_err(|error| error.to_string())?;
            let size = usize::try_from(stat.cbSize).map_err(|error| error.to_string())?;
            let mut bytes = vec![0u8; size];
            let mut read = 0u32;
            let length = u32::try_from(size).map_err(|error| error.to_string())?;
            stream
                .Read(bytes.as_mut_ptr().cast::<c_void>(), length, Some(&mut read))
                .ok()
                .map_err(|error| error.to_string())?;
            bytes.truncate(read as usize);
            Ok(bytes)
        }
    }
}

/// Kurzfassung eines Berichts: Zahl der Befunde und verschiedene Regeln, sortiert.
pub fn summarize(report: &Value) -> (usize, Vec<u64>) {
    let findings = report
        .get("befunde")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let mut rules: Vec<u64> = findings
        .iter()
        .filter_map(|finding| finding.get("regel").and_then(Value::as_u64))
        .collect();
    rules.sort_unstable();
    rules.dedup();
    (findings.len(), rules)
}

/// Stellt die Eingaben eines Laufs als Zeile für den Probe-Bericht dar.
pub fn describe(way: &str, input: &CheckInput, outcome: &RenderOutcome) -> String {
    let (count, rules) = summarize(&outcome.report);
    let colors = outcome
        .png
        .as_deref()
        .map_or(0, |png| distinct_colors(png, 64));
    json!({
        "weg": way,
        "datei": input.file,
        "breite": input.width,
        "thema": input.theme,
        "innerWidth": outcome.inner_width,
        "ms": outcome.millis,
        "befunde": count,
        "regeln": rules.len(),
        "regelnummern": rules,
        "bildBytes": outcome.png.as_ref().map_or(0, Vec::len),
        "farben": colors,
    })
    .to_string()
}
