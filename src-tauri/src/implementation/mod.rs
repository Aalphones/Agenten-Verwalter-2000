//! Umsetzung eines Plans: Phasen, Stationen, Werkzeuge für den Agenten (ADR 048).
pub mod background;
pub mod brake;
pub mod changes;
pub mod hooks;
pub mod model;
pub mod report;
pub mod required_vars;
pub mod schedule;
pub mod start;
pub mod tools;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager};

use crate::agents::event::ModelId;
use crate::db::implementations::{
    ChangeRow, ImplementationRow, PhaseRow, StationRow, StoredImplementation,
};
use crate::db::report::NewEntry;
use crate::error::CommandError;
use crate::sessions::model::SessionStatus;
use crate::sessions::registry::SessionRegistry;
use crate::settings::model::OperatingMode;
use crate::station_hooks::{HookPoint, HookReport};
use background::{RunState, StationClosings, StationGates};
use brake::HoldReason;
use hooks::HookTexts;
use model::{
    ChangeSummary, ChangeView, ImplementationChangedEvent, ImplementationRemovedEvent,
    ImplementationView, OpenQuestion, PendingCancel, PhaseInput, PhaseView, StationInput,
    StationPlan, StationState, StationTier, StationView, vars_of,
};

pub const IMPLEMENTATION_CHANGED_EVENT: &str = "implementation://changed";
/// Nach dem Löschen einer Umsetzung (ADR 060), mit `ImplementationRemovedEvent`.
pub const IMPLEMENTATION_REMOVED_EVENT: &str = "implementation://removed";

/// So lange wartet eine Station nach der Fertigmeldung ihres Vorgängers, bevor sie startet.
pub const START_DELAY: Duration = Duration::from_secs(10);

/// Stufe der eingehängten Station nach einem Review mit Befund.
const FIX_STAGE: &str = "Fix-Runde";
/// Stufe der Station, deren Modell und Skill die Fix-Runde übernimmt.
const BUILD_STAGE: &str = "Umsetzung";
/// Stufe der Station, deren Modell und Skill die Fix-Runde übernimmt, wenn die Phase keine
/// Umsetzung hat (die Abschluss-Phase nach dem Gesamt-Review).
const CLOSING_STAGE: &str = "Abschluss";
/// Modell und Skill der Fix-Runde, wenn die Phase weder Umsetzung noch Abschluss hat: nie die
/// Review-Stufe der meldenden Station.
const FALLBACK_FIX_MODEL: ModelId = ModelId::Sonnet;
const FALLBACK_FIX_SKILL: &str = "implement";
/// Höchstens so viele Fix-Runden je Phase; danach entscheidet der Benutzer.
const MAX_FIX_ROUNDS: usize = 2;
const FIX_BRIEF: &str = "Behebe die Befunde der vorigen Review-Station (siehe Vorgänger).";
const FIX_LIMIT_HINT: &str = "Zwei Fix-Runden sind durch; frag den Benutzer (🔴).";

/// Countdowns und Startsperren der Stationen; liegt in der `SessionRegistry` (eigene Sperre, nie
/// zusammen mit einer anderen gehalten).
#[derive(Default)]
pub struct Countdowns {
    next_token: u64,
    /// Station → (Marke, Ende in ms).
    running: HashMap<String, (u64, f64)>,
    /// Stationen, deren Session gerade angelegt wird.
    starting: HashSet<String>,
    /// Station → (Marke, Grund) eines gehaltenen Starts (ADR 100).
    held: HashMap<String, (u64, HoldReason)>,
}

impl Countdowns {
    /// Ersetzt einen laufenden Countdown der Station und gibt die neue Marke zurück.
    pub fn begin(&mut self, station_id: &str, ends_at: f64) -> u64 {
        self.next_token += 1;
        self.running
            .insert(station_id.to_owned(), (self.next_token, ends_at));
        self.next_token
    }

    /// Hält den Start der Station; ein Countdown derselben Station endet. Gibt die Marke zurück.
    pub fn begin_hold(&mut self, station_id: &str, reason: HoldReason) -> u64 {
        self.running.remove(station_id);
        self.next_token += 1;
        self.held
            .insert(station_id.to_owned(), (self.next_token, reason));
        self.next_token
    }

    /// Der Grund, solange der Halt mit dieser Marke gilt.
    pub fn holds_hold(&self, station_id: &str, token: u64) -> Option<HoldReason> {
        self.held
            .get(station_id)
            .filter(|&&(held_token, _): &&(u64, HoldReason)| held_token == token)
            .map(|&(_, reason): &(u64, HoldReason)| reason)
    }

