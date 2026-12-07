//! `design_create`: legt einen Entwurfsordner an — die Seite aus einer Mustervorlage (oder
//! `vorlage.html`) und daneben `_baukasten/` mit dem Kopiersatz. Projekt-Bauteile und ein Theme
//! kommen in der Reihenfolge `tokens.css`, `kit.css`, `projekt/*.css`, `theme.css` in die Seite.
use std::fs;
use std::path::{Path, PathBuf};

use super::copy::{self, SourceFile};

/// Die Seite des Entwurfs und, was in ihrem Ordner dazugehört.
pub struct Page {
    /// Dateiname der Seite im Entwurfsordner.
    pub name: String,
    pub text: String,
    /// Weitere Dateien des Musters (Pfad relativ zum Entwurfsordner und Quelle).
    pub extra: Vec<(String, PathBuf)>,
}

/// Was `run` anlegt.
pub struct CreateInput<'a> {
    pub design_dir: &'a Path,
    pub target: &'a Path,
    pub page: Page,
    pub theme: Option<&'a Path>,
    pub projekt: Option<&'a Path>,
}

/// Die Seite der Bibliothek: ein Muster unter `muster/<name>/` oder `baukasten/vorlage.html`.
pub fn library_page(design_dir: &Path, muster: Option<&str>) -> Result<Page, String> {
    let Some(name) = muster else {
        let file = design_dir.join("baukasten/vorlage.html");
        return Ok(Page {
            name: "vorlage.html".to_owned(),
            text: read_text(&file)?,
            extra: Vec::new(),
        });
    };
    folder_page(&design_dir.join("muster").join(name), name)
}

/// Die Seite eines Musterordners: `<name>.html` und die übrigen Dateien außer `manifest.yaml`.
pub fn folder_page(folder: &Path, name: &str) -> Result<Page, String> {
    let entry = format!("{name}.html");
    let mut files: Vec<SourceFile> = Vec::new();
    copy::walk(folder, "", &mut files, &|rel| rel == "manifest.yaml")?;
    let page = files
        .iter()
        .find(|file| file.rel == entry)
        .ok_or_else(|| format!("Das Muster „{name}“ enthält keine {entry}."))?;
    Ok(Page {
        name: entry,
        text: read_text(&page.path)?,
        extra: files
            .iter()
            .filter(|file| file.rel != page.rel)
            .map(|file| (file.rel.clone(), file.path.clone()))
            .collect(),
    })
}

fn read_text(file: &Path) -> Result<String, String> {
    fs::read_to_string(file).map_err(|error| format!("{} nicht lesbar: {error}", file.display()))
}

/// Legt Seite und `_baukasten/` in `target` an; gibt die angelegten Dateien zurück (relativ).
pub fn run(input: CreateInput) -> Result<Vec<String>, String> {
    let projekt_files = match input.projekt {
        Some(folder) => project_files(folder)?,
        None => Vec::new(),
    };
    let css: Vec<&str> = projekt_files
        .iter()
        .filter(|(name, _)| name.ends_with(".css"))
        .map(|(name, _)| name.as_str())
        .collect();
    let js: Vec<&str> = projekt_files
        .iter()
        .filter(|(name, _)| name.ends_with(".js"))
        .map(|(name, _)| name.as_str())
        .collect();
    let page_text = with_layers(&input.page.text, &css, &js);

    fs::create_dir_all(input.target).map_err(|error| error.to_string())?;
    let mut created: Vec<String> = Vec::new();
    write(
        input.target,
        &input.page.name,
        page_text.as_bytes(),
        &mut created,
    )?;
    for (rel, source) in &input.page.extra {
        let bytes = fs::read(source).map_err(|error| format!("{rel} nicht lesbar: {error}"))?;
        write(input.target, rel, &bytes, &mut created)?;
    }
    for file in copy::kit_files(input.design_dir)? {
        let bytes =
            fs::read(&file.path).map_err(|error| format!("{} nicht lesbar: {error}", file.rel))?;
        write(
            input.target,
            &format!("_baukasten/{}", file.rel),
            &bytes,
            &mut created,
        )?;
    }
    for (name, source) in &projekt_files {
        let bytes = fs::read(source).map_err(|error| format!("{name} nicht lesbar: {error}"))?;
        write(
            input.target,
            &format!("_baukasten/projekt/{name}"),
            &bytes,
            &mut created,
        )?;
    }
    let theme = match input.theme {
        Some(file) => fs::read(file).map_err(|error| format!("theme.css nicht lesbar: {error}"))?,
        None => Vec::new(),
    };
    write(input.target, "_baukasten/theme.css", &theme, &mut created)?;
    Ok(created)
}

