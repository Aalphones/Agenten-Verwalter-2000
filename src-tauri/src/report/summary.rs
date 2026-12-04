//! Das Fazit einer Umsetzung durch Sonnet (ADR 089): die Eingabe aus den geordneten Phasen und die
//! Prüfung der Antwort. Ohne App und ohne Datenbank.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;

use super::mermaid_check;
use super::model::{
    ReportBlock, ReportCode, ReportFigure, ReportFinding, ReportNote, ReportNoteKind, ReportPhase,
    ReportPhaseState, ReportStop, ReportSummary, ReportView, StopWeight, SummaryItem, SummaryTodo,
};
use crate::implementation::now_ms;

pub const SUMMARY_SYSTEM: &str = "Du schreibst das Fazit einer Umsetzung für den Prüfer. Eingabe: je Phase Schlüssel, Titel und Ergebnis, die Stopps (Index, Titel, Gewicht, worauf achten, Schlagzeilen der Notizen), Risiken und Befunde mit Schwere, die Schaubilder als Mermaid und je Repository die geänderten Dateien. Antworte nur nach Schema, in Klartext, und erfinde nichts, was nicht in der Eingabe steht. tldr: genau ein Satz über die ganze Umsetzung. changes: höchstens 8 Verhaltensänderungen, je ein Satz, was sich für Benutzer oder System ändert; sub höchstens ein Halbsatz. todo: alles, was der Prüfer tun oder wissen muss; jedes Risiko und jeder Befund mit Schwere must kommt vor; kind must für einen Befund mit Schwere must, risk für ein Risiko, note für einen Hinweis. check: höchstens 6 Schritte, die der Prüfer in der App ansieht, je ein Satz. decisions: höchstens 5 Entscheidungen; text die Entscheidung, sub der Grund. Jeder Punkt nennt in phaseKey genau den Wert, der in der Eingabe hinter „phaseKey:“ steht (ohne Vorsilbe, ohne Änderung), und, wenn er zu einem Stopp gehört, dessen Index in stop. picture: nur wenn die Eingabe Schaubilder enthält, sonst null: ein Mermaid-Flussdiagramm (flowchart), zusammengesetzt aus den Knoten und Kanten dieser Schaubilder, ohne neue Bauteile und ohne neue Verbindungen; classDef add für Neues und chg für Geändertes; view flow für einen Ablauf, architecture für die Grenzen zwischen Modulen; caption ein Satz; kein Codeblock-Zaun und kein %%{init}%%-Kopf.";

/// Ohne Zeilenumbrüche: der Text geht als ein Argument an die Kommandozeile.
pub const SUMMARY_SCHEMA: &str = concat!(
    r#"{"type":"object","additionalProperties":false,"required":["tldr","changes","todo","check","decisions","picture"],"#,
    r#""properties":{"#,
    r#""tldr":{"type":"string","maxLength":240},"#,
    r#""changes":{"type":"array","maxItems":8,"items":{"type":"object","additionalProperties":false,"required":["text","phaseKey"],"#,
    r#""properties":{"text":{"type":"string","maxLength":200},"sub":{"type":"string","maxLength":120},"phaseKey":{"type":"string"},"stop":{"type":"integer","minimum":0}}}},"#,
    r#""todo":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["text","phaseKey","kind"],"#,
    r#""properties":{"text":{"type":"string","maxLength":200},"sub":{"type":"string","maxLength":120},"phaseKey":{"type":"string"},"stop":{"type":"integer","minimum":0},"kind":{"enum":["must","risk","note"]}}}},"#,
    r#""check":{"type":"array","maxItems":6,"items":{"type":"object","additionalProperties":false,"required":["text","phaseKey"],"#,
    r#""properties":{"text":{"type":"string","maxLength":200},"sub":{"type":"string","maxLength":120},"phaseKey":{"type":"string"},"stop":{"type":"integer","minimum":0}}}},"#,
    r#""decisions":{"type":"array","maxItems":5,"items":{"type":"object","additionalProperties":false,"required":["text","phaseKey"],"#,
    r#""properties":{"text":{"type":"string","maxLength":200},"sub":{"type":"string","maxLength":160},"phaseKey":{"type":"string"},"stop":{"type":"integer","minimum":0}}}},"#,
    r#""picture":{"type":["object","null"],"additionalProperties":false,"required":["view","caption","mermaid"],"#,
    r#""properties":{"view":{"enum":["flow","architecture"]},"caption":{"type":"string","maxLength":200},"mermaid":{"type":"string"}}}}}"#,
);

pub const SUMMARY_TIMEOUT: Duration = Duration::from_secs(180);
const MAX_CHANGES: usize = 8;
const MAX_CHECK: usize = 6;
const MAX_DECISIONS: usize = 5;
/// Ein längerer erster Satz wird gekürzt.
const SENTENCE_MAX_CHARS: usize = 160;
/// Mehr Dateien je Repository nennt die Eingabe nicht einzeln.
const FILES_PER_REPOSITORY: usize = 60;
const EMPTY_TLDR: &str = "Fazit ohne TL;DR";