    /// `true`, wenn der Halt mit dieser Marke noch galt und jetzt `reason` trägt.
    pub fn set_hold_reason(&mut self, station_id: &str, token: u64, reason: HoldReason) -> bool {
        match self.held.get_mut(station_id) {
            Some(entry) if entry.0 == token => {
                entry.1 = reason;
                true
            }
            _ => false,
        }
    }

    /// `true`, wenn der Halt mit dieser Marke noch galt; er ist danach weg.
    pub fn take_hold(&mut self, station_id: &str, token: u64) -> bool {
        if self.holds_hold(station_id, token).is_some() {
            self.held.remove(station_id);
            return true;
        }
        false
    }

    /// `true`, wenn die Station gehalten war.
    pub fn cancel_hold(&mut self, station_id: &str) -> bool {
        self.held.remove(station_id).is_some()
    }

    /// Grund je gehaltener Station.
    pub fn holds(&self) -> HashMap<String, HoldReason> {
        self.held
            .iter()
            .map(
                |(station_id, &(_, reason)): (&String, &(u64, HoldReason))| {
                    (station_id.clone(), reason)
                },
            )
            .collect()
    }

    /// `true`, wenn der Countdown mit dieser Marke noch läuft; er ist danach beendet.
    pub fn take(&mut self, station_id: &str, token: u64) -> bool {
        if self
            .running
            .get(station_id)
            .is_some_and(|&(running_token, _): &(u64, f64)| running_token == token)
        {
            self.running.remove(station_id);
            return true;
        }
        false
    }

    pub fn cancel(&mut self, station_id: &str) -> bool {
        self.running.remove(station_id).is_some()
    }

    pub fn ends(&self) -> HashMap<String, f64> {
        self.running
            .iter()
            .map(|(station_id, &(_, ends_at)): (&String, &(u64, f64))| {
                (station_id.clone(), ends_at)
            })
            .collect()
    }

    pub fn claim_start(&mut self, station_id: &str) -> bool {
        self.starting.insert(station_id.to_owned())
    }

    pub fn release_start(&mut self, station_id: &str) {
        self.starting.remove(station_id);
    }

    /// `true`, solange die Session der Station angelegt wird; ihr Zustand steht dann noch nicht in
    /// der Ansicht.
    pub fn is_starting(&self, station_id: &str) -> bool {
        self.starting.contains(station_id)
    }
}

/// Eine Station mit Phase, wie Meldungen an den Agenten sie nennen.
#[derive(Debug, Clone)]
pub struct StationRef {
    pub phase_key: String,
    pub stage: String,
}

/// Was nach einer Fertigmeldung kommt.
#[derive(Debug, Default)]
pub struct CompleteOutcome {
    /// Stationen, die danach starten (Countdown) oder bereitstehen.
    pub next: Vec<StationRef>,
    /// Nichts startet von selbst: Halt, Automatik aus oder eine Station des Benutzers ist dran.
    pub waits_for_user: bool,
    pub is_finished: bool,
    pub hint: Option<String>,
}

impl CompleteOutcome {
    /// Der Satz, den der Agent als Antwort der Fertigmeldung liest.
    pub fn text(&self) -> String {
        let mut text = String::from("Station fertig gemeldet.");
        if self.is_finished {
            text.push_str(" Die Umsetzung ist fertig.");
        } else if self.waits_for_user || self.next.is_empty() {
            text.push_str(" Die Umsetzung wartet auf den Benutzer.");
        } else {
            let names: Vec<String> = self
                .next
                .iter()
                .map(|next: &StationRef| format!("Phase {} · {}", next.phase_key, next.stage))
                .collect();
            text.push_str(&format!(" Als Nächstes startet: {}.", names.join(", ")));
        }
        if let Some(hint) = &self.hint {
            text.push(' ');
            text.push_str(hint);
        }
        text
    }
}

/// Schickt die Umsetzung an die Oberfläche; ohne Fenster geht nichts verloren.
pub fn announce(app: &AppHandle, view: &ImplementationView) {
    let _ = app.emit(
        IMPLEMENTATION_CHANGED_EVENT,
        ImplementationChangedEvent {
            implementation: view.clone(),
        },
    );
}

