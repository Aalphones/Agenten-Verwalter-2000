//! Werkzeuge der Umsetzung im MCP-Zugang (ADR 048): der Agent legt eine Umsetzung an, liest ihren
//! Lagebericht und beschreibt Phasen. Jeder Aufruf wirkt im Vorhaben der aufrufenden Session.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use super::completion::{self, Completion};
use super::model::{
    ImplementationChangedEvent, ImplementationView, MAX_CANCEL_REASON_CHARS, MAX_DESCRIPTION_CHARS,
    MAX_MODEL_CHARS, MAX_NAME_CHARS, MAX_SOURCE_CHARS, MAX_TITLE_CHARS, MAX_VAR_VALUE_CHARS,
    MAX_VARS, PhaseInput, PhaseView, StationCheckContext, StationInput, check_length, check_vars,
    validate, vars_of,
};
use super::{IMPLEMENTATION_CHANGED_EVENT, changes, required_vars};
use crate::agents::availability::AvailabilityService;
use crate::agents::models::{AgentModel, AgentModels};
use crate::changes::model::ChangesReach;
use crate::codex::models::CodexService;
use crate::db::station_completions::{CallOutcome, CallReason};
use crate::gemini::models::GeminiService;
use crate::mcp_access::tools::{ToolCall, ToolResult, ToolSet, ToolSpec};
use crate::report;
use crate::sessions::registry::SessionRegistry;
use crate::settings::model::OperatingMode;
use crate::station_hooks::manifest::Manifest;
use crate::station_hooks::needs;

const CREATE: &str = "implementation_create";
const GET: &str = "implementation_get";
const SET_PHASES: &str = "implementation_set_phases";
const DESCRIBE_PHASE: &str = "implementation_describe_phase";
const COMPLETE_STATION: &str = "implementation_complete_station";
const CANCEL: &str = "implementation_cancel";
const NO_REGISTRY: &str = "Der Verwalter startet noch";
const NOT_A_STATION: &str = "Diese Session ist keine Station.";
const NOTES_DISCARDED: &str = "Review-Bericht ist ausgeschaltet; notes verworfen.";
const MAX_RESULT_CHARS: usize = 200;
/// Länge des Berichts, den die Abschluss-Schritte des Projekts weiterreichen (Phase 3).
const MAX_BERICHT_CHARS: usize = 20000;

pub struct ImplementationTools;