/// Die geänderten Dateien eines Repositorys für die Eingabe.
pub struct RepoFiles {
    /// `ReportCode.repository_key`.
    pub label: String,
    pub files: Vec<FileChange>,
}

pub struct FileChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
}

/// Die Dateien aus den Code-Blöcken der Stopps, je Repository und Pfad einmal; Zeilen über mehrere
/// Phasen werden addiert. Die Diffs selbst gehen nicht in die Eingabe.
pub fn repo_files(view: &ReportView) -> Vec<RepoFiles> {
    let mut found: BTreeMap<String, BTreeMap<String, (u32, u32)>> = BTreeMap::new();
    for phase in view
        .phases
        .iter()
        .filter(|phase: &&ReportPhase| is_listed(phase))
    {
        for code in phase.stops.iter().flat_map(codes_of) {
            let counts = found
                .entry(code.repository_key.clone())
                .or_default()
                .entry(code.path.clone())
                .or_default();
            counts.0 += code.added;
            counts.1 += code.removed;
        }
    }
    found
        .into_iter()
        .map(
            |(label, files): (String, BTreeMap<String, (u32, u32)>)| RepoFiles {
                label,
                files: files
                    .into_iter()
                    .map(
                        |(path, (added, removed)): (String, (u32, u32))| FileChange {
                            path,
                            added,
                            removed,
                        },
                    )
                    .collect(),
            },
        )
        .collect()
}

/// Die Eingabe an Sonnet: je begonnener Phase ein Abschnitt, dahinter die Dateien. Ohne Patchs.
pub fn summary_input(view: &ReportView, files: &[RepoFiles]) -> String {
    let mut sections: Vec<String> = view
        .phases
        .iter()
        .filter(|phase: &&ReportPhase| is_listed(phase))
        .map(phase_section)
        .collect();
    sections.push(files_section(files));
    sections.join("\n\n")
}

/// Die Antwort von Sonnet gegen den Bericht: ein Punkt mit unbekannter Phase oder unbekanntem
/// Stopp fällt weg, das Fazit bleibt. Ohne TL;DR ist es gescheitert.
pub fn check(answer: ReportSummary, view: &ReportView) -> Result<ReportSummary, String> {
    let tldr = answer.tldr.trim().to_owned();
    if tldr.is_empty() {
        return Err(EMPTY_TLDR.to_owned());
    }
    let stops = known_stops(view);
    let has_figures = view
        .phases
        .iter()
        .any(|phase: &ReportPhase| !phase.figures.is_empty());
    let picture = answer.picture.filter(|picture| {
        has_figures
            && !picture.mermaid.trim().is_empty()
            && mermaid_check::problems(&picture.mermaid).is_empty()
    });
    Ok(ReportSummary {
        tldr,
        changes: kept_items(answer.changes, &stops, MAX_CHANGES),
        todo: kept_todos(answer.todo, &stops),
        check: kept_items(answer.check, &stops, MAX_CHECK),
        decisions: kept_items(answer.decisions, &stops, MAX_DECISIONS),
        picture,
        at: now_ms(),
    })
}

/// Phase → Indizes ihrer Stopps, für die Phasen der Eingabe.
fn known_stops(view: &ReportView) -> HashMap<&str, HashSet<u32>> {
    view.phases
        .iter()
        .filter(|phase: &&ReportPhase| is_listed(phase))
        .map(|phase: &ReportPhase| {
            let indices: HashSet<u32> = phase
                .stops
                .iter()
                .map(|stop: &ReportStop| stop.index)
                .collect();
            (phase.key.as_str(), indices)
        })
        .collect()
}

fn is_valid(phase_key: &str, stop: Option<u32>, stops: &HashMap<&str, HashSet<u32>>) -> bool {
    let Some(indices) = stops.get(phase_key) else {
        return false;
    };
    stop.is_none_or(|index: u32| indices.contains(&index))
}

fn kept_items(
    items: Vec<SummaryItem>,
    stops: &HashMap<&str, HashSet<u32>>,
    limit: usize,
) -> Vec<SummaryItem> {
    items
        .into_iter()
        .filter(|item: &SummaryItem| {
            !item.text.trim().is_empty() && is_valid(&item.phase_key, item.stop, stops)
        })
        .take(limit)
        .collect()
}

fn kept_todos(items: Vec<SummaryTodo>, stops: &HashMap<&str, HashSet<u32>>) -> Vec<SummaryTodo> {
    items
        .into_iter()
        .filter(|item: &SummaryTodo| {
            !item.text.trim().is_empty() && is_valid(&item.phase_key, item.stop, stops)
        })
        .collect()
}

/// Eine Phase, die schon etwas zu berichten hat.
fn is_listed(phase: &ReportPhase) -> bool {
    phase.state != ReportPhaseState::NotStarted
}

