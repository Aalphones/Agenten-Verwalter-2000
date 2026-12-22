//! Zugriff auf die WebView2 des Hauptfensters: Handler für `ProcessFailed` und rohes `Navigate`
//! für den Test-Auslöser. Muster: `design/render.rs`.
use std::sync::mpsc::Sender;

use tauri::WebviewWindow;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE,
    COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED, COREWEBVIEW2_PROCESS_FAILED_REASON,
    ICoreWebView2, ICoreWebView2ProcessFailedEventArgs, ICoreWebView2ProcessFailedEventArgs2,
};
use webview2_com::ProcessFailedEventHandler;
use windows::core::{HSTRING, Interface};

use super::RecoveryKind;
use crate::diagnostics;

/// Hängt am Fenster den Handler für `ProcessFailed` ein. Der Handler liest nur die Ereignisdaten,
/// schreibt eine Zeile ins Protokoll und meldet Renderer- und Browser-Ausfälle an `sender`.
pub fn attach(window: &WebviewWindow, sender: Sender<RecoveryKind>) -> Result<(), String> {
    window
        .with_webview(move |webview| {
            let handler = ProcessFailedEventHandler::create(Box::new(
                move |_core: Option<ICoreWebView2>,
                      args: Option<ICoreWebView2ProcessFailedEventArgs>| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    if let Some(kind) = log_failure(&args) {
                        let _ = sender.send(kind);
                    }
                    Ok(())
                },
            ));
            let mut token: i64 = 0;
            // SAFETY: Aufruf auf dem UI-Thread, der Controller gehört dem Fenster.
            let result = unsafe {
                webview
                    .controller()
                    .CoreWebView2()
                    .and_then(|core| core.add_ProcessFailed(&handler, &mut token))
            };
            if let Err(error) = result {
                diagnostics::log("anzeige", &format!("Handler nicht eingehängt: {error}"));
            }
        })
        .map_err(|error| format!("Fenster nicht erreichbar: {error}"))
}

/// Lenkt die WebView2 direkt auf `url`, an Tauri vorbei (`edge://`-Adressen).
pub fn navigate_raw(window: &WebviewWindow, url: &str) -> Result<(), String> {
    let url = url.to_owned();
    window
        .with_webview(move |webview| {
            // SAFETY: Aufruf auf dem UI-Thread, der Controller gehört dem Fenster.
            let result = unsafe {
                webview
                    .controller()
                    .CoreWebView2()
                    .and_then(|core| core.Navigate(&HSTRING::from(url)))
            };
            if let Err(error) = result {
                diagnostics::log("anzeige", &format!("Test-Auslöser gescheitert: {error}"));
            }
        })
        .map_err(|error| format!("Fenster nicht erreichbar: {error}"))
}

/// Schreibt die Zeile zum Ausfall und gibt zurück, was der Faden `ui-recovery` daraus macht.
fn log_failure(args: &ICoreWebView2ProcessFailedEventArgs) -> Option<RecoveryKind> {
    let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
    // SAFETY: liest nur die Ereignisdaten, die WebView2 für diesen Aufruf liefert.
    if let Err(error) = unsafe { args.ProcessFailedKind(&mut kind) } {
        diagnostics::log(
            "anzeige",
            &format!("Prozess ausgefallen, Art unlesbar: {error}"),
        );
        return None;
    }
    let mut line = format!("Prozess ausgefallen: {}", kind_name(kind));
    if let Ok(details) = args.cast::<ICoreWebView2ProcessFailedEventArgs2>() {
        let mut reason = COREWEBVIEW2_PROCESS_FAILED_REASON::default();
        let mut exit_code: i32 = 0;
        // SAFETY: wie oben, nur Lesen der Ereignisdaten.
        let read = unsafe {
            details
                .Reason(&mut reason)
                .and_then(|()| details.ExitCode(&mut exit_code))
        };
        if read.is_ok() {
            line.push_str(&format!(
                ", Grund {}, Exit-Code 0x{:08x}",
                reason.0, exit_code as u32
            ));
        }
    }
    diagnostics::log("anzeige", &line);
    if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
        Some(RecoveryKind::Renderer)
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
        Some(RecoveryKind::Browser)
    } else {
        None
    }
}

fn kind_name(kind: COREWEBVIEW2_PROCESS_FAILED_KIND) -> String {
    let name = match kind {
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => "BROWSER_PROCESS_EXITED",
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => "RENDER_PROCESS_EXITED",
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE => {
            "RENDER_PROCESS_UNRESPONSIVE"
        }
        COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED => {
            "FRAME_RENDER_PROCESS_EXITED"
        }
        COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED => "GPU_PROCESS_EXITED",
        COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED => "UTILITY_PROCESS_EXITED",
        other => return format!("Art {}", other.0),
    };
    name.to_owned()
}