/// Meldet der Oberfläche, dass die Umsetzung gelöscht ist.
pub fn announce_removed(app: &AppHandle, id: &str) {
    let _ = app.emit(
        IMPLEMENTATION_REMOVED_EVENT,
        ImplementationRemovedEvent { id: id.to_owned() },
    );
}

/// Meldet die Station fertig, hängt bei `fix_needed` Fix-Runde und zweites Review an und plant
/// die Stationen, die danach starten dürfen. Läuft im MCP-Thread oder im Tauri-Befehl, ohne dass
/// eine Sperre gehalten wird: die Registry nimmt Datenbank-, Vorhaben- und Session-Sperren selbst,
/// nacheinander.
pub fn complete_station(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
    result: &str,
    fix_needed: bool,
    bericht: Option<&str>,
    notes: Vec<NewEntry>,
) -> Result<CompleteOutcome, CommandError> {
    let deadline = background::deadline(Instant::now());
    let registry = app.state::<SessionRegistry>();
    let view = registry.implementation_view(implementation_id)?;
    let (followups, hint) =
        plan_completion(&view, station_id, fix_needed).map_err(CommandError::Implementation)?;
    // Der Agent liest den Satz als Fehler seines Werkzeug-Aufrufs; gespeichert ist noch nichts.
    // Mit Notizen ist die Lücke geschlossen.
    if notes.is_empty()
        && let Some(hint) = crate::report::completion_gap(app, &view, station_id)
    {
        return Err(CommandError::Implementation(hint.to_owned()));
    }
    // Jedes Gate lehnt ab, solange es scheitert (anders als die einmalige Berichtslücke).
    let gate = match collect_gate(app, &view, station_id, deadline) {
        RunState::Finished(gate) => gate,
        RunState::Running { elapsed } => {
            return Err(CommandError::Implementation(background::gate_running_text(
                elapsed,
            )));
        }
        RunState::Gone => {
            return Err(CommandError::Implementation(
                background::GATE_GONE_TEXT.to_owned(),
            ));
        }
    };
    if let Some(gate) = gate
        && gate.failed
    {
        return Err(CommandError::Implementation(gate.text));
    }
    let stored_bericht: Option<&str> = bericht
        .map(str::trim)
        .filter(|text: &&str| !text.is_empty());
    registry.store_station_completion(station_id, result.trim(), stored_bericht, &followups)?;
    let notes_hint =
        (!notes.is_empty()).then(|| {
            match crate::report::tools::store_completion_notes(app, implementation_id, notes) {
                Ok(numbers) => {
                    let names: Vec<String> = numbers
                        .iter()
                        .map(|number: &u32| format!("n{number}"))
                        .collect();
                    format!("Notizen angehängt: {}.", names.join(", "))
                }
                Err(error) => {
                    eprintln!("Notizen der Station {station_id} nicht gespeichert: {error}");
                    format!("Notizen nicht gespeichert: {error}")
                }
            }
        });
    let closing = ClosingTexts {
        result: result.trim().to_owned(),
        bericht: bericht
            .filter(|text: &&str| !text.trim().is_empty())
            .map(str::to_owned),
    };
    let closing_hint = match collect_closing(app, &view, station_id, closing, deadline) {
        RunState::Finished(report) => report.map(|report: HookReport| report.text),
        RunState::Running { .. } => Some(background::CLOSING_RUNNING_HINT.to_owned()),
        RunState::Gone => Some(background::CLOSING_GONE_HINT.to_owned()),
    };
    crate::report::on_station_completed(app, implementation_id, station_id);
    let mut outcome = after_completion(app, &registry, implementation_id)?;
    outcome.hint = join_hints(join_hints(hint, notes_hint), closing_hint);
    Ok(outcome)
}

/// Ergebnis der Abschluss-Schritte, die bei der Fertigmeldung noch liefen; `None`, wenn es für die
/// Station keine solchen gibt oder sie wieder offen ist (ADR 094).
pub fn pending_closing(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
) -> Option<String> {
    let view = app
        .state::<SessionRegistry>()
        .implementation_view(implementation_id)
        .ok()?;
    let (_, station) = find_station(&view, station_id)?;
    // Eine wieder aktive Station meldet neu fertig; ein altes Ergebnis darf das nicht abfangen.
    station.completed_at?;
    let closings = app.state::<StationClosings>();
    closings
        .0
        .collect(station_id, background::deadline(Instant::now()))
        .map(background::closing_text)
}

