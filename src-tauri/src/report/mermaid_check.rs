//! Prüft ein eingereichtes Mermaid-Schaubild auf die Schreibfehler, an denen Mermaid scheitert
//! oder die die Farben der App überschreiben. Gemeldet wird nur, was nachweislich bricht; die
//! Oberfläche bessert dieselben Muster beim Zeichnen aus (`src/lib/mermaidCore.ts`), hier lernt der
//! Agent sie beim Einreichen.

const FENCE: &str = "Ohne Codeblock-Zaun (```mermaid … ```) einreichen, nur den Mermaid-Text.";
const INIT: &str = "Keinen %%{init …}%%-Kopf: Farben und Thema setzt der Verwalter.";
const NODE_LABEL: &str =
    "Knotentext mit ( ) [ ] { } oder | in Anführungszeichen setzen: A[\"vault.ts (Baum)\"].";
const EDGE_LABEL: &str =
    "Kantentext mit ( ) [ ] oder { } in Anführungszeichen setzen: A -->|\"liest (live)\"| B.";
const END_NODE: &str =
    "„end“ ist in Flussdiagrammen ein reserviertes Wort; den Knoten anders nennen (z. B. Ende).";
const SEMICOLON: &str =
    "Ein ; im Text einer Nachricht beendet die Anweisung; als #59; schreiben oder weglassen.";

/// Öffnende und schließende Zeichen der Knotenformen, die längeren zuerst.
const SHAPES: [(&str, &str); 10] = [
    ("([", "])"),
    ("[[", "]]"),
    ("[(", ")]"),
    ("((", "))"),
    ("{{", "}}"),
    ("[/", "/]"),
    ("[\\", "\\]"),
    ("[", "]"),
    ("(", ")"),
    ("{", "}"),
];
const FLOW_DIRECTIVES: [&str; 6] = ["classDef", "class", "style", "linkStyle", "click", "%%"];
const SEQUENCE_KEYWORDS: [&str; 22] = [
    "participant",
    "actor",
    "title",
    "autonumber",
    "%%",
    "rect",
    "loop",
    "alt",
    "else",
    "opt",
    "par",
    "and",
    "critical",
    "break",
    "end",
    "box",
    "activate",
    "deactivate",
    "create",
    "destroy",
    "link",
    "links",
];

/// Die Hinweise zu einem Mermaid-Text, je Art höchstens einmal; leer, wenn nichts auffällt.
pub fn problems(code: &str) -> Vec<&'static str> {
    let lines: Vec<&str> = code
        .lines()
        .map(without_marker)
        .filter(|line: &&str| !line.trim().is_empty())
        .collect();
    let mut found: Vec<&'static str> = Vec::new();
    let Some(first) = lines.first() else {
        return found;
    };
    if first.trim_start().starts_with("```") {
        found.push(FENCE);
    }
    if code.contains("%%{") {
        found.push(INIT);
    }
    let kind: &str = lines
        .iter()
        .map(|line: &&str| line.trim())
        .find(|line: &&str| !line.starts_with("```") && !line.starts_with("%%"))
        .and_then(|line: &str| line.split_whitespace().next())
        .unwrap_or_default();
    let mut body = lines
        .iter()
        .skip_while(|line: &&&str| !line.trim_start().starts_with(kind))
        .skip(1);
    match kind {
        "flowchart" | "graph" => {
            for line in body {
                check_flow_line(line, &mut found);
            }
        }
        "sequenceDiagram" if body.any(|line: &&str| has_message_semicolon(line)) => {
            found.push(SEMICOLON);
        }
        _ => {}
    }
    found
}

/// Ohne den Marker der Ansicht Unterschied (`+ `, `- `, `~ ` am Zeilenanfang).
fn without_marker(line: &str) -> &str {
    let trimmed: &str = line.trim_start();
    for marker in ["+ ", "- ", "~ "] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return rest;
        }
    }
    line
}