impl ToolSet for ImplementationTools {
    /// Eine Station meldet sich immer fertig; das Nachladen kostete sonst je Station einen Aufruf.
    fn always_loaded(&self, app: &AppHandle, session_id: &str) -> &'static [&'static str] {
        let is_station: bool = app
            .try_state::<SessionRegistry>()
            .is_some_and(|registry| matches!(registry.station_of_session(session_id), Ok(Some(_))));
        if is_station { &[COMPLETE_STATION] } else { &[] }
    }

    fn tools(&self) -> Vec<ToolSpec> {
        vec![
            ToolSpec {
                name: CREATE,
                description: "Legt nach der Freigabe eines Plans die Umsetzung in diesem Vorhaben \
                              an: Phasen in Plan-Reihenfolge, je Phase Stationen (z. B. Test, \
                              Umsetzung, Review), die der Verwalter nacheinander als frische \
                              Sessions startet. Liefert den Lagebericht.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "minLength": 1, "maxLength": MAX_NAME_CHARS },
                        "source": {
                            "type": "string",
                            "maxLength": MAX_SOURCE_CHARS,
                            "description": "Woher der Plan stammt, z. B. Pfad des Plan-Ordners",
                        },
                        "vars": vars_schema(),
                        "phases": phases_schema(1),
                    },
                    "required": ["name", "phases"],
                    "additionalProperties": false,
                }),
            },
            ToolSpec {
                name: GET,
                description: "Liefert den Lagebericht der Umsetzung, zu der diese Session gehört \
                              (sonst der neuesten des Vorhabens): Stand, was läuft, was fertig \
                              ist, was offen ist. Ohne details nur der Lagebericht als Text.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "details": {
                            "type": "boolean",
                            "description": "true liefert zusätzlich alle Felder der Umsetzung als JSON (Phasen, Stationen mit IDs, Modell, Aufwand, Auftrag) — nur für Planänderungen nötig.",
                        },
                    },
                    "additionalProperties": false,
                }),
            },
            ToolSpec {
                name: SET_PHASES,
                description: "Setzt die kommenden Phasen; die Änderung gilt sofort, ohne \
                              Freigabe, und erscheint dem Benutzer als „Plan geändert“. Nicht begonnene Phasen ersetzt die Liste vollständig. \
                              Eine begonnene Phase darf vorn stehen: ihre stations ersetzen nur \
                              die noch nicht gestarteten Stationen (leer = alle streichen); \
                              gestartete und fertige bleiben. Nicht genannte begonnene Phasen \
                              bleiben unverändert. vars einer begonnenen Phase ergänzen ihre \
                              bisherigen, die einer nicht begonnenen ersetzen sie.",
                input_schema: json!({
                    "type": "object",
                    "properties": { "phases": phases_schema(0) },
                    "required": ["phases"],
                    "additionalProperties": false,
                }),
            },
            ToolSpec {
                name: DESCRIBE_PHASE,
                description: "Ändert Titel und/oder Beschreibung einer Phase der Umsetzung, auch \
                              einer fertigen.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "key": { "type": "string", "minLength": 1 },
                        "title": { "type": "string", "minLength": 1, "maxLength": MAX_TITLE_CHARS },
                        "description": { "type": "string", "maxLength": MAX_DESCRIPTION_CHARS },
                    },
                    "required": ["key"],
                    "additionalProperties": false,
                }),
            },
            ToolSpec {
                name: CANCEL,
                description: "Fragt beim Benutzer an, die Umsetzung dieser Session (sonst die \
                              neueste des Vorhabens) abzubrechen und mit delete danach zu \
                              löschen. Wirkt nicht sofort: bis der Benutzer bestätigt oder \
                              verwirft, startet keine Station. Sessions bleiben erhalten.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "reason": {
                            "type": "string",
                            "minLength": 1,
                            "maxLength": MAX_CANCEL_REASON_CHARS,
                            "description": "Warum abbrechen; der Benutzer liest es auf der Karte",
                        },
                        "delete": {
                            "type": "boolean",
                            "description": "true: nach dem Abbrechen löschen (Phasen, Stationen, Verlauf)",
                        },
                    },
                    "required": ["reason"],
                    "additionalProperties": false,
                }),
            },
            ToolSpec {
                name: COMPLETE_STATION,
                description: "Meldet die Station dieser Session fertig, mit einer Zeile Ergebnis; \
                              `fix_needed` bei einem Review, das eine Fix-Runde braucht; \
                              `notes` hängt Erklärungen an den Review-Bericht.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "result": { "type": "string", "minLength": 1, "maxLength": MAX_RESULT_CHARS },
                        "fix_needed": { "type": "boolean" },
                        "notes": {
                            "type": "array",
                            "minItems": 1,
                            "maxItems": 10,
                            "items": report::tools::note_item_schema(),
                            "description": "Erklärungen, Risiken, Befunde für den Review-Bericht, je Eintrag wie report_note; statt einzelner report_note-Aufrufe zum Schluss",
                        },
                        "bericht": {
                            "type": "string",
                            "maxLength": MAX_BERICHT_CHARS,
                            "description": "Bericht der Station für die Abschluss-Schritte des Projekts (z. B. als Kommentar am Ticket); wird nicht gespeichert. Leer lassen, wenn du den Abschluss selbst übernimmst.",
                        },
                    },
                    "required": ["result"],
                    "additionalProperties": false,
                }),
            },
        ]
    }

    fn call(&self, call: &ToolCall) -> ToolResult {
        let Some(registry) = call.app.try_state::<SessionRegistry>() else {
            return ToolResult::Err(NO_REGISTRY.to_owned());
        };
        let outcome = match call.name {
            CREATE => create(call, &registry),
            GET => get(call, &registry),
            DESCRIBE_PHASE => describe_phase(call, &registry),
            COMPLETE_STATION => complete_station(call, &registry),
            CANCEL => cancel(call, &registry),
            SET_PHASES => set_phases(call, &registry),
            other => Err(format!("Unbekanntes Werkzeug: {other}")),
        };
        outcome.unwrap_or_else(ToolResult::Err)
    }
}

fn vars_schema() -> Value {
    json!({
        "type": "object",
        "maxProperties": MAX_VARS,
        "propertyNames": { "pattern": "^[a-z][a-z0-9_]{0,31}$" },
        "additionalProperties": { "type": "string", "maxLength": MAX_VAR_VALUE_CHARS },
        "description": "Werte für die Stations-Skripte des Projekts, z. B. {\"task\": \"GYMID-15\"}",
    })
}