/// Texte für die Abschluss-Schritte, die der Hintergrund-Thread besitzen muss.
struct ClosingTexts {
    result: String,
    bericht: Option<String>,
}

/// Abschluss-Schritte nach dem Speichern im Hintergrund (ADR 094): warten bis `deadline`.
fn collect_closing(
    app: &AppHandle,
    view: &ImplementationView,
    station_id: &str,
    texts: ClosingTexts,
    deadline: Instant,
) -> RunState<Option<HookReport>> {
    let closings = app.state::<StationClosings>();
    let app = app.clone();
    let view = view.clone();
    let id = station_id.to_owned();
    // Alter null: ein liegengebliebenes Ergebnis einer früheren Meldung zählt nie.
    closings
        .0
        .collect_or_start(station_id, deadline, Duration::ZERO, move || {
            let registry = app.state::<SessionRegistry>();
            let texts = HookTexts {
                result: Some(&texts.result),
                bericht: texts.bericht.as_deref(),
            };
            run_station_hook(&registry, &view, &id, HookPoint::Abschluss, texts)
        })
}

/// Gate-Schritte der Station im Hintergrund (ADR 094): ein Ergebnis abholen oder bis `deadline`
/// warten.
fn collect_gate(
    app: &AppHandle,
    view: &ImplementationView,
    station_id: &str,
    deadline: Instant,
) -> RunState<Option<HookReport>> {
    let gates = app.state::<StationGates>();
    let app = app.clone();
    let view = view.clone();
    let id = station_id.to_owned();
    gates
        .0
        .collect_or_start(station_id, deadline, background::GATE_MAX_AGE, move || {
            let registry = app.state::<SessionRegistry>();
            run_station_hook(&registry, &view, &id, HookPoint::Gate, HookTexts::default())
        })
}

/// Stations-Skripte nur für Stationen des Agenten mit Session; die des Benutzers (Merge) lösen
/// keine aus.
fn run_station_hook(
    registry: &SessionRegistry,
    view: &ImplementationView,
    station_id: &str,
    point: HookPoint,
    texts: HookTexts<'_>,
) -> Option<HookReport> {
    let (phase, station) = find_station(view, station_id)?;
    if station.by_user {
        return None;
    }
    let session_id = station.session_id.as_deref()?;
    hooks::run_for_station(registry, point, view, phase, station, session_id, texts)
}

/// Hinweis des Plans und Ausgabe-Block der Abschluss-Schritte, durch eine Leerzeile getrennt.
fn join_hints(hint: Option<String>, closing: Option<String>) -> Option<String> {
    let parts: Vec<String> = [hint, closing]
        .into_iter()
        .flatten()
        .filter(|text: &String| !text.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("\n\n"))
}

/// Prüft die Fertigmeldung und liefert die Stationen, die dahinter einzuhängen sind (Fix-Runde und
/// zweites Review), sowie den Hinweis an den Agenten, wenn die Fix-Runden erschöpft sind.
pub fn plan_completion(
    view: &ImplementationView,
    station_id: &str,
    fix_needed: bool,
) -> Result<(Vec<StationRow>, Option<String>), String> {
    if view.cancelled_at.is_some() {
        return Err("Die Umsetzung ist abgebrochen; es gibt nichts mehr zu melden.".to_owned());
    }
    let (phase, station) = find_station(view, station_id)
        .ok_or_else(|| "Diese Station gehört nicht zur Umsetzung.".to_owned())?;
    // Nicht am Zustand prüfen: eine fertig gemeldete Station kann wieder aktiv sein.
    if station.completed_at.is_some() {
        return Err("Diese Station ist schon fertig gemeldet.".to_owned());
    }
    if !fix_needed {
        return Ok((Vec::new(), None));
    }
    if fix_rounds(phase) < MAX_FIX_ROUNDS {
        return Ok((fix_stations(phase, station), None));
    }
    Ok((Vec::new(), Some(FIX_LIMIT_HINT.to_owned())))
}

