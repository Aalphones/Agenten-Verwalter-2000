//! Verbrauchsbeleg, Vergleich und Marken als Werkzeuge des Verwalter-MCP-Satzes.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Local;
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::Manager;

use super::cache::ConsumptionCache;
use super::implementation::implementation_receipt;
use super::model::CompareFilter;
use super::model::{RuleInventory, WhatIfRequest};
use super::render;
use crate::commands::consumption::{compare_for_app, validate_mark_date};
use crate::db::{Database, consumption as rows, implementations, sessions};
use crate::mcp_access::tools::{ToolCall, ToolResult, ToolSet, ToolSpec};
use crate::sessions::registry::SessionRegistry;

const RECEIPT: &str = "consumption_receipt";
const COMPARE: &str = "consumption_compare";
const MARK: &str = "consumption_mark";
const QUOTA: &str = "quota_history";
const PROBE: &str = "context_probe";
const WHATIF: &str = "consumption_whatif";
const RULES: &str = "consumption_rules";
const KPIS: &str = "consumption_kpis";
const NO_REGISTRY: &str = "Der Verwalter startet noch";
const NO_DATABASE: &str = "Die Datenbank ist nicht verfügbar";
const OUTSIDE_PROJECT: &str = "Diese Session gehört nicht zu deinem Vorhaben.";
const AMBIGUOUS_SESSION: &str = "Mehrere Sessions tragen diese Nummer im Vorhaben.";
const COMPARE_LIMIT_CHARS: usize = 6000;
const DEFAULT_COMPARE_RANGE_DAYS: u32 = 30;

pub struct ConsumptionTools;