/// `min_stations` 0 nur für Vorschläge: dort streicht eine leere Liste die offenen Stationen einer
/// begonnenen Phase (ADR 059).
fn phases_schema(min_stations: u32) -> Value {
    json!({
        "type": "array",
        "minItems": 1,
        "items": {
            "type": "object",
            "properties": {
                "key": { "type": "string", "minLength": 1, "maxLength": 12, "description": "Nummer der Phase, eindeutig, z. B. \"3\" oder \"3a\"" },
                "title": { "type": "string", "minLength": 1, "maxLength": 80 },
                "description": { "type": "string", "maxLength": 500 },
                "wave": { "type": "integer", "minimum": 1, "description": "Aufeinanderfolgende Phasen derselben Welle laufen parallel" },
                "vars": vars_schema(),
                "fix_model": { "type": "string", "enum": ["fable", "opusplan", "opus", "sonnet", "haiku"], "description": "Claude-Modell der Fix-Runde dieser Phase; ohne Angabe das Modell der Umsetzung" },
                "followup_review_model": { "type": "string", "enum": ["fable", "opusplan", "opus", "sonnet", "haiku"], "description": "Claude-Modell des erneuten Reviews nach einer Fix-Runde dieser Phase; ohne Angabe das Modell der meldenden Station" },
                "stations": {
                    "type": "array",
                    "minItems": min_stations,
                    "items": {
                        "type": "object",
                        "properties": {
                            "stage": { "type": "string", "minLength": 1, "maxLength": 40, "description": "z. B. Test, Umsetzung, Review" },
                            "operating_mode": { "type": "string", "enum": ["claude", "codex", "gemini", "claudeCodeLocal", "standalone"], "description": "Betriebsart der Station; ohne Angabe gilt claude, wenn model gesetzt ist, sonst erbt sie die der letzten Session. model gilt für diese Betriebsart." },
                    "model": { "type": "string", "minLength": 1, "maxLength": MAX_MODEL_CHARS, "description": "claude oder ohne operating_mode: fable, opusplan, opus, sonnet, haiku; codex: Kennung aus der Modellliste von Codex; gemini: Kennung aus der Modellliste von Gemini; claudeCodeLocal und standalone: Kennung des Modells in LM Studio" },
                    "cloudChoice": {
                        "type": "object",
                        "description": "Cloud-Ziel für standalone (Autark, ohne operating_mode die Vorgabe) oder claudeCodeLocal (Claude Code). Darf mit keiner anderen Betriebsart und keinem zusätzlichen model kombiniert werden.",
                        "additionalProperties": false,
                        "required": ["providerId", "modelId"],
                        "properties": {
                            "providerId": { "type": "string", "minLength": 1, "maxLength": MAX_MODEL_CHARS },
                            "modelId": { "type": "string", "minLength": 1, "maxLength": MAX_MODEL_CHARS }
                        }
                    },
                    "tier": { "type": "string", "enum": ["mechanisch", "standard", "heikel"], "description": "Komplexität der Station; ohne model wählt der Verwalter daraus das Modell der Betriebsart" },
                            "effort": { "type": "string", "enum": ["low", "medium", "high", "xhigh", "max"], "description": "Denkaufwand der Session (Claude, Codex und Gemini); ohne Angabe gilt der Standard, bei gemini mit tier der Aufwand der Stufe" },
                            "by": { "type": "string", "enum": ["agent", "you"], "description": "\"you\": der Benutzer erledigt die Station selbst" },
                            "skill": { "type": "string", "minLength": 1, "maxLength": 40, "description": "Skill ohne \"/\", mit dem die Session beginnt" },
                            "brief": { "type": "string", "maxLength": 1000, "description": "Auftrag an die Session" },
                        },
                        "required": ["stage"],
                        "additionalProperties": false,
                    },
                },
            },
            "required": ["key", "title", "stations"],
            "additionalProperties": false,
        },
    })
}

#[derive(Deserialize)]
struct CreateArguments {
    #[serde(default)]
    name: String,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    phases: Vec<PhaseInput>,
    #[serde(default)]
    vars: Option<serde_json::Map<String, Value>>,
}

#[derive(Deserialize)]
struct SetPhasesArguments {
    #[serde(default)]
    phases: Vec<PhaseInput>,
}

