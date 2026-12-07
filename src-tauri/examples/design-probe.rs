//! Probe der Prüf-Ansicht (ADR 090) ohne die App und ohne ihre Datenbank: öffnet ein eigenes
//! Tauri-Fenster, startet den Artefakt-Server und fährt `design::probe::run` (versteckte WebView2).
//! Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example design-probe -- <design-Ordner> <Ausgabe-Ordner>`
//! (`<design-Ordner>` = `<Bibliothek>/_vault/design`). Schreibt Bilder und `probe.jsonl` in den
//! Ausgabe-Ordner und gibt je Lauf eine JSON-Zeile aus.
use std::env;
use std::path::PathBuf;
use std::thread;

use tauri::Manager;
use verwalter_lib::artifacts::server;
use verwalter_lib::design::{DesignFolders, probe};

fn main() {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let (Some(design), Some(out)) = (arguments.first(), arguments.get(1)) else {
        eprintln!("Aufruf: design-probe <design-Ordner> <Ausgabe-Ordner>");
        std::process::exit(2);
    };
    let (design, out) = (PathBuf::from(design), PathBuf::from(out));
    // Dieses Programm trägt keine Symbol-Ressource wie die App; ohne Symbol meldet Tauri sonst
    // einen Fehler und beendet sich.
    let mut context = tauri::generate_context!();
    context.set_default_window_icon(None);
    let result = tauri::Builder::default()
        .setup(move |app| {
            app.manage(DesignFolders::default());
            app.manage(server::start(app.handle().clone())?);
            let handle = app.handle().clone();
            thread::spawn(move || {
                match probe::run(&handle, &design, &out) {
                    Ok(text) => println!("{text}"),
                    Err(error) => eprintln!("Probe gescheitert: {error}"),
                }
                handle.exit(0);
            });
            Ok(())
        })
        .build(context)
        .map(|app| {
            app.run(|_, event| {
                // Das Schließen des letzten Prüf-Fensters beendet sonst das Programm mitten in der Probe.
                if let tauri::RunEvent::ExitRequested {
                    api, code: None, ..
                } = event
                {
                    api.prevent_exit();
                }
            });
        });
    if let Err(error) = result {
        eprintln!("Tauri: {error}");
        std::process::exit(1);
    }
}
