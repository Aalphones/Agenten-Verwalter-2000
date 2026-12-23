//! Stationen starten (ADR 048): Countdown, frische Session, erste Nachricht. Muster:
//! `sessions/auto_handoff.rs`. Alles hier läuft ohne gehaltene Sperre; die Registry nimmt ihre
//! Sperren selbst, nacheinander.
use std::thread;

use tauri::{AppHandle, Manager};

use super::brake;
use super::hooks::{self, HookTexts};
use super::model::{ImplementationView, PhaseView, StationState, StationTier, StationView};
use super::{START_DELAY, StationRef, announce, find_station, now_ms, schedule};
use crate::agents::availability::AvailabilityService;
use crate::agents::claude::local;
use crate::agents::event::Effort;
use crate::agents::models::{AgentModel, AgentModels};
use crate::changes::model::ChangesReach;
use crate::codex::models::CodexService;
use crate::error::CommandError;
use crate::gemini::models::GeminiService;
use crate::git::model::{GitEntryStatus, GitOperation, GitOwnCommit, GitSessionStatus};
use crate::git::status;
use crate::lmstudio;
use crate::report;
use crate::sessions::model::SessionSummary;
use crate::sessions::registry::SessionRegistry;
use crate::settings::model::{OperatingMode, TranslatorAgent};
use crate::station_hooks::HookPoint;
use crate::vault;

const HELD_BY_CANCEL: &str =
    "Eine Anfrage zum Abbrechen liegt vor; erst bestätigen oder verwerfen.";
const IS_CANCELLED: &str = "Die Umsetzung ist abgebrochen.";
const CODEX_UNAVAILABLE: &str = "Codex ist auf diesem Rechner nicht eingerichtet — wähle auf der \
    Karte eine andere Betriebsart.";
const GEMINI_UNAVAILABLE: &str = "Gemini ist auf diesem Rechner nicht eingerichtet — wähle auf der \
    Karte eine andere Betriebsart.";
const LM_STUDIO_OFF: &str =
    "LM Studio läuft nicht — starte es oder wähle auf der Karte eine andere Betriebsart.";
const NO_LOCAL_MODEL: &str =
    "Kein lokales Modell gewählt — wähle auf der Karte eins oder eine andere Betriebsart.";

/// Mehr Commit-Betreffe je Eintrag würden die erste Nachricht aufblähen.
const MAX_GIT_COMMITS: usize = 3;

const FIRST_MESSAGE_FOOTER: &str = "Melde diese Station mit dem Werkzeug \
    implementation_complete_station fertig, mit einer Zeile Ergebnis. Endet deine Antwort ohne \
    diese Meldung, wartet die Umsetzung auf den Benutzer. Gib keine Einstiegszeile aus.";

/// Steht nur bei eingeschaltetem Review-Bericht da: sonst verwirft die Fertigmeldung die `notes`.
const NOTES_REQUEST: &str = "Erklärungen für den Review-Bericht gibst du bei der Fertigmeldung \
    als notes mit.";

/// Die erste Nachricht einer noch nicht gestarteten Station, nur mit den festen Teilen: Git-Lage,
/// Vault-Hinweise, Skript-Texte und Berichtsschritte kommen erst beim Start dazu.
pub fn preview_message(
    app: &AppHandle,
    view: &ImplementationView,
    phase: &PhaseView,
    station: &StationView,
) -> String {
    let message: String = first_message(view, phase, station, &[], &[], "", &[]);
    with_notes_request(app, message)
}

fn with_notes_request(app: &AppHandle, message: String) -> String {
    if report::is_switched_off(app) {
        return message;
    }
    format!("{message}\n{NOTES_REQUEST}")
}

