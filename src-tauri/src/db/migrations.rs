//! Nummerierte Schema-Änderungen. `PRAGMA user_version` zählt, wie viele davon angewendet sind.
use rusqlite::Connection;

use crate::error::CommandError;

/// Eine neue Migration hängt als neue Datei hinten an und verlängert diese Liste;
/// eine bestehende wird nie geändert, weil sie auf fremden Rechnern schon gelaufen ist.
const MIGRATIONS: [&str; 44] = [
    include_str!("migrations/001_sessions_and_chat.sql"),
    include_str!("migrations/002_repositories_and_worktrees.sql"),
    include_str!("migrations/003_background.sql"),
    include_str!("migrations/004_main_checkout.sql"),
    include_str!("migrations/005_projects.sql"),
    include_str!("migrations/006_settings.sql"),
    include_str!("migrations/007_session_changes.sql"),
    include_str!("migrations/008_session_activity.sql"),
    include_str!("migrations/009_session_handoff.sql"),
    include_str!("migrations/010_session_chrome.sql"),
    include_str!("migrations/011_session_codex_model.sql"),
    include_str!("migrations/012_session_prompt_cache.sql"),
    include_str!("migrations/013_name_auto.sql"),
    include_str!("migrations/014_project_auto_handoff.sql"),
    include_str!("migrations/015_tool_details.sql"),
    include_str!("migrations/016_session_files_first.sql"),
    include_str!("migrations/017_implementations.sql"),
    include_str!("migrations/018_station_effort.sql"),
    include_str!("migrations/019_implementation_cancel.sql"),
    include_str!("migrations/020_skins.sql"),
    include_str!("migrations/021_command_runs.sql"),
    include_str!("migrations/022_session_links.sql"),
    include_str!("migrations/023_report.sql"),
    include_str!("migrations/024_retention.sql"),
    include_str!("migrations/025_session_operating_mode.sql"),
    include_str!("migrations/026_consumption.sql"),
    include_str!("migrations/027_implementation_vars.sql"),
    include_str!("migrations/028_station_hook_runs.sql"),
    include_str!("migrations/029_station_tier.sql"),
    include_str!("migrations/030_report_presentation.sql"),
    include_str!("migrations/031_design_candidates.sql"),
    include_str!("migrations/032_phase_fix_model.sql"),
    include_str!("migrations/033_station_detail.sql"),
    include_str!("migrations/034_pending_commit_scans.sql"),
    include_str!("migrations/035_phase_followup_review_model.sql"),
    include_str!("migrations/036_pending_station_completions.sql"),
    include_str!("migrations/037_agent_model.sql"),
    include_str!("migrations/038_model_providers.sql"),
    include_str!("migrations/039_model_catalogs.sql"),
    include_str!("migrations/040_cloud_costs.sql"),
    include_str!("migrations/041_cloud_choices.sql"),
    include_str!("migrations/042_cloud_claude_code.sql"),
    include_str!("migrations/043_cloud_only_standalone.sql"),
    include_str!("migrations/044_provider_default_model.sql"),
];

pub fn run(connection: &mut Connection) -> Result<(), CommandError> {
    let stored_version: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let applied: usize = usize::try_from(stored_version).unwrap_or(usize::MAX);
    if applied > MIGRATIONS.len() {
        return Err(CommandError::Database(
            "Die Datenbank stammt von einer neueren Version der App.".to_owned(),
        ));
    }
    for (index, script) in MIGRATIONS.iter().enumerate().skip(applied) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(script)?;
        transaction.execute_batch(&format!("PRAGMA user_version = {}", index + 1))?;
        transaction.commit()?;
    }
    Ok(())
}

pub(super) fn require_current(connection: &Connection) -> Result<(), CommandError> {
    let version: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if usize::try_from(version).ok() != Some(MIGRATIONS.len()) {
        return Err(CommandError::Database(
            "Die Datenbank hat eine andere Schema-Version als der Agent.".to_owned(),
        ));
    }
    Ok(())
}