/// Was `validate` vom Rechner wissen muss. Eine Modellliste wird nur geholt, wenn eine Station
/// ihrer Betriebsart ein Modell nennt — die Abfrage kann einen `codex app-server` bzw. `agy`
/// starten.
pub fn check_context(
    phases: &[PhaseInput],
    codex_available: bool,
    codex: &CodexService,
    gemini_available: bool,
    gemini: &GeminiService,
) -> StationCheckContext {
    StationCheckContext {
        codex_available,
        codex_ids: known_ids(phases, OperatingMode::Codex, codex_available, || {
            codex.models()
        }),
        gemini_available,
        gemini_ids: known_ids(phases, OperatingMode::Gemini, gemini_available, || {
            gemini.models()
        }),
    }
}

fn known_ids(
    phases: &[PhaseInput],
    mode: OperatingMode,
    is_available: bool,
    models: impl FnOnce() -> AgentModels,
) -> Option<Vec<String>> {
    let names_id: bool = phases
        .iter()
        .flat_map(|phase: &PhaseInput| phase.stations.iter())
        .any(|station: &StationInput| {
            station.operating_mode() == Some(mode) && station.agent_model().is_some()
        });
    (is_available && names_id)
        .then(models)
        .filter(|list: &AgentModels| list.error.is_none() && !list.models.is_empty())
        .map(|list: AgentModels| {
            list.models
                .into_iter()
                .map(|model: AgentModel| model.id)
                .collect()
        })
}

fn context_in_app(app: &AppHandle, phases: &[PhaseInput]) -> StationCheckContext {
    let availability = app.try_state::<AvailabilityService>();
    let codex_available: bool = availability
        .as_ref()
        .is_some_and(|availability| availability.is_codex_usable());
    let gemini_available: bool = availability
        .as_ref()
        .is_some_and(|availability| availability.is_gemini_usable());
    match (
        app.try_state::<CodexService>(),
        app.try_state::<GeminiService>(),
    ) {
        (Some(codex), Some(gemini)) => {
            check_context(phases, codex_available, &codex, gemini_available, &gemini)
        }
        _ => StationCheckContext {
            codex_available,
            gemini_available,
            ..StationCheckContext::default()
        },
    }
}

fn set_phases(call: &ToolCall, registry: &SessionRegistry) -> Result<ToolResult, String> {
    let arguments: SetPhasesArguments = parse(call.arguments)?;
    let context: StationCheckContext = context_in_app(call.app, &arguments.phases);
    let required = needs::required_vars(&project_manifests(registry, call.session_id));
    let mut text = changes::propose(
        call.app,
        call.session_id,
        &arguments.phases,
        &context,
        &required,
    )?;
    if let Ok(view) = registry.require_implementation_of_session(call.session_id)
        && let Some(warning) = vars_warning(registry, call.session_id, &view, &arguments.phases)
    {
        text.push_str("\n\n");
        text.push_str(&warning);
    }
    Ok(ToolResult::Ok {
        text,
        structured: None,
    })
}

/// Die gültigen Manifeste aller Repositories des Vorhabens, aus den Haupt-Checkouts; keine, wenn
/// die Repositories nicht zu ermitteln sind.
fn project_manifests(registry: &SessionRegistry, session_id: &str) -> Vec<Manifest> {
    let Ok(input) = registry.changes_input(session_id, ChangesReach::Project) else {
        return Vec::new();
    };
    let repos: Vec<PathBuf> = input
        .repositories
        .iter()
        .map(|repository| repository.repository_path.clone())
        .collect();
    needs::manifests_of(&repos)
}