/// Stellt nach einer Fertigmeldung fest, was kommt: Ende, Halt oder die nächsten Stationen.
fn after_completion(
    app: &AppHandle,
    registry: &SessionRegistry,
    implementation_id: &str,
) -> Result<CompleteOutcome, CommandError> {
    let view = registry.implementation_view(implementation_id)?;
    let mut outcome = CompleteOutcome::default();
    if view.stations_done == view.stations_total {
        registry.store_implementation_flags(
            implementation_id,
            view.auto_start,
            false,
            Some(now_ms()),
        )?;
        outcome.is_finished = true;
    } else if view.stop_after_current {
        registry.store_implementation_flags(implementation_id, false, false, None)?;
        outcome.waits_for_user = true;
    } else if view.auto_start {
        outcome.next = start::schedule_ready(app, implementation_id)?;
        outcome.waits_for_user = outcome.next.is_empty();
    } else {
        outcome.waits_for_user = true;
    }
    announce(app, &registry.implementation_view(implementation_id)?);
    Ok(outcome)
}

fn find_station<'a>(
    view: &'a ImplementationView,
    station_id: &str,
) -> Option<(&'a PhaseView, &'a StationView)> {
    view.phases.iter().find_map(|phase: &PhaseView| {
        phase
            .stations
            .iter()
            .find(|station: &&StationView| station.id == station_id)
            .map(|station: &StationView| (phase, station))
    })
}

fn fix_rounds(phase: &PhaseView) -> usize {
    phase
        .stations
        .iter()
        .filter(|station: &&StationView| station.stage == FIX_STAGE)
        .count()
}

/// Fix-Runde (Betriebsart, Modell, Aufwand und Skill der letzten Umsetzungs-Station der Phase,
/// sonst der letzten Abschluss-Station, sonst `implement` auf Sonnet) und danach noch einmal die
/// Stufe der meldenden Station. Trägt die Phase `fix_model` bzw. `followup_review_model`, läuft die
/// Fix-Runde bzw. das erneute Review mit diesem Modell und der Betriebsart Claude (ADR 095);
/// Aufwand, Stufe und Skill bleiben die der Vorlage.
fn fix_stations(phase: &PhaseView, reporting: &StationView) -> Vec<StationRow> {
    let last_of = |stage: &str| {
        phase
            .stations
            .iter()
            .rev()
            .find(|station: &&StationView| station.stage == stage)
    };
    // Ohne Vorbild bleibt die Betriebsart offen: die Fix-Runde erbt sie beim Start.
    let (mut fix_plan, fix_skill, fix_tier) =
        match last_of(BUILD_STAGE).or_else(|| last_of(CLOSING_STAGE)) {
            Some(source) => (source.plan(), source.skill.clone(), source.tier),
            None => (
                StationPlan {
                    model: Some(FALLBACK_FIX_MODEL),
                    ..StationPlan::default()
                },
                Some(FALLBACK_FIX_SKILL.to_owned()),
                None,
            ),
        };
    if let Some(model) = phase.fix_model.clone() {
        force_claude_model(&mut fix_plan, model);
    }
    let mut review_plan = reporting.plan();
    if let Some(model) = phase.followup_review_model.clone() {
        force_claude_model(&mut review_plan, model);
    }
    let row = |stage: String,
               plan: StationPlan,
               tier: Option<StationTier>,
               skill: Option<String>,
               brief: String| StationRow {
        id: uuid::Uuid::new_v4().to_string(),
        phase_id: phase.id.clone(),
        position: 0,
        stage,
        tier,
        model: plan.model,
        effort: plan.effort,
        operating_mode: plan.operating_mode,
        codex_model: plan.codex_model,
        local_model: plan.local_model,
        by_user: false,
        skill,
        brief,
        session_id: None,
        started_at: None,
        completed_at: None,
        result: None,
    };
    vec![
        row(
            FIX_STAGE.to_owned(),
            fix_plan,
            fix_tier,
            fix_skill,
            FIX_BRIEF.to_owned(),
        ),
        row(
            reporting.stage.clone(),
            review_plan,
            reporting.tier,
            reporting.skill.clone(),
            reporting.brief.clone(),
        ),
    ]
}

/// Setzt das Claude-Modell samt Betriebsart: ein geerbtes Codex-Modell machte es sonst wirkungslos.
fn force_claude_model(plan: &mut StationPlan, model: ModelId) {
    plan.model = Some(model);
    plan.operating_mode = Some(OperatingMode::Claude);
    plan.codex_model = None;
    plan.local_model = None;
}