fn write(target: &Path, rel: &str, bytes: &[u8], created: &mut Vec<String>) -> Result<(), String> {
    let path = target.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::write(&path, bytes).map_err(|error| format!("{rel} nicht geschrieben: {error}"))?;
    created.push(rel.to_owned());
    Ok(())
}

/// `*.css` und `*.js` im Projekt-Bauteilordner (nicht rekursiv), nach Namen sortiert.
fn project_files(folder: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut files: Vec<(String, PathBuf)> = fs::read_dir(folder)
        .map_err(|error| format!("Projekt-Bauteilordner nicht lesbar: {error}"))?
        .flatten()
        .filter(|entry| entry.path().is_file())
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .filter(|(name, _)| name.ends_with(".css") || name.ends_with(".js"))
        .collect();
    files.sort();
    if files.is_empty() {
        return Err("Der Projekt-Bauteilordner enthält keine .css- oder .js-Dateien.".to_owned());
    }
    Ok(files)
}

/// Bindet Projekt-Stile und Theme in der Reihenfolge `tokens`, `kit`, `projekt/*`, `theme` ein
/// und Projekt-Skripte hinter die Baukasten-Skripte. Ein vorhandener Theme-Verweis wandert hinter
/// die Projekt-Stile. Fehlen die Anker (`_baukasten/kit.css`), bleibt die Seite unverändert.
pub fn with_layers(html: &str, css: &[&str], js: &[&str]) -> String {
    let eol = if html.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = html.lines().map(str::to_owned).collect();
    let has_anchor = lines
        .iter()
        .any(|line| line.contains("_baukasten/kit.css") && line.contains("<link"));
    if has_anchor {
        lines.retain(|line| !(line.contains("_baukasten/theme.css") && line.contains("<link")));
    }
    if let Some(position) = lines
        .iter()
        .position(|line| line.contains("_baukasten/kit.css") && line.contains("<link"))
    {
        let indent: String = lines[position]
            .chars()
            .take_while(|c| c.is_whitespace())
            .collect();
        let mut added: Vec<String> = css
            .iter()
            .map(|name| {
                format!("{indent}<link rel=\"stylesheet\" href=\"_baukasten/projekt/{name}\">")
            })
            .collect();
        added.push(format!(
            "{indent}<link rel=\"stylesheet\" href=\"_baukasten/theme.css\">"
        ));
        for (offset, line) in added.into_iter().enumerate() {
            lines.insert(position + 1 + offset, line);
        }
    }
    if !js.is_empty() {
        let anchor = lines
            .iter()
            .rposition(|line| line.contains("<script src=\"_baukasten/"))
            .or_else(|| {
                lines
                    .iter()
                    .position(|line| line.contains("</body>"))
                    .map(|p| p.saturating_sub(1))
            });
        if let Some(position) = anchor {
            let indent: String = lines[position]
                .chars()
                .take_while(|c| c.is_whitespace())
                .collect();
            for (offset, name) in js.iter().enumerate() {
                lines.insert(
                    position + 1 + offset,
                    format!("{indent}<script src=\"_baukasten/projekt/{name}\"></script>"),
                );
            }
        }
    }
    let mut text = lines.join(eol);
    if html.ends_with('\n') {
        text.push_str(eol);
    }
    text
}