impl ToolSet for ConsumptionTools {
    fn tools(&self) -> Vec<ToolSpec> {
        vec![
            ToolSpec {
                name: RECEIPT,
                description: "Liefert den Verbrauchsbeleg dieser Session, einer Session-Nummer im selben Vorhaben oder einer Umsetzung dort. Kurz ist Standard; voll enthält alle Abschnitte.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "session": { "type": "integer", "minimum": 1, "description": "Session-Nummer im Vorhaben der aufrufenden Session" },
                        "implementation": { "type": "string", "minLength": 1, "description": "ID einer Umsetzung desselben Vorhabens" },
                        "detail": { "type": "string", "enum": ["kurz", "voll"] }
                    },
                    "additionalProperties": false
                }),
            },
            ToolSpec {
                name: COMPARE,
                description: "Vergleicht gespeicherte Kennzahlen, Wochenreihen, Marken und Skill-Größen. Fehlende Session-Zeilen werden im Hintergrund nachgerechnet.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "stage": { "type": "string", "description": "all, stations, Session oder Stationsstufe" },
                        "model": { "type": "string", "description": "Modellfamilie, zum Beispiel opus oder sonnet" },
                        "range_days": { "type": "integer", "minimum": 1 }
                    },
                    "additionalProperties": false
                }),
            },
            ToolSpec {
                name: MARK,
                description: "Setzt eine Verbrauchsmarke für heute oder ein Datum im ISO-Format und ordnet sie der aufrufenden Session zu.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "label": { "type": "string", "minLength": 1, "maxLength": 200 },
                        "date": { "type": "string", "pattern": "^\\d{4}-\\d{2}-\\d{2}$", "description": "YYYY-MM-DD; ohne Angabe heute" }
                    },
                    "required": ["label"],
                    "additionalProperties": false
                }),
            },
            ToolSpec {
                name: QUOTA,
                description: "Zeigt die Kosten je fünfstündigem Kontingentfenster und den Wochenverlauf.",
                input_schema: json!({"type":"object","properties":{"days":{"type":"integer","minimum":1,"maximum":365}},"additionalProperties":false}),
            },
            ToolSpec {
                name: PROBE,
                description: "Misst den Startkontext dieser Session erneut und vergleicht ihn mit der letzten Probe.",
                input_schema: json!({"type":"object","properties":{"label":{"type":"string","maxLength":200}},"additionalProperties":false}),
            },
            ToolSpec {
                name: WHATIF,
                description: "Schätzt Einsparungen durch weniger Grundlast und einen Modellwechsel anhand gespeicherter Sessions.",
                input_schema: json!({"type":"object","properties":{"base_minus_tokens":{"type":"integer","minimum":0},"stage":{"type":"string"},"model":{"type":"string","enum":["opus","sonnet","haiku","fable"]},"range_days":{"type":"integer","minimum":1,"maximum":365}},"additionalProperties":false}),
            },
            ToolSpec {
                name: RULES,
                description: "Zeigt Kosten, Ladungen und ungenutzte Regeldateien im gewählten Zeitraum.",
                input_schema: json!({"type":"object","properties":{"range_days":{"type":"integer","minimum":1,"maximum":365}},"additionalProperties":false}),
            },
            ToolSpec {
                name: KPIS,
                description: "Kennzahlen über alle Umsetzungen: Kosten je Stufe und Modell, Fix-Schleifen, Stations-Schritte, Fertigmeldungen, Kontingent und Planänderungen. Zeitraum Standard 30 Tage.",
                input_schema: json!({"type":"object","properties":{"range_days":{"type":"integer","minimum":1,"maximum":90}},"additionalProperties":false}),
            },
        ]
    }

    fn call(&self, call: &ToolCall) -> ToolResult {
        let Some(registry) = call.app.try_state::<SessionRegistry>() else {
            return ToolResult::Err(NO_REGISTRY.to_owned());
        };
        let Some(database) = call.app.try_state::<Arc<Database>>() else {
            return ToolResult::Err(NO_DATABASE.to_owned());
        };
        let outcome = match call.name {
            RECEIPT => receipt(call, &registry, &database),
            COMPARE => compare(call),
            MARK => mark(call, &database),
            QUOTA => quota(call, &database),
            PROBE => context_probe(call, &registry, &database),
            WHATIF => whatif(call, &database),
            RULES => rules(call, &database),
            KPIS => kpis(call, &database),
            other => Err(format!("Unbekanntes Werkzeug: {other}")),
        };
        outcome.unwrap_or_else(ToolResult::Err)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReceiptArguments {
    session: Option<u32>,
    implementation: Option<String>,
    detail: Option<String>,
}

fn receipt(
    call: &ToolCall,
    registry: &SessionRegistry,
    database: &Database,
) -> Result<ToolResult, String> {
    let arguments: ReceiptArguments = parse(call.arguments)?;
    if arguments.session.is_some() && arguments.implementation.is_some() {
        return Err("session und implementation schließen sich aus".to_owned());
    }
    let detail = match arguments.detail.as_deref() {
        None | Some("kurz") => render::Detail::Short,
        Some("voll") => render::Detail::Full,
        Some(_) => return Err("detail muss kurz oder voll sein".to_owned()),
    };
    let project_id = registry
        .project_of(call.session_id)
        .map_err(|error| error.to_string())?;
    if let Some(implementation_id) = arguments.implementation {
        let known_ids = database
            .with(|connection| implementations::ids_of_project(connection, &project_id))
            .map_err(|error| error.to_string())?;
        if !known_ids.iter().any(|known| known == &implementation_id) {
            return Err(OUTSIDE_PROJECT.to_owned());
        }
        let view = implementation_receipt(database, &implementation_id)?;
        return Ok(ToolResult::Ok {
            text: render::render_implementation(&view),
            structured: None,
        });
    }

    let session_id = match arguments.session {
        Some(number) => session_for_number(database, &project_id, call.session_id, number)?,
        None => call.session_id.to_owned(),
    };
    let cache = call
        .app
        .try_state::<Arc<ConsumptionCache>>()
        .ok_or_else(|| "Der Verbrauchs-Cache ist nicht verfügbar".to_owned())?;
    let receipt = crate::consumption::receipt_for_session_cached(database, &session_id, &cache)?;
    Ok(ToolResult::Ok {
        text: render::render_markdown(&receipt, detail),
        structured: None,
    })
}

fn session_for_number(
    database: &Database,
    project_id: &str,
    caller_id: &str,
    number: u32,
) -> Result<String, String> {
    let candidates = database
        .with(|connection| sessions::load_for_project(connection, project_id))
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter(|session| session.number == number)
        .collect::<Vec<_>>();
    if let Some(caller) = candidates.iter().find(|session| session.id == caller_id) {
        return Ok(caller.id.clone());
    }
    match candidates.as_slice() {
        [session] => Ok(session.id.clone()),
        [] => Err(OUTSIDE_PROJECT.to_owned()),
        _ => Err(AMBIGUOUS_SESSION.to_owned()),
    }
}

#[derive(Deserialize)]
struct CompareArguments {
    stage: Option<String>,
    model: Option<String>,
    range_days: Option<u32>,
}

fn compare(call: &ToolCall) -> Result<ToolResult, String> {
    let arguments: CompareArguments = parse(call.arguments)?;
    let filter = CompareFilter {
        range_days: arguments.range_days.or(Some(DEFAULT_COMPARE_RANGE_DAYS)),
        stage: arguments.stage.unwrap_or_else(|| "all".to_owned()),
        model_family: arguments.model,
    };
    let view = compare_for_app(call.app, &filter).map_err(|error| error.to_string())?;
    Ok(ToolResult::Ok {
        text: render::render_compare(&view, COMPARE_LIMIT_CHARS),
        structured: None,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MarkArguments {
    label: String,
    date: Option<String>,
}

fn mark(call: &ToolCall, database: &Database) -> Result<ToolResult, String> {
    let arguments: MarkArguments = parse(call.arguments)?;
    let label = arguments.label.trim();
    if label.is_empty() {
        return Err("Die Marke braucht einen Namen".to_owned());
    }
    let date = arguments
        .date
        .unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string());
    validate_mark_date(&date).map_err(|error| error.to_string())?;
    database
        .with(|connection| {
            rows::add_mark(
                connection,
                &date,
                label,
                call.session_id,
                crate::commands::consumption::now_millis(),
            )
        })
        .map_err(|error| error.to_string())?;
    Ok(ToolResult::Ok {
        text: format!("Marke gesetzt: {date} · {label}"),
        structured: None,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DaysArguments {
    days: Option<u32>,
}

fn quota(call: &ToolCall, database: &Database) -> Result<ToolResult, String> {
    let args: DaysArguments = parse(call.arguments)?;
    let days = args.days.unwrap_or(30).clamp(1, 365);
    let since = now_ms() - f64::from(days) * 86_400_000.0;
    let (samples, summaries) = database
        .with(|connection| {
            Ok((
                crate::db::quota::samples_since(connection, since)?,
                rows::load_summaries_light(connection)?,
            ))
        })
        .map_err(|error| error.to_string())?;
    let windows = super::quota::quota_windows(&samples, &summaries);
    Ok(ToolResult::Ok {
        text: super::quota::render_quota(&windows, days, 4000),
        structured: None,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProbeArguments {
    label: Option<String>,
}

fn context_probe(
    call: &ToolCall,
    registry: &SessionRegistry,
    database: &Database,
) -> Result<ToolResult, String> {
    let args: ProbeArguments = parse(call.arguments)?;
    let (workspace, repositories) = registry
        .repositories_of(call.session_id)
        .map_err(|error| error.to_string())?;
    let probe = super::probe::run_context_probe(&workspace, &repositories, args.label)?;
    let previous = database
        .with(|connection| rows::last_probe(connection, &probe.workspace))
        .map_err(|error| error.to_string())?;
    let mut out = format!(
        "Startkontext: {} Tokens",
        render::format_tokens(probe.total)
    );
    if let Some(old) = &previous {
        out.push_str(&format!(
            " ({} davor; {:+} Tokens)",
            render::format_tokens(old.total),
            i64::from(probe.total) - i64::from(old.total)
        ));
    }
    out.push_str("\n\nKategorien\n");
    append_probe_lines(
        &mut out,
        &probe.categories,
        previous.as_ref().map(|p| &p.categories),
    );
    out.push_str("\nAnweisungsdateien\n");
    append_probe_lines(&mut out, &probe.files, previous.as_ref().map(|p| &p.files));
    let mut top_skills = probe.skills.clone();
    top_skills.sort_by_key(|skill| std::cmp::Reverse(skill.1));
    top_skills.truncate(10);
    out.push_str("\nGrößte Skills\n");
    append_probe_lines(&mut out, &top_skills, previous.as_ref().map(|p| &p.skills));
    database
        .with(|connection| rows::insert_probe(connection, &probe))
        .map_err(|error| error.to_string())?;
    Ok(ToolResult::Ok {
        text: cap_chars(out, 3000),
        structured: None,
    })
}

fn append_probe_lines(
    out: &mut String,
    current: &[(String, u32)],
    previous: Option<&Vec<(String, u32)>>,
) {
    if current.is_empty() {
        out.push_str("- keine Tabelle\n");
        return;
    }
    for (name, value) in current {
        let delta = previous
            .and_then(|items| items.iter().find(|(old, _)| old == name))
            .map(|(_, old)| format!(" ({:+})", i64::from(*value) - i64::from(*old)))
            .unwrap_or_default();
        out.push_str(&format!(
            "- {name}: {} Tokens{delta}\n",
            render::format_tokens(*value)
        ));
    }
}

#[derive(Deserialize)]
struct WhatIfArguments {
    base_minus_tokens: Option<u32>,
    stage: Option<String>,
    model: Option<String>,
    range_days: Option<u32>,
}

fn whatif(call: &ToolCall, database: &Database) -> Result<ToolResult, String> {
    let args: WhatIfArguments = parse(call.arguments)?;
    let days = args.range_days.unwrap_or(14).clamp(1, 365);
    let summaries = database
        .with(|connection| rows::load_summaries(connection))
        .map_err(|error| error.to_string())?;
    let result = super::whatif::whatif(
        &summaries,
        &WhatIfRequest {
            base_minus_tokens: args.base_minus_tokens,
            stage: args.stage,
            model: args.model,
            range_days: days,
        },
        now_ms(),
    );
    let text = format!(
        "Sessions: {}\nIst-Betrag: {}\nErsparnis: {} ({})\nMethode: {}",
        result.sessions,
        render::format_usd(result.usd),
        render::format_usd(result.saving_usd),
        render::format_percent(result.saving_share),
        result.method
    );
    Ok(ToolResult::Ok {
        text: cap_chars(text, 2000),
        structured: None,
    })
}

#[derive(Deserialize)]
struct RulesArguments {
    range_days: Option<u32>,
}

fn rules(call: &ToolCall, database: &Database) -> Result<ToolResult, String> {
    let args: RulesArguments = parse(call.arguments)?;
    let days = args.range_days.unwrap_or(30).clamp(1, 365);
    let since = now_ms() - f64::from(days) * 86_400_000.0;
    let (summaries, repos) = database
        .with(|connection| {
            Ok((
                rows::load_summaries_light(connection)?,
                crate::db::session_repositories::paths_in_range(connection, since)?,
            ))
        })
        .map_err(|error| error.to_string())?;
    let roots = rule_roots(repos);
    let inventory = super::rules::rule_inventory(&summaries, &roots, days, now_ms());
    Ok(ToolResult::Ok {
        text: render_rules(&inventory, days, 6000),
        structured: None,
    })
}

#[derive(Deserialize)]
struct KpiArguments {
    range_days: Option<i64>,
}

fn kpis(call: &ToolCall, database: &Database) -> Result<ToolResult, String> {
    let args: KpiArguments = parse(call.arguments)?;
    let days = super::kpis::range_days(args.range_days)?;
    Ok(ToolResult::Ok {
        text: super::kpis::consumption_kpis(database, days, now_ms())?,
        structured: None,
    })
}

fn rule_roots(repositories: Vec<PathBuf>) -> Vec<(String, u32)> {
    let mut roots = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let home = PathBuf::from(home);
        collect_markdown(&home.join(".claude/skills"), &mut roots, true);
        collect_markdown(&home.join(".claude/knowledge/topics"), &mut roots, false);
    }
    for repo in repositories {
        collect_markdown(&repo.join(".claude/skills"), &mut roots, true);
        collect_markdown(&repo.join("docs/conventions"), &mut roots, false);
    }
    roots.sort_by(|a, b| a.0.cmp(&b.0));
    roots.dedup_by(|a, b| a.0 == b.0);
    roots
}

fn collect_markdown(path: &Path, out: &mut Vec<(String, u32)>, skills: bool) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect_markdown(&path, out, skills);
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            continue;
        }
        let key = if skills
            && path
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("SKILL.md"))
        {
            path.parent()
                .and_then(Path::file_name)
                .map(|name| format!("Skill:{}", name.to_string_lossy()))
        } else {
            Some(normalized_path(&path))
        };
        if let Some(key) = key {
            out.push((
                key,
                u32::try_from(fs::metadata(path).map_or(0, |m| m.len())).unwrap_or(u32::MAX),
            ));
        }
    }
}

fn normalized_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_lowercase()
}

fn render_rules(inventory: &RuleInventory, days: u32, limit: usize) -> String {
    let mut out = format!(
        "## Regeldateien der letzten {days} Tage\n\n| Datei | Ladungen | Tokens/Ladung | Kosten mit Mitschleppen | Anteil |\n|---|---:|---:|---:|---:|\n"
    );
    for item in &inventory.costs {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            item.key,
            item.loads,
            item.tokens_per_load,
            render::format_usd(item.usd),
            render::format_percent(item.share)
        ));
        if out.chars().count() > limit {
            break;
        }
    }
    out.push_str("\n### Ohne Ladung\n");
    for (key, bytes) in &inventory.unused {
        out.push_str(&format!("- {key} ({bytes} Bytes)\n"));
    }
    cap_chars(out, limit)
}

fn cap_chars(text: impl AsRef<str>, limit: usize) -> String {
    let text = text.as_ref();
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(limit.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

fn parse<T: for<'de> Deserialize<'de>>(value: &Value) -> Result<T, String> {
    serde_json::from_value(value.clone()).map_err(|error| format!("Parameter ungültig: {error}"))
}