/// Was eine Station von ihrer Session wissen muss; die Registry liest es kurz unter der
/// Session-Sperre.
#[derive(Debug, Clone)]
pub struct SessionLive {
    pub status: SessionStatus,
    pub number: u32,
    /// Abgeschlossene Abschnitte + laufender.
    pub running_ms: f64,
    /// Älteste offene Anfrage — Rückfrage oder Rechte-Abfrage.
    pub open_question: Option<OpenQuestion>,
    pub last_activity_at: f64,
    pub unread: bool,
    /// Ein Hintergrund-Befehl läuft nach der abgegebenen Antwort noch (ADR 032).
    pub awaits_script: bool,
    /// Die Session wartet aufs Kontingent und wird zu diesem Zeitpunkt (ms) weitergeschickt (ADR 063).
    pub resumes_at: Option<f64>,
    /// Die Reset-Zeit ist erreicht, die Speicherbremse hält das Weiterschicken (ADR 100).
    pub resume_held: bool,
}

/// Baut die Ansicht aus den Zeilen. `live` enthält die Sessions der Stationen, `numbers` die
/// Nummern aller Sessions des Vorhabens (für Plan-Änderungen), `countdowns` das Ende der laufenden
/// Countdowns je Station, `holds` den Grund je gehaltener Station (ADR 100).
pub fn build_view(
    stored: &StoredImplementation,
    live: &HashMap<String, SessionLive>,
    numbers: &HashMap<String, u32>,
    countdowns: &HashMap<String, f64>,
    holds: &HashMap<String, HoldReason>,
) -> ImplementationView {
    let row = &stored.row;
    let mut phases: Vec<PhaseView> = stored
        .phases
        .iter()
        .map(|phase: &PhaseRow| PhaseView {
            id: phase.id.clone(),
            key: phase.key.clone(),
            title: phase.title.clone(),
            description: phase.description.clone(),
            wave: phase.wave,
            mark: phase.mark,
            vars: phase.vars.clone(),
            fix_model: phase.fix_model.clone(),
            followup_review_model: phase.followup_review_model.clone(),
            stations: stored
                .stations
                .iter()
                .filter(|station: &&StationRow| station.phase_id == phase.id)
                .map(|station: &StationRow| station_view(station, live))
                .collect(),
        })
        .collect();
    // In einer abgebrochenen Umsetzung startet nichts mehr; ihre offenen Stationen bleiben wartend.
    if row.cancelled_at.is_none() {
        settle_waiting(&mut phases, countdowns, holds);
    }
    let pending_cancel: Option<PendingCancel> = row
        .pending_cancel
        .as_deref()
        .and_then(|json: &str| serde_json::from_str::<PendingCancel>(json).ok());
    let all_stations: Vec<&StationView> = phases
        .iter()
        .flat_map(|phase: &PhaseView| phase.stations.iter())
        .collect();
    let stations_done = count(
        all_stations
            .iter()
            .copied()
            .filter(|station: &&StationView| is_done(station))
            .count(),
    );
    let current_phase = phases
        .iter()
        .position(|phase: &PhaseView| !phase.stations.iter().all(is_done))
        .unwrap_or(phases.len().saturating_sub(1));
    let urgency = all_stations
        .iter()
        .map(|station: &&StationView| station.state)
        .max_by_key(|state: &StationState| state.urgency_rank())
        .unwrap_or(StationState::Done);
    let mut last_activity_at = row.created_at;
    let mut unread = false;
    for station in &all_stations {
        if let Some(completed_at) = station.completed_at {
            last_activity_at = last_activity_at.max(completed_at);
        }
        if let Some(session) = station
            .session_id
            .as_ref()
            .and_then(|session_id: &String| live.get(session_id))
        {
            last_activity_at = last_activity_at.max(session.last_activity_at);
            unread |= session.unread;
        }
    }
    ImplementationView {
        id: row.id.clone(),
        project_id: row.project_id.clone(),
        name: row.name.clone(),
        source: row.source.clone(),
        created_at: row.created_at,
        finished_at: row.finished_at,
        auto_start: row.auto_start,
        stop_after_current: row.stop_after_current,
        vars: row.vars.clone(),
        stations_total: count(all_stations.len()),
        stations_done,
        current_phase: count(current_phase + 1),
        urgency,
        last_activity_at,
        unread,
        changes: stored
            .changes
            .iter()
            .map(|change: &ChangeRow| change_view(change, numbers))
            .collect(),
        cancelled_at: row.cancelled_at,
        pending_cancel,
        phases,
    }
}