fn push_once(found: &mut Vec<&'static str>, problem: &'static str) {
    if !found.contains(&problem) {
        found.push(problem);
    }
}

fn needs_quotes(inner: &str) -> bool {
    let trimmed: &str = inner.trim();
    let is_quoted: bool = trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"');
    !is_quoted && trimmed.contains(['(', ')', '[', ']', '{', '}', '|'])
}

/// Hinter dem Ende einer Knotenform folgt Zeilenende, `;`, eine Kante, `&` oder `:::Klasse`.
fn continues_after_shape(rest: &str) -> bool {
    let rest: &str = rest.trim_start();
    rest.is_empty()
        || rest.starts_with([';', '-', '=', '.', '~', '&', '<'])
        || rest.starts_with(":::")
}

fn close_of(line: &str, from: usize, close: &str) -> Option<usize> {
    let mut search: usize = from;
    while let Some(offset) = line.get(search..).and_then(|rest: &str| rest.find(close)) {
        let at: usize = search + offset;
        if continues_after_shape(line.get(at + close.len()..).unwrap_or_default()) {
            return Some(at);
        }
        search = at + 1;
    }
    None
}

/// Eine Zeile eines Flussdiagramms, so gelesen wie `repairFlowLine` in `src/lib/mermaidCore.ts`: Text in
/// Anführungszeichen wird übersprungen, Text zwischen `|…|` ist ein Kantentext.
fn check_flow_line(line: &str, found: &mut Vec<&'static str>) {
    let trimmed: &str = line.trim();
    let is_directive: bool = FLOW_DIRECTIVES.iter().any(|word: &&str| {
        trimmed.split_whitespace().next() == Some(*word) || trimmed.starts_with("%%")
    });
    if is_directive || trimmed.trim_end_matches(';').trim() == "end" {
        return;
    }
    let bytes: &[u8] = line.as_bytes();
    let mut index: usize = 0;
    while index < bytes.len() {
        let byte: u8 = bytes[index];
        if byte == b'"' || byte == b'|' {
            let Some(offset) = line
                .get(index + 1..)
                .and_then(|rest: &str| rest.find(byte as char))
            else {
                return;
            };
            let end: usize = index + 1 + offset;
            if byte == b'|' && needs_quotes(line.get(index + 1..end).unwrap_or_default()) {
                push_once(found, EDGE_LABEL);
            }
            index = end + 1;
            continue;
        }
        let is_word_start: bool = index == 0 || !is_word_byte(bytes[index - 1]);
        if !is_word_start || !is_id_byte(byte) {
            index += 1;
            continue;
        }
        let id_end: usize = bytes[index..]
            .iter()
            .position(|next: &u8| !is_id_byte(*next))
            .map_or(bytes.len(), |length: usize| index + length);
        if line.get(index..id_end) == Some("end") {
            push_once(found, END_NODE);
        }
        index = id_end;
        for (open, close) in SHAPES {
            if !line
                .get(id_end..)
                .is_some_and(|rest: &str| rest.starts_with(open))
            {
                continue;
            }
            let Some(close_at) = close_of(line, id_end + open.len(), close) else {
                continue;
            };
            if needs_quotes(line.get(id_end + open.len()..close_at).unwrap_or_default()) {
                push_once(found, NODE_LABEL);
            }
            index = close_at + close.len();
            break;
        }
    }
}

fn is_id_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Wortzeichen; anders als `\w` in der Oberfläche zählen Bytes jenseits von ASCII mit, damit der
/// Rest eines Worts hinter einem Umlaut nicht als Knoten gilt.
fn is_word_byte(byte: u8) -> bool {
    is_id_byte(byte) || !byte.is_ascii()
}

fn has_message_semicolon(line: &str) -> bool {
    let first_word: &str = line.split_whitespace().next().unwrap_or_default();
    if SEQUENCE_KEYWORDS.contains(&first_word) {
        return false;
    }
    line.split_once(':')
        .is_some_and(|(_, text): (&str, &str)| text.contains(';'))
}