/// Die erste Nachricht der Session einer Station. `/<skill>` steht allein in der ersten Zeile,
/// weil die Kommandozeile einen Befehl nur am Anfang erkennt.
pub fn first_message(
    view: &ImplementationView,
    phase: &PhaseView,
    station: &StationView,
    git_lines: &[String],
    vault_lines: &[String],
    hook_text: &str,
    bericht_steps: &[String],
) -> String {
    let mut lines: Vec<String> = Vec::new();
    if let Some(skill) = &station.skill {
        lines.push(format!("/{skill}"));
    }
    lines.push(format!(
        "Station: Phase {} „{}“ · {}",
        phase.key, phase.title, station.stage
    ));
    if view.source.is_empty() {
        lines.push(format!("Umsetzung: {}", view.name));
    } else {
        lines.push(format!(
            "Umsetzung: {} — Quelle: {}",
            view.name, view.source
        ));
    }
    if !phase.description.is_empty() {
        lines.push(format!("Phase: {}", phase.description));
    }
    if !station.brief.is_empty() {
        lines.push(format!("Auftrag: {}", station.brief));
    }
    let predecessors: Vec<String> = view
        .phases
        .iter()
        .flat_map(|candidate: &PhaseView| {
            candidate
                .stations
                .iter()
                .map(move |done: &StationView| (candidate, done))
        })
        .filter(|(_, done): &(&PhaseView, &StationView)| done.state == StationState::Done)
        .map(|(candidate, done): (&PhaseView, &StationView)| {
            let number = done
                .session_number
                .map(|number: u32| format!(" (#{number})"))
                .unwrap_or_default();
            let result = done.result.as_deref().unwrap_or("ohne Ergebnis");
            format!(
                "- Phase {} · {}{number}: {result}",
                candidate.key, done.stage
            )
        })
        .collect();
    if !predecessors.is_empty() {
        lines.push("Vorgänger:".to_owned());
        lines.extend(predecessors);
    }
    if !git_lines.is_empty() {
        lines.push("Git-Lage:".to_owned());
        lines.extend(git_lines.iter().cloned());
    }
    lines.extend(vault_lines.iter().cloned());
    if !hook_text.is_empty() {
        lines.push(hook_text.to_owned());
    }
    lines.push(String::new());
    if !bericht_steps.is_empty() {
        lines.push(format!(
            "Die Abschluss-Skripte dieses Projekts führen nach deiner Fertigmeldung aus: {}.              Gib dafür `bericht` mit deinem vollen Stationskommentar mit und führe diese Schritte              nicht selbst aus.",
            bericht_steps.join(", ")
        ));
    }
    lines.push(FIRST_MESSAGE_FOOTER.to_owned());
    lines.join("\n")
}

/// Die Git-Lage des Vorhabens für die erste Nachricht: eine Zeile je Eintrag der Changes.
pub fn git_lines(status: &GitSessionStatus) -> Vec<String> {
    status.entries.iter().map(entry_line).collect()
}

fn entry_line(entry: &GitEntryStatus) -> String {
    if let Some(error) = &entry.error {
        return format!("- {}: Git-Zustand nicht lesbar ({error})", entry.key);
    }
    let branch: &str = entry.branch.as_deref().unwrap_or("losgelöster HEAD");
    let mut line: String = format!("- {}: Branch {branch}", entry.key);
    if let Some(upstream) = &entry.upstream {
        line.push_str(&format!(" → {upstream}"));
    }
    line.push_str(&format!(
        ", ↑{} ↓{}, {} fremde Änderungen",
        entry.ahead,
        entry.behind,
        entry.foreign.len()
    ));
    if !entry.conflicted.is_empty() {
        line.push_str(&format!(", Konflikte: {}", entry.conflicted.len()));
    }
    match entry.operation {
        GitOperation::None => {}
        GitOperation::Merge => line.push_str(", Merge läuft"),
        GitOperation::Rebase => line.push_str(", Rebase läuft"),
    }
    if !entry.commits.is_empty() {
        let recent: Vec<String> = entry
            .commits
            .iter()
            .take(MAX_GIT_COMMITS)
            .map(|commit: &GitOwnCommit| format!("{} {}", commit.short_id, commit.subject))
            .collect();
        line.push_str(&format!("; zuletzt: {}", recent.join("; ")));
    }
    line
}

/// Plant für jede Station, die jetzt starten darf, einen Countdown; gibt die geplanten zurück.
/// Stationen des Benutzers und solche mit laufendem Countdown bleiben außen vor.
pub fn schedule_ready(
    app: &AppHandle,
    implementation_id: &str,
) -> Result<Vec<StationRef>, CommandError> {
    let registry = app.state::<SessionRegistry>();
    let view = registry.implementation_view(implementation_id)?;
    let mut scheduled: Vec<StationRef> = Vec::new();
    // Abgebrochen oder Anfrage offen (ADR 060): nichts wird geplant.
    if view.cancelled_at.is_some() || view.pending_cancel.is_some() {
        announce(app, &view);
        return Ok(scheduled);
    }
    for phase in &view.phases {
        for station in &phase.stations {
            if station.state != StationState::Ready || station.by_user {
                continue;
            }
            schedule_station(app, implementation_id, &station.id)?;
            scheduled.push(StationRef {
                phase_key: phase.key.clone(),
                stage: station.stage.clone(),
            });
        }
    }
    announce(app, &registry.implementation_view(implementation_id)?);
    Ok(scheduled)
}