fn codes_of(stop: &ReportStop) -> impl Iterator<Item = &ReportCode> {
    stop.blocks
        .iter()
        .filter_map(|block: &ReportBlock| match block {
            ReportBlock::Code(code) => Some(code),
            ReportBlock::Figure(_) => None,
        })
}

fn phase_section(phase: &ReportPhase) -> String {
    let mut lines: Vec<String> = vec![format!(
        "## Phase · phaseKey: {} · Titel: {}",
        phase.key, phase.title
    )];
    if let Some(result) = &phase.result {
        lines.push(format!("Ergebnis: {}", one_line(result)));
    }
    for stop in &phase.stops {
        lines.extend(stop_lines(stop));
    }
    if let Some(review) = &phase.review {
        for finding in &review.open {
            lines.push(finding_line(finding));
        }
        if !review.resolved.is_empty() {
            lines.push(format!("Befunde behoben: {}", review.resolved.len()));
        }
    }
    for figure in &phase.figures {
        lines.extend(figure_lines(figure));
    }
    lines.join("\n")
}

fn stop_lines(stop: &ReportStop) -> Vec<String> {
    let weight = match stop.weight {
        Some(StopWeight::Check) => "check",
        Some(StopWeight::Routine) => "routine",
        None => "ohne Gewicht",
    };
    let mut lines: Vec<String> = vec![format!(
        "### Stopp {} · {} ({weight})",
        stop.index, stop.title
    )];
    if let Some(look) = &stop.look {
        lines.push(format!("Worauf achten: {}", one_line(look)));
    }
    if let Some(lead) = &stop.lead {
        lines.push(format!("- {}", first_sentence(&lead.text)));
    }
    for note in stop
        .blocks
        .iter()
        .flat_map(|block: &ReportBlock| match block {
            ReportBlock::Code(code) => code.notes.iter().collect(),
            ReportBlock::Figure(_) => Vec::new(),
        })
    {
        if note.kind != ReportNoteKind::Mutant {
            lines.push(note_line(note));
        }
    }
    lines
}

/// `- [Risiko] Schlagzeile`; ohne Schlagzeile der erste Satz.
fn note_line(note: &ReportNote) -> String {
    let headline = note
        .headline
        .as_deref()
        .map_or_else(|| first_sentence(&note.text), one_line);
    match note.kind {
        ReportNoteKind::Risk => format!("- Risiko: {headline}"),
        ReportNoteKind::Finding => format!("- Befund: {headline}"),
        ReportNoteKind::Why | ReportNoteKind::Mutant => format!("- {headline}"),
    }
}

fn finding_line(finding: &ReportFinding) -> String {
    let headline = finding
        .headline
        .as_deref()
        .map_or_else(|| first_sentence(&finding.text), one_line);
    let severity = finding
        .severity
        .and_then(|severity| serde_json::to_value(severity).ok())
        .and_then(|value: serde_json::Value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "ohne Schwere".to_owned());
    let stop = finding
        .stop
        .map_or_else(String::new, |index: u32| format!(" (Stopp {index})"));
    format!("Befund [{severity}]{stop}: {headline}")
}

fn figure_lines(figure: &ReportFigure) -> Vec<String> {
    let Some(mermaid) = &figure.mermaid else {
        return Vec::new();
    };
    vec![
        format!("Schaubild: {}", one_line(&figure.caption)),
        "```mermaid".to_owned(),
        mermaid.trim_end().to_owned(),
        "```".to_owned(),
    ]
}

fn files_section(files: &[RepoFiles]) -> String {
    let mut lines: Vec<String> = vec!["## Geänderte Dateien".to_owned()];
    for repository in files {
        lines.push(format!("### {}", repository.label));
        for file in repository.files.iter().take(FILES_PER_REPOSITORY) {
            lines.push(format!("{} (+{} −{})", file.path, file.added, file.removed));
        }
        let rest = repository.files.len().saturating_sub(FILES_PER_REPOSITORY);
        if rest > 0 {
            lines.push(format!("… und {rest} weitere"));
        }
    }
    lines.join("\n")
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<&str>>().join(" ")
}

/// Der Text bis zum ersten Satzende, höchstens `SENTENCE_MAX_CHARS` Zeichen.
fn first_sentence(text: &str) -> String {
    let flat = one_line(text);
    let end = flat
        .char_indices()
        .find(|(index, character): &(usize, char)| {
            matches!(character, '.' | '!' | '?')
                && flat[index + character.len_utf8()..]
                    .chars()
                    .next()
                    .is_none_or(char::is_whitespace)
        })
        .map_or(flat.len(), |(index, character): (usize, char)| {
            index + character.len_utf8()
        });
    let sentence = &flat[..end];
    if sentence.chars().count() <= SENTENCE_MAX_CHARS {
        return sentence.to_owned();
    }
    let cut: String = sentence.chars().take(SENTENCE_MAX_CHARS).collect();
    format!("{cut}…")
}
