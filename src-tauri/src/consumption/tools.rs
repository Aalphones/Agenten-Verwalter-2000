//! Verbrauchsbeleg, Vergleich und Marken als Werkzeuge des Verwalter-MCP-Satzes.
use std::sync::Arc;

use chrono::Local;
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::Manager;

use super::cache::ConsumptionCache;
use super::implementation::implementation_receipt;
use super::model::CompareFilter;
use super::render;
use crate::commands::consumption::{compare_for_app, validate_mark_date};
use crate::db::{Database, consumption as rows, implementations, sessions};
use crate::mcp_access::tools::{ToolCall, ToolResult, ToolSet, ToolSpec};
use crate::sessions::registry::SessionRegistry;

const RECEIPT: &str = "consumption_receipt";
const COMPARE: &str = "consumption_compare";
const MARK: &str = "consumption_mark";
const NO_REGISTRY: &str = "Der Verwalter startet noch";
const NO_DATABASE: &str = "Die Datenbank ist nicht verfügbar";
const OUTSIDE_PROJECT: &str = "Diese Session gehört nicht zu deinem Vorhaben.";
const AMBIGUOUS_SESSION: &str = "Mehrere Sessions tragen diese Nummer im Vorhaben.";
const COMPARE_LIMIT_CHARS: usize = 6000;
const DEFAULT_COMPARE_RANGE_DAYS: u32 = 30;

pub struct ConsumptionTools;

impl ToolSet for ConsumptionTools {
    fn prefix(&self) -> &'static str {
        "consumption_"
    }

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
#[serde(rename_all = "camelCase")]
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

fn parse<T: for<'de> Deserialize<'de>>(value: &Value) -> Result<T, String> {
    serde_json::from_value(value.clone()).map_err(|error| format!("Parameter ungültig: {error}"))
}
