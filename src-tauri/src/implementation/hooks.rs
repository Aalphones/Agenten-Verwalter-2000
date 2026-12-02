//! Verdrahtung der Stations-Skripte (`station_hooks`) in Start, Gate und Abschluss einer Station.
use super::model::{ImplementationView, PhaseView, StationView};
use super::now_ms;
use crate::changes::model::ChangesReach;
use crate::db::station_hook_runs::RunRow;
use crate::sessions::registry::SessionRegistry;
use crate::station_hooks::{self, HookContext, HookPoint, HookReport, StepOutcome, StepRun};

/// Führt den Hook-Punkt für die Station aus und schreibt die Läufe ins Laufprotokoll. `None`, wenn
/// die Repositories der Session nicht zu ermitteln sind — dann steht eine Zeile im Session-Protokoll
/// und die Station läuft ohne Hook weiter.
pub fn run_for_station(
    registry: &SessionRegistry,
    point: HookPoint,
    view: &ImplementationView,
    phase: &PhaseView,
    station: &StationView,
    session_id: &str,
    texts: HookTexts<'_>,
) -> Option<HookReport> {
    let input = match registry.changes_input(session_id, ChangesReach::Project) {
        Ok(input) => input,
        Err(error) => {
            registry.log_session_line(
                session_id,
                format!("Stations-Skripte ({}) nicht gelesen: {error}", point.name()),
            );
            return None;
        }
    };
    let mut vars = view.vars.clone();
    // Die Phase überschreibt die Umsetzung.
    vars.extend(phase.vars.clone());
    let context = HookContext {
        repos: input
            .repositories
            .iter()
            .map(|repository| (repository.name.clone(), repository.repository_path.clone()))
            .collect(),
        workspace: input.workspace.clone(),
        source: view.source.clone(),
        implementation: view.name.clone(),
        phase_key: phase.key.clone(),
        phase_title: phase.title.clone(),
        stage: station.stage.clone(),
        vars,
        result: texts.result.map(str::to_owned),
        bericht: texts.bericht.map(str::to_owned),
    };
    let report = station_hooks::run_hook(point, &context);
    store_runs(
        registry,
        session_id,
        &view.project_id,
        &station.id,
        point,
        &report.runs,
    );
    Some(report)
}

/// Die Texte, die nur der Abschluss kennt.
#[derive(Default, Clone, Copy)]
pub struct HookTexts<'a> {
    pub result: Option<&'a str>,
    pub bericht: Option<&'a str>,
}

/// Ein Schreibfehler geht ins Session-Protokoll und hält nichts auf.
fn store_runs(
    registry: &SessionRegistry,
    session_id: &str,
    project_id: &str,
    station_id: &str,
    point: HookPoint,
    runs: &[StepRun],
) {
    if runs.is_empty() {
        return;
    }
    let at = now_ms();
    let rows: Vec<RunRow> = runs
        .iter()
        .map(|run: &StepRun| RunRow {
            project_id: project_id.to_owned(),
            station_id: station_id.to_owned(),
            repo: run.repo.clone(),
            hook: point.name().to_owned(),
            step: run.step.clone(),
            outcome: outcome_name(run.outcome).to_owned(),
            reason: run.reason.clone(),
            duration_ms: run.duration_ms,
            output_chars: u64::try_from(run.output_chars).unwrap_or(u64::MAX),
            at,
        })
        .collect();
    if let Err(error) = registry.store_hook_runs(&rows) {
        registry.log_session_line(
            session_id,
            format!("Laufprotokoll der Stations-Skripte nicht geschrieben: {error}"),
        );
    }
}

fn outcome_name(outcome: StepOutcome) -> &'static str {
    match outcome {
        StepOutcome::Ok => "ok",
        StepOutcome::Failed => "failed",
        StepOutcome::Skipped => "skipped",
    }
}
