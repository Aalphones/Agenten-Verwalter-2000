//! Probe der Prüf-Ansicht (ADR 090): Läufe über die versteckte WebView2 mit Zeit, Breite,
//! Befunden und Bild je Lauf (die Chrome-Gegenmessung steht im ADR). Aufrufer: der Debug-Befehl `design_render_probe`
//! und das Beispiel `design-probe`.
use std::fs;
use std::path::Path;

use tauri::AppHandle;

use super::render::{self, CheckInput};

/// Seiten der Probe: Anzeigename, Ort unter `_vault/design/`.
const CASES: [(&str, &str); 2] = [
    ("schlecht", "werkzeuge/testfaelle/schlecht.html"),
    ("liste-detail", "muster/liste-detail/liste-detail.html"),
];
const SIZES: [(u32, u32); 2] = [(390, 844), (1440, 900)];
const THEMES: [&str; 2] = ["hell", "dunkel"];
const RULES: &str = r#"{"grenzen":{"css":60,"skript":150}}"#;
/// Was der Kopiersatz einer Vorlage nicht enthält (Plan „Design-Baukasten“, Kontrakt).
const NOT_COPIED: [&str; 5] = [
    "galerie.html",
    "galerie",
    "preview.png",
    "manifest.yaml",
    "pruefung.js",
];

/// Führt alle Läufe aus; schreibt die Bilder nach `out_dir` und gibt je Lauf eine JSON-Zeile
/// zurück. `design_dir` ist `<Bibliothek>/_vault/design`.
pub fn run(app: &AppHandle, design_dir: &Path, out_dir: &Path) -> Result<String, String> {
    fs::create_dir_all(out_dir).map_err(|error| error.to_string())?;
    let script = fs::read_to_string(design_dir.join("baukasten/kit/pruefung.js"))
        .map_err(|error| format!("pruefung.js nicht lesbar: {error}"))?;
    let work = out_dir.join("ordner");
    let mut lines: Vec<String> = Vec::new();
    for (name, source) in CASES {
        let folder = work.join(name);
        prepare_folder(design_dir, source, &folder)?;
        let file = Path::new(source)
            .file_name()
            .and_then(|file| file.to_str())
            .ok_or("Dateiname unlesbar")?;
        for (width, height) in SIZES {
            for theme in THEMES {
                let input = CheckInput {
                    folder: &folder,
                    file,
                    width,
                    height,
                    theme,
                    rules_json: RULES,
                    script: &script,
                };
                match render::check_webview(app, &input) {
                    Ok(outcome) => {
                        lines.push(render::describe("webview2", &input, &outcome));
                        if let Some(png) = &outcome.png {
                            let target = out_dir.join(format!("webview2-{name}-{width}-{theme}.png"));
                            fs::write(&target, png).map_err(|error| error.to_string())?;
                        }
                    }
                    Err(error) => lines.push(format!(
                        "{{\"weg\":\"webview2\",\"datei\":\"{name}\",\"breite\":{width},\"thema\":\"{theme}\",\"fehler\":{}}}",
                        serde_json::Value::String(error)
                    )),
                }
            }
        }
    }
    let text = lines.join("\n");
    fs::write(out_dir.join("probe.jsonl"), &text).map_err(|error| error.to_string())?;
    Ok(text)
}

/// Legt Seite und `_baukasten/` (Kopiersatz) in `folder` an.
fn prepare_folder(design_dir: &Path, source: &str, folder: &Path) -> Result<(), String> {
    let _ = fs::remove_dir_all(folder);
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let page = design_dir.join(source);
    let name = page.file_name().ok_or("Dateiname fehlt")?;
    fs::copy(&page, folder.join(name)).map_err(|error| format!("{}: {error}", page.display()))?;
    copy_tree(&design_dir.join("baukasten"), &folder.join("_baukasten"))
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|error| error.to_string())?;
    for entry in fs::read_dir(from)
        .map_err(|error| error.to_string())?
        .flatten()
    {
        let name = entry.file_name();
        if NOT_COPIED.contains(&name.to_string_lossy().as_ref()) {
            continue;
        }
        let target = to.join(&name);
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target).map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}