fn station_view(station: &StationRow, live: &HashMap<String, SessionLive>) -> StationView {
    let session = station
        .session_id
        .as_ref()
        .and_then(|session_id: &String| live.get(session_id));
    let live_state = session.map(state_of);
    // Fertig gemeldet bleibt fertig — außer die Session arbeitet wieder (Rückfrage, Nachbesserung):
    // dann zählt der Live-Zustand, damit die Station als aktiv erscheint und in der Leiste auftaucht.
    let state = match (station.completed_at, live_state) {
        (Some(_), Some(live)) if is_active(live) => live,
        (Some(_), _) => StationState::Done,
        (None, live) => live.unwrap_or(StationState::Pending),
    };
    StationView {
        id: station.id.clone(),
        position: station.position,
        stage: station.stage.clone(),
        tier: station.tier,
        recommended_model: station.tier.map(StationTier::claude_model),
        // Ein geplantes Claude-Modell legt Claude fest: sonst erbte die Station die Betriebsart der
        // Vorgängerin, und ein dort auf Codex umgestellter Lauf schleppte alle Folgestationen mit.
        operating_mode: station
            .operating_mode
            .or(station.model.as_ref().map(|_| OperatingMode::Claude)),
        model: station.model.clone(),
        codex_model: station.codex_model.clone(),
        local_model: station.local_model.clone(),
        effort: station.effort,
        by_user: station.by_user,
        skill: station.skill.clone(),
        brief: station.brief.clone(),
        session_id: station.session_id.clone(),
        session_number: session.map(|session: &SessionLive| session.number),
        state,
        starts_at: None,
        started_at: station.started_at,
        completed_at: station.completed_at,
        result: station.result.clone(),
        resumes_at: session
            .filter(|_| state == StationState::WaitsForLimit)
            .and_then(|session: &SessionLive| session.resumes_at),
        resume_held: session
            .filter(|_| state == StationState::WaitsForLimit)
            .is_some_and(|session: &SessionLive| session.resume_held),
        open_question: session
            .filter(|_| state == StationState::Asking)
            .and_then(|session: &SessionLive| session.open_question.clone()),
        running_ms: session.map_or(0.0, |session: &SessionLive| session.running_ms),
    }
}

/// Fertig heißt gemeldet: eine Antwort ohne Meldung wartet auf den Benutzer — außer ein
/// Hintergrund-Befehl läuft noch, dann wartet die Station auf den Befehl, oder sie wartet nach einem
/// Limit-Stopp aufs Kontingent.
fn state_of(session: &SessionLive) -> StationState {
    match session.status {
        SessionStatus::Completed if session.resumes_at.is_some() => StationState::WaitsForLimit,
        SessionStatus::Completed if session.awaits_script => StationState::WaitsForScript,
        SessionStatus::Starting | SessionStatus::New => StationState::Starting,
        SessionStatus::Running => StationState::Running,
        SessionStatus::Waiting => StationState::Asking,
        SessionStatus::Completed | SessionStatus::Paused => StationState::WaitsForYou,
        SessionStatus::Error | SessionStatus::Cancelled => StationState::Error,
    }
}

/// Die Session arbeitet gerade oder wartet auf etwas, das sie selbst angestoßen hat.
fn is_active(state: StationState) -> bool {
    matches!(
        state,
        StationState::Starting
            | StationState::Running
            | StationState::WaitsForScript
            | StationState::WaitsForLimit
            | StationState::Asking
    )
}

/// Stationen ohne Session, die starten dürfen: eine Station des Benutzers wartet auf ihn, eine des
/// Agenten zählt herunter, ist von der Speicherbremse oder der Obergrenze gehalten (ADR 100) oder
/// ist bereit (▶). Nach einem App-Neustart läuft weder Countdown noch Halt; die Station ist dann
/// bereit.
fn settle_waiting(
    phases: &mut [PhaseView],
    countdowns: &HashMap<String, f64>,
    holds: &HashMap<String, HoldReason>,
) {
    let startable: Vec<String> = phases
        .iter()
        .flat_map(|phase: &PhaseView| phase.stations.iter())
        .filter(|station: &&StationView| {
            station.session_id.is_none() && station.state == StationState::Pending
        })
        .filter(|station: &&StationView| schedule::may_start(phases, &station.id))
        .map(|station: &StationView| station.id.clone())
        .collect();
    for station in phases
        .iter_mut()
        .flat_map(|phase: &mut PhaseView| phase.stations.iter_mut())
    {
        if !startable.contains(&station.id) {
            continue;
        }
        if station.by_user {
            station.state = StationState::WaitsForYou;
        } else if let Some(&ends_at) = countdowns.get(&station.id) {
            station.state = StationState::Countdown;
            station.starts_at = Some(ends_at);
        } else if let Some(&reason) = holds.get(&station.id) {
            station.state = match reason {
                HoldReason::Memory => StationState::WaitsForMemory,
                HoldReason::Slot => StationState::WaitsForSlot,
            };
        } else {
            station.state = StationState::Ready;
        }
    }
}