/// Beginnt den Countdown der Station und startet den Zeitgeber.
fn schedule_station(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
) -> Result<(), CommandError> {
    let registry = app.state::<SessionRegistry>();
    let ends_at: f64 = now_ms() + START_DELAY.as_secs_f64() * 1000.0;
    let token: u64 = registry.begin_countdown(station_id, ends_at);
    let thread_app: AppHandle = app.clone();
    let thread_implementation: String = implementation_id.to_owned();
    let thread_station: String = station_id.to_owned();
    let spawned = thread::Builder::new()
        .name("implementation-start".to_owned())
        .spawn(move || {
            thread::sleep(START_DELAY);
            fire(&thread_app, &thread_implementation, &thread_station, token);
        });
    if let Err(error) = spawned {
        let _ = registry.take_countdown(station_id, token);
        return Err(CommandError::Implementation(format!(
            "Zeitgeber nicht gestartet: {error}"
        )));
    }
    Ok(())
}

/// Läuft im Thread des Zeitgebers. Die Marke entscheidet, ob der Countdown noch gilt; Abbrechen,
/// ▶ und Ausschalten der Automatik haben ihn schon entfernt.
fn fire(app: &AppHandle, implementation_id: &str, station_id: &str, token: u64) {
    let registry = app.state::<SessionRegistry>();
    if !registry.take_countdown(station_id, token) {
        return;
    }
    let Ok(view) = registry.implementation_view(implementation_id) else {
        return;
    };
    if view.stop_after_current {
        // „Anhalten nach dieser Session“ greift: der Halt ist eingelöst, nichts startet.
        if let Err(error) =
            registry.store_implementation_flags(implementation_id, false, false, view.finished_at)
        {
            eprintln!("Halt der Umsetzung nicht gespeichert: {error}");
        }
    } else if view.auto_start {
        // Speicherbremse und Obergrenze (ADR 100) entscheiden, ob jetzt gestartet wird.
        match brake::start_or_hold(app, implementation_id, station_id) {
            Ok(true) => return,
            Ok(false) => {}
            Err(error) => eprintln!("Station nicht automatisch gestartet: {error}"),
        }
    }
    // Nicht gestartet: die Station steht wieder bereit (▶) oder wartet, die Oberfläche zeigt das.
    if let Ok(fresh) = registry.implementation_view(implementation_id) {
        announce(app, &fresh);
    }
}

/// Startet die Station sofort: frische Session, Bindung, Name, Plan-Werte, erste Nachricht. Ein
/// laufender Countdown wird beendet.
pub fn start_now(
    app: &AppHandle,
    implementation_id: &str,
    station_id: &str,
) -> Result<(), CommandError> {
    let registry = app.state::<SessionRegistry>();
    if !registry.claim_start(station_id) {
        return Err(CommandError::Implementation(
            "Die Station startet schon.".to_owned(),
        ));
    }
    let result = start_claimed(app, &registry, implementation_id, station_id);
    registry.release_start(station_id);
    result
}

