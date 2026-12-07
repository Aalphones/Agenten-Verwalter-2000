//! `design_check`: läuft die Prüf-Ansicht (ADR 090) je Breite und Thema und bündelt die Befunde zu
//! kurzen Zeilen. Gleiche Regel, gleicher Selektor und gleicher Satz stehen einmal, mit der Liste
//! der Breiten und Themen, in denen sie auftraten.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::AppHandle;

use super::render::{self, CheckInput};

/// So viele Befund-Zeilen stehen im Ergebnis; der Rest wird gezählt.
pub const MAX_LINES: usize = 40;
const DEFAULT_WIDTHS: [u32; 4] = [390, 860, 1366, 1440];
const DEFAULT_HEIGHT: u32 = 900;
const DEFAULT_THEMES: [&str; 2] = ["hell", "dunkel"];

/// Breiten, Höhe und Themen eines Laufs; Inhalt einer `pruefregeln.json` oder die Vorgaben.
pub struct Rules {
    pub widths: Vec<u32>,
    pub height: u32,
    pub themes: Vec<String>,
    /// Der Text, den `pruefung.js` als `window.__uiPruefRegeln` bekommt.
    pub raw: String,
}

impl Rules {
    pub fn parse(raw: Option<&str>) -> Result<Self, String> {
        let raw = raw.unwrap_or_default().trim().to_owned();
        let value: Value = if raw.is_empty() {
            Value::Object(serde_json::Map::new())
        } else {
            serde_json::from_str(&raw)
                .map_err(|error| format!("pruefregeln.json ist kein gültiges JSON: {error}"))?
        };
        let widths: Vec<u32> = value
            .get("breiten")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Value::as_u64)
                    .filter_map(|width| u32::try_from(width).ok())
                    .collect()
            })
            .filter(|list: &Vec<u32>| !list.is_empty())
            .unwrap_or_else(|| DEFAULT_WIDTHS.to_vec());
        let themes: Vec<String> = value
            .get("themen")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Value::as_str)
                    .filter(|theme| *theme == "hell" || *theme == "dunkel")
                    .map(str::to_owned)
                    .collect()
            })
            .filter(|list: &Vec<String>| !list.is_empty())
            .unwrap_or_else(|| {
                DEFAULT_THEMES
                    .iter()
                    .map(|theme| (*theme).to_owned())
                    .collect()
            });
        let height = value
            .get("hoehe")
            .and_then(Value::as_u64)
            .and_then(|height| u32::try_from(height).ok())
            .unwrap_or(DEFAULT_HEIGHT);
        Ok(Self {
            widths,
            height,
            themes,
            raw,
        })
    }
}

/// Eine Seite, wie der Läufer sie braucht.
pub struct Page<'a> {
    /// Ordner, in dem `_baukasten/` relativ auflöst.
    pub folder: &'a Path,
    /// Seite relativ zum Ordner, Trenner `/`.
    pub file: &'a str,
    /// Anhang der Adresse ohne `?`, z. B. `variante=leer`.
    pub query: &'a str,
    /// Inhalt von `pruefung.js`.
    pub script: &'a str,
}

/// Was ein Lauf über alle Breiten und Themen ergibt.
pub struct Outcome {
    pub lines: Vec<String>,
    pub notes: Vec<String>,
    pub images: Vec<PathBuf>,
    pub css: u64,
    pub script: u64,
    pub version: String,
}

/// Prüft die Seite je Breite × Thema (nacheinander, je Lauf rund 0,9 s). Bilder nur mit
/// `images_dir`; dort heißen sie `<stem>-<breite>-<thema>.png`.
pub fn run(
    app: &AppHandle,
    page: &Page,
    rules: &Rules,
    images_dir: Option<&Path>,
    stem: &str,
) -> Result<Outcome, String> {
    let mut runs: Vec<(u32, String, Value)> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut images: Vec<PathBuf> = Vec::new();
    for width in &rules.widths {
        for theme in &rules.themes {
            let query = if page.query.is_empty() {
                String::new()
            } else {
                page.query.to_owned()
            };
            let input = CheckInput {
                folder: page.folder,
                file: page.file,
                width: *width,
                height: rules.height,
                theme,
                rules_json: &rules.raw,
                script: page.script,
                extra_query: &query,
            };
            let outcome = render::check_webview(app, &input)
                .map_err(|error| format!("Prüfung bei {width} px, {theme}: {error}"))?;
            if outcome.inner_width != *width {
                let note = format!(
                    "Hinweis: Fenster war bei {width} px {} px breit; Befunde zu Breiten gelten für diese.",
                    outcome.inner_width
                );
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
            if let (Some(dir), Some(png)) = (images_dir, &outcome.png) {
                let file = dir.join(format!("{stem}-{width}-{theme}.png"));
                fs::write(&file, png).map_err(|error| {
                    format!("Bild {} nicht geschrieben: {error}", file.display())
                })?;
                images.push(file);
            }
            runs.push((*width, theme.clone(), outcome.report));
        }
    }
    let (lines, css, script, version) = bundle(&runs);
    Ok(Outcome {
        lines,
        notes,
        images,
        css,
        script,
        version,
    })
}

/// Bündelt die Berichte: je (Regel, Selektor, Satz) eine Zeile
/// `R<regel> <breiten> <themen> <selektor> — <satz>`, sortiert nach Regel und Selektor.
/// Dazu die größte Menge CSS und Skript und die Version der Regeln.
fn bundle(runs: &[(u32, String, Value)]) -> (Vec<String>, u64, u64, String) {
    type Key = (u64, String, String);
    let mut grouped: BTreeMap<Key, (Vec<u32>, Vec<String>)> = BTreeMap::new();
    let (mut css, mut script) = (0u64, 0u64);
    let mut version = String::new();
    for (width, theme, report) in runs {
        if version.is_empty() {
            version = match report.get("regeln") {
                Some(Value::String(text)) => text.clone(),
                Some(other) => other.to_string(),
                None => String::new(),
            };
        }
        let amount = |key: &str| {
            report
                .get("menge")
                .and_then(|menge| menge.get(key))
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        css = css.max(amount("css"));
        script = script.max(amount("skript"));
        let findings = report
            .get("befunde")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        for finding in findings {
            let rule = finding.get("regel").and_then(Value::as_u64).unwrap_or(0);
            let text = |key: &str| {
                finding
                    .get(key)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned()
            };
            let entry = grouped
                .entry((rule, text("selektor"), text("satz")))
                .or_default();
            if !entry.0.contains(width) {
                entry.0.push(*width);
            }
            if !entry.1.contains(theme) {
                entry.1.push(theme.clone());
            }
        }
    }
    let lines = grouped
        .into_iter()
        .map(|((rule, selector, sentence), (mut widths, themes))| {
            widths.sort_unstable();
            let widths: Vec<String> = widths.iter().map(u32::to_string).collect();
            let selector = if selector.is_empty() {
                "-"
            } else {
                selector.as_str()
            };
            format!(
                "R{rule} {} {} {selector} — {sentence}",
                widths.join(","),
                themes.join(",")
            )
        })
        .collect();
    (lines, css, script, version)
}