fn change_view(change: &ChangeRow, numbers: &HashMap<String, u32>) -> ChangeView {
    let session_id = change.session_id.clone().unwrap_or_default();
    ChangeView {
        id: change.id.clone(),
        at: change.at,
        session_number: numbers.get(&session_id).copied().unwrap_or(0),
        session_id,
        summary: serde_json::from_str::<ChangeSummary>(&change.summary).unwrap_or_default(),
        after_station_id: change.after_station_id.clone(),
        stations_before: change.stations_before,
        stations_after: change.stations_after,
    }
}

/// Fertig heißt fertig gemeldet. Nicht am Zustand prüfen: die Station meldet sich während ihrer
/// Antwort fertig und zeigt dann noch „läuft“ — die Folgestation muss trotzdem starten dürfen.
pub fn is_done(station: &StationView) -> bool {
    station.completed_at.is_some()
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

pub fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed: Duration| elapsed.as_secs_f64() * 1000.0)
}

/// Die Zeilen einer neuen Umsetzung aus geprüften Eingaben (`model::validate`).
pub fn new_rows(
    project_id: &str,
    created_by_session_id: &str,
    name: &str,
    source: &str,
    inputs: &[PhaseInput],
    vars: BTreeMap<String, String>,
    now_ms: f64,
) -> (ImplementationRow, Vec<PhaseRow>, Vec<StationRow>) {
    let id = uuid::Uuid::new_v4().to_string();
    let row = ImplementationRow {
        id: id.clone(),
        project_id: project_id.to_owned(),
        name: name.trim().to_owned(),
        source: source.trim().to_owned(),
        created_by_session_id: Some(created_by_session_id.to_owned()),
        created_at: now_ms,
        finished_at: None,
        pending_change: None,
        auto_start: true,
        stop_after_current: false,
        cancelled_at: None,
        pending_cancel: None,
        vars,
    };
    let (phases, stations) = phase_rows(&id, inputs, 0);
    (row, phases, stations)
}

/// Phasen und Stationen ab Position `first_position`.
pub fn phase_rows(
    implementation_id: &str,
    inputs: &[PhaseInput],
    first_position: u32,
) -> (Vec<PhaseRow>, Vec<StationRow>) {
    let mut phases: Vec<PhaseRow> = Vec::with_capacity(inputs.len());
    let mut stations: Vec<StationRow> = Vec::new();
    for (offset, input) in (first_position..).zip(inputs) {
        let phase_id = uuid::Uuid::new_v4().to_string();
        stations.extend(station_rows(&phase_id, &input.stations));
        phases.push(PhaseRow {
            id: phase_id,
            implementation_id: implementation_id.to_owned(),
            position: offset,
            key: input.key.trim().to_owned(),
            title: input.title.trim().to_owned(),
            description: input
                .description
                .clone()
                .unwrap_or_default()
                .trim()
                .to_owned(),
            wave: input.wave,
            mark: None,
            vars: vars_of(input.vars.as_ref()),
            fix_model: input.fix_model_id(),
            followup_review_model: input.followup_review_model_id(),
        });
    }
    (phases, stations)
}

/// Neue Stationen der Phase `phase_id`, Positionen ab 0 in Eingabe-Reihenfolge.
pub fn station_rows(phase_id: &str, inputs: &[StationInput]) -> Vec<StationRow> {
    (0..)
        .zip(inputs)
        .map(|(position, station): (u32, &StationInput)| {
            let plan: StationPlan = station.plan();
            StationRow {
                id: uuid::Uuid::new_v4().to_string(),
                phase_id: phase_id.to_owned(),
                position,
                stage: station.stage.trim().to_owned(),
                tier: station.tier_id(),
                model: plan.model,
                effort: plan.effort,
                operating_mode: plan.operating_mode,
                codex_model: plan.codex_model,
                local_model: plan.local_model,
                by_user: station.is_by_user(),
                skill: station.skill_name(),
                brief: station.brief.clone().unwrap_or_default().trim().to_owned(),
                session_id: None,
                started_at: None,
                completed_at: None,
                result: None,
            }
        })
        .collect()
}