fn start_claimed(
    app: &AppHandle,
    registry: &SessionRegistry,
    implementation_id: &str,
    station_id: &str,
) -> Result<(), CommandError> {
    let _ = registry.cancel_countdown(station_id);
    let _ = registry.cancel_hold(station_id);
    let view = registry.implementation_view(implementation_id)?;
    // Deckt auch den Zeitgeber ab: `fire` startet nur über `start_now`.
    if view.cancelled_at.is_some() {
        return Err(CommandError::Implementation(IS_CANCELLED.to_owned()));
    }
    if view.pending_cancel.is_some() {
        return Err(CommandError::Implementation(HELD_BY_CANCEL.to_owned()));
    }
    let (phase, station) = find_station(&view, station_id).ok_or_else(|| {
        CommandError::Implementation("Diese Station gehört nicht zur Umsetzung.".to_owned())
    })?;
    if station.session_id.is_some() || station.state == StationState::Done {
        return Err(CommandError::Implementation(
            "Die Station hat schon begonnen.".to_owned(),
        ));
    }
    if station.by_user {
        return Err(CommandError::Implementation(
            "Diese Station erledigst du selbst.".to_owned(),
        ));
    }
    if !schedule::may_start(&view.phases, station_id) {
        return Err(CommandError::Implementation(
            "Die Vorgänger dieser Station sind noch nicht fertig.".to_owned(),
        ));
    }
    // Vor dem Anlegen: sonst bliebe bei einer fehlenden Betriebsart eine leere Session zurück.
    let mode: OperatingMode = startable_mode(app, registry, &view.project_id, station)?;
    let created: SessionSummary = registry.create_fresh_in_project(&view.project_id)?;
    registry.bind_station(app, implementation_id, station_id, &created.id)?;
    if phase.mark.is_some() {
        registry.clear_phase_mark(&phase.id)?;
    }
    registry.rename(
        app,
        &created.id,
        &format!("Phase {} · {}", phase.key, station.stage),
    )?;
    apply_plan(app, registry, &created, station, mode)?;
    announce(app, &registry.implementation_view(implementation_id)?);
    let git: Vec<String> = match registry
        .changes_input(&created.id, ChangesReach::Project)
        .and_then(|input| {
            let busy = registry.busy_in_project(&created.id)?;
            Ok(status::session_status(&input, busy))
        }) {
        Ok(found) => git_lines(&found),
        Err(error) => {
            registry.log_session_line(&created.id, format!("Git-Lage nicht ermittelt: {error}"));
            Vec::new()
        }
    };
    let vault_lines: Vec<String> = match vault::brief_lines(app, &phase.title, &phase.description) {
        Ok(found) => found,
        Err(error) => {
            registry.log_session_line(
                &created.id,
                format!("Vault-Treffer nicht ermittelt: {error}"),
            );
            Vec::new()
        }
    };
    let (hook_text, bericht_steps): (String, Vec<String>) = match hooks::run_for_station(
        registry,
        HookPoint::Start,
        &view,
        phase,
        station,
        &created.id,
        HookTexts::default(),
    ) {
        Some(report) => (report.text, report.bericht_steps),
        None => (String::new(), Vec::new()),
    };
    let message: String = first_message(
        &view,
        phase,
        station,
        &git,
        &vault_lines,
        &hook_text,
        &bericht_steps,
    );
    let message: String = with_notes_request(app, message);
    // Vor dem Senden: so steht der gesendete Text auch dann fest, wenn die Session sofort endet.
    if let Err(error) = registry.store_station_first_message(station_id, &message) {
        registry.log_session_line(
            &created.id,
            format!("Erste Nachricht nicht gespeichert: {error}"),
        );
    }
    if let Err(error) = registry.send(app, &created.id, &message, &[], &[]) {
        registry.log_session_line(
            &created.id,
            format!("Erste Nachricht nicht gesendet: {error}"),
        );
        return Err(error);
    }
    Ok(())
}

/// Die Betriebsart, mit der die Station liefe — die eigene, sonst die geerbte —, sofern sie auf
/// diesem Rechner gerade starten kann (ADR 079). Fragt bei den lokalen Betriebsarten LM Studio.
fn startable_mode(
    app: &AppHandle,
    registry: &SessionRegistry,
    project_id: &str,
    station: &StationView,
) -> Result<OperatingMode, CommandError> {
    let (inherited_mode, inherited_local_model) = registry.inherited_agent(project_id)?;
    let mode: OperatingMode = station.operating_mode.unwrap_or(inherited_mode);
    let local_model: Option<&str> = station
        .local_model
        .as_deref()
        .or(inherited_local_model.as_deref());
    let obstacle: Option<String> = match mode {
        OperatingMode::Claude => None,
        OperatingMode::Gemini => (!app.state::<AvailabilityService>().is_gemini_usable())
            .then(|| GEMINI_UNAVAILABLE.to_owned()),
        OperatingMode::Codex => (!app.state::<AvailabilityService>().is_codex_usable())
            .then(|| CODEX_UNAVAILABLE.to_owned()),
        OperatingMode::ClaudeCodeLocal | OperatingMode::Standalone => {
            local::resolve(mode, local_model)
                .is_err()
                .then(|| local_obstacle(local_model))
        }
    };
    match obstacle {
        Some(reason) => Err(CommandError::Implementation(reason)),
        None => Ok(mode),
    }
}

/// Warum eine lokale Betriebsart nicht startet. Eigene Sätze, weil die von `local::resolve` zum
/// erneuten Senden raten und hier noch nichts gesendet ist.
fn local_obstacle(local_model: Option<&str>) -> String {
    if lmstudio::list().error.is_some() {
        return LM_STUDIO_OFF.to_owned();
    }
    match local_model {
        Some(model) => format!(
            "Das Modell „{model}“ ist in LM Studio nicht geladen — lade es dort oder wähle auf der \
             Karte eine andere Betriebsart."
        ),
        None => NO_LOCAL_MODEL.to_owned(),
    }
}