/// Warnt, wenn eine genannte Phase einen `{vars.…}`-Wert nicht setzt, den die Stations-Skripte des
/// Projekts für eine ihrer Stufen brauchen: diese Schritte würden beim Lauf übersprungen. Wirksam
/// sind die Vars der Umsetzung, darüber die bisherigen der Phase, darüber die genannten.
fn vars_warning(
    registry: &SessionRegistry,
    session_id: &str,
    view: &ImplementationView,
    phases: &[PhaseInput],
) -> Option<String> {
    let manifests = project_manifests(registry, session_id);
    if manifests.is_empty() {
        return None;
    }
    let lines: Vec<String> = phases
        .iter()
        .filter_map(|phase: &PhaseInput| {
            let mut vars: BTreeMap<String, String> = view.vars.clone();
            if let Some(existing) = view
                .phases
                .iter()
                .find(|known: &&PhaseView| known.key == phase.key)
            {
                vars.extend(existing.vars.clone());
            }
            vars.extend(vars_of(phase.vars.as_ref()));
            let missing: BTreeSet<String> = phase
                .stations
                .iter()
                .flat_map(|station: &StationInput| {
                    needs::missing_vars(&manifests, &station.stage, &vars)
                })
                .collect();
            (!missing.is_empty()).then(|| {
                let names: Vec<String> = missing
                    .iter()
                    .map(|key: &String| format!("{{vars.{key}}}"))
                    .collect();
                format!("- Phase {}: {}", phase.key, names.join(", "))
            })
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(format!(
        "Achtung: Diese Phasen setzen Werte nicht, die die Stations-Skripte des Projekts \
         (.verwalter/stationen.json) brauchen. Die Schritte damit werden beim Lauf übersprungen, \
         z. B. das Abschließen des Tickets. Werte über vars der Phase nachtragen \
         (implementation_set_phases mit derselben Phase):\n{}",
        lines.join("\n")
    ))
}

#[derive(Deserialize)]
struct DescribeArguments {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: Option<String>,
}

fn create(call: &ToolCall, registry: &SessionRegistry) -> Result<ToolResult, String> {
    let arguments: CreateArguments = parse(call.arguments)?;
    check_length("name", arguments.name.trim(), 1, MAX_NAME_CHARS)?;
    let source = arguments.source.unwrap_or_default();
    check_length("source", source.trim(), 0, MAX_SOURCE_CHARS)?;
    if let Some(vars) = &arguments.vars {
        check_vars("vars", vars)?;
    }
    validate(
        &arguments.phases,
        &[],
        &context_in_app(call.app, &arguments.phases),
    )?;
    required_vars::check(
        None,
        &vars_of(arguments.vars.as_ref()),
        &arguments.phases,
        &needs::required_vars(&project_manifests(registry, call.session_id)),
    )?;
    let view = registry
        .create_implementation(
            call.session_id,
            &arguments.name,
            &source,
            &arguments.phases,
            vars_of(arguments.vars.as_ref()),
        )
        .map_err(|error| error.to_string())?;
    announce(call, &view);
    // Die erste Station steht bereit (▶): wann die Umsetzung beginnt, entscheidet der Benutzer. Die
    // Automatik, die danach die Folgestationen startet, ist an.
    let mut result = answer(registry, &view, false);
    if let ToolResult::Ok { text, .. } = &mut result
        && let Some(warning) = vars_warning(registry, call.session_id, &view, &arguments.phases)
    {
        text.push_str("\n\n");
        text.push_str(&warning);
    }
    Ok(result)
}

#[derive(Deserialize)]
struct GetArguments {
    #[serde(default)]
    details: bool,
}

fn get(call: &ToolCall, registry: &SessionRegistry) -> Result<ToolResult, String> {
    let arguments: GetArguments = parse(call.arguments)?;
    let view = registry
        .require_implementation_of_session(call.session_id)
        .map_err(|error| error.to_string())?;
    Ok(answer(registry, &view, arguments.details))
}

fn describe_phase(call: &ToolCall, registry: &SessionRegistry) -> Result<ToolResult, String> {
    let arguments: DescribeArguments = parse(call.arguments)?;
    let key = arguments.key.trim();
    check_length("key", key, 1, super::model::MAX_KEY_CHARS)?;
    if let Some(title) = &arguments.title {
        check_length("title", title.trim(), 1, MAX_TITLE_CHARS)?;
    }
    if let Some(description) = &arguments.description {
        check_length("description", description, 0, MAX_DESCRIPTION_CHARS)?;
    }
    let view = registry
        .describe_implementation_phase(
            call.session_id,
            key,
            arguments.title.as_deref(),
            arguments.description.as_deref(),
        )
        .map_err(|error| error.to_string())?;
    announce(call, &view);
    Ok(ToolResult::Ok {
        text: format!("Phase {key} beschrieben."),
        structured: None,
    })
}

#[derive(Deserialize)]
struct CompleteArguments {
    #[serde(default)]
    result: String,
    #[serde(default)]
    fix_needed: bool,
    #[serde(default)]
    bericht: Option<String>,
    #[serde(default)]
    notes: Option<Vec<Value>>,
}

/// Die Station wird über die aufrufende Session gefunden, nie über eine Angabe des Agenten. Jeder
/// Ausgang wird gezählt (ADR 102): die vor dem Kern hier, die übrigen in `completion`.
fn complete_station(call: &ToolCall, registry: &SessionRegistry) -> Result<ToolResult, String> {
    let Some((implementation_id, station_id)) = registry
        .station_of_session(call.session_id)
        .map_err(|error| error.to_string())?
    else {
        return Err(NOT_A_STATION.to_owned());
    };
    let count = |outcome: CallOutcome, reason: CallReason| {
        completion::record_call(call.app, &station_id, outcome, Some(reason));
    };
    let refuse = |reason: CallReason, message: String| {
        count(CallOutcome::Rejected, reason);
        message
    };
    if let Some(reply) = completion::queued_answer(call.app, &implementation_id, &station_id) {
        count(CallOutcome::Queued, CallReason::GateRunning);
        return Ok(text_result(reply.text()));
    }
    let arguments: CompleteArguments =
        parse(call.arguments).map_err(|message| refuse(CallReason::Other, message))?;
    check_length("result", arguments.result.trim(), 1, MAX_RESULT_CHARS)
        .map_err(|message| refuse(CallReason::Result, message))?;
    if let Some(bericht) = &arguments.bericht {
        check_length("bericht", bericht, 0, MAX_BERICHT_CHARS)
            .map_err(|message| refuse(CallReason::Other, message))?;
    }
    // Liefen die Abschluss-Schritte bei der Fertigmeldung noch, holt dieser Aufruf ihr Ergebnis ab.
    if let Some(text) = completion::pending_closing(call.app, &implementation_id, &station_id) {
        count(CallOutcome::Ok, CallReason::AlreadyDone);
        return Ok(text_result(text));
    }
    // Ist der Bericht aus, geht die Meldung durch und die Notizen entfallen.
    let mut remarks: Vec<String> = Vec::new();
    let mut notes = Vec::new();
    if let Some(given) = &arguments.notes {
        if report::is_switched_off(call.app) {
            remarks.push(NOTES_DISCARDED.to_owned());
        } else {
            let prepared = report::tools::prepare_completion_notes(call, given)
                .map_err(|message| refuse(CallReason::Notes, message))?;
            notes = prepared.entries;
            remarks = prepared.adjustments;
        }
    }
    let reply = completion::complete_station(
        call.app,
        &implementation_id,
        &station_id,
        Completion {
            result: arguments.result,
            fix_needed: arguments.fix_needed,
            bericht: arguments.bericht,
            notes,
        },
    )
    .map_err(|error| error.to_string())?;
    let mut text = reply.text();
    for remark in remarks {
        text.push('\n');
        text.push_str(&remark);
    }
    Ok(text_result(text))
}

fn text_result(text: String) -> ToolResult {
    ToolResult::Ok {
        text,
        structured: None,
    }
}

#[derive(Deserialize)]
struct CancelArguments {
    #[serde(default)]
    reason: String,
    #[serde(default)]
    delete: bool,
}

/// Nur eine Anfrage: abbrechen oder löschen kann allein der Benutzer (ADR 060).
fn cancel(call: &ToolCall, registry: &SessionRegistry) -> Result<ToolResult, String> {
    let arguments: CancelArguments = parse(call.arguments)?;
    check_length(
        "reason",
        arguments.reason.trim(),
        1,
        MAX_CANCEL_REASON_CHARS,
    )?;
    let view = registry.request_cancel(call.session_id, &arguments.reason, arguments.delete)?;
    announce(call, &view);
    Ok(ToolResult::Ok {
        text: "Anfrage liegt beim Benutzer.".to_owned(),
        structured: None,
    })
}

fn parse<T: for<'de> Deserialize<'de>>(arguments: &Value) -> Result<T, String> {
    serde_json::from_value(arguments.clone())
        .map_err(|error| format!("Eingabe nicht lesbar: {error}"))
}

fn answer(registry: &SessionRegistry, view: &ImplementationView, details: bool) -> ToolResult {
    ToolResult::Ok {
        text: registry.report_text(view, false, super::now_ms()),
        structured: structured_if(details, view),
    }
}

/// Der ganze View nur auf ausdrücklichen Wunsch: Claude reicht `structuredContent` statt des
/// Texts an das Modell weiter (ADR 058, gemessen 37 900 Zeichen je Aufruf).
fn structured_if<T: Serialize>(details: bool, value: &T) -> Option<Value> {
    if details {
        serde_json::to_value(value).ok()
    } else {
        None
    }
}

/// Die Oberfläche lädt die Umsetzung neu; ohne Fenster geht nichts verloren.
fn announce(call: &ToolCall, view: &ImplementationView) {
    let _ = call.app.emit(
        IMPLEMENTATION_CHANGED_EVENT,
        ImplementationChangedEvent {
            implementation: view.clone(),
        },
    );
}