/// Überträgt die Plan-Werte vor der ersten Nachricht auf die frische Session; `mode` ist die
/// Betriebsart, mit der sie läuft.
fn apply_plan(
    app: &AppHandle,
    registry: &SessionRegistry,
    created: &SessionSummary,
    station: &StationView,
    mode: OperatingMode,
) -> Result<(), CommandError> {
    let id: &str = &created.id;
    // Zuerst die Betriebsart: von ihr hängt ab, was die übrigen Werte bewirken.
    if let Some(agent) = mode.translator() {
        let agent_model: Option<String> =
            planned_agent_model(app, registry, created, station, mode, agent)?;
        if mode != created.operating_mode || agent_model != created.agent_model {
            let outcome = registry.set_agent(app, id, mode, agent_model);
            logged(registry, id, "Betriebsart oder Modell", outcome)?;
        }
    } else if mode != created.operating_mode {
        let outcome = registry.set_operating_mode(app, id, mode);
        logged(registry, id, "Betriebsart", outcome)?;
    }
    let claude_model = station.model.clone().or_else(|| {
        if mode == OperatingMode::Claude {
            station.recommended_model.clone()
        } else {
            None
        }
    });
    if let Some(model) = claude_model
        && model != created.model
    {
        logged(registry, id, "Modell", registry.set_model(app, id, model))?;
    }
    if station.local_model.is_some() && station.local_model != created.local_model {
        let outcome = registry.set_local_model(app, id, station.local_model.clone());
        logged(registry, id, "Modell", outcome)?;
    }
    // Bei Gemini trägt die Stufe auch den Denkaufwand, aber nur ohne eigene Angabe der Station.
    let planned_effort: Option<Effort> = station.effort.or_else(|| {
        station
            .tier
            .filter(|_| mode == OperatingMode::Gemini)
            .map(|tier: StationTier| tier.gemini_recommendation().1)
    });
    if let Some(effort) = planned_effort
        && effort != created.effort
        && mode.has_effort()
    {
        let outcome = registry.set_effort(app, id, effort);
        logged(registry, id, "Denkaufwand", outcome)?;
    }
    Ok(())
}

/// Das Modell einer Station in einer Übersetzer-Betriebsart: Plan, sonst Empfehlung der Stufe, sonst
/// das geerbte — dieses nur aus derselben Betriebsart (ADR 103). `None` ist das Standardmodell des
/// Agenten.
fn planned_agent_model(
    app: &AppHandle,
    registry: &SessionRegistry,
    created: &SessionSummary,
    station: &StationView,
    mode: OperatingMode,
    agent: TranslatorAgent,
) -> Result<Option<String>, CommandError> {
    if station.agent_model.is_some() {
        return Ok(station.agent_model.clone());
    }
    let inherited: Option<String> = created
        .agent_model
        .clone()
        .filter(|_| created.operating_mode == mode);
    let Some(tier) = station.tier else {
        return Ok(inherited);
    };
    let (list, name, family): (AgentModels, &str, &str) = match agent {
        TranslatorAgent::Gemini => (
            app.state::<GeminiService>().models(),
            "Gemini",
            tier.gemini_recommendation().0,
        ),
        TranslatorAgent::Codex => (
            app.state::<CodexService>().models(),
            "Codex",
            tier.codex_family(),
        ),
    };
    let recommended: Option<String> = list
        .models
        .into_iter()
        .find(|model: &AgentModel| model.recommended_for.contains(&tier))
        .map(|model: AgentModel| model.id);
    if recommended.is_some() {
        return Ok(recommended);
    }
    let reason: String = match list.error {
        Some(error) => format!("Modellliste nicht abrufbar ({error})"),
        None => format!("kein Modell der Familie {family}"),
    };
    let consequence: String = if inherited.is_some() {
        "Das geerbte Modell bleibt aktiv.".to_owned()
    } else {
        format!("Es gilt das Standardmodell von {name}.")
    };
    registry.note_info(
        app,
        &created.id,
        format!(
            "{name}-Empfehlung für {} fehlt ({reason}). {consequence}",
            tier.label()
        ),
    )?;
    Ok(inherited)
}

/// Hält im Verlauf der Session fest, welcher Plan-Wert sich nicht setzen ließ.
fn logged(
    registry: &SessionRegistry,
    session_id: &str,
    what: &str,
    outcome: Result<(), CommandError>,
) -> Result<(), CommandError> {
    outcome.inspect_err(|error: &CommandError| {
        registry.log_session_line(session_id, format!("{what} nicht umgestellt: {error}"));
    })
}
