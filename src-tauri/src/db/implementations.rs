//! Tabellen `implementations`, `implementation_phases`, `implementation_stations` und
//! `implementation_changes` (ADR 048). Der Zustand einer Station steht hier nicht: er folgt aus
//! ihrer Session.
use std::collections::{BTreeMap, HashSet};

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::agents::event::{Effort, ModelId};
use crate::db::{enum_from_text, enum_to_text, station_completions};
use crate::error::CommandError;
use crate::implementation::model::{PendingCancel, PhaseMark, StationPlan, StationTier};
use crate::sessions::target::{CloudChoice, SessionTarget};
use crate::settings::model::OperatingMode;

#[derive(Debug, Clone)]
pub struct ImplementationRow {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub source: String,
    pub created_by_session_id: Option<String>,
    pub created_at: f64,
    pub finished_at: Option<f64>,
    pub auto_start: bool,
    pub stop_after_current: bool,
    /// Altbestand aus der Zeit der Plan-Vorschläge (ADR 059); seit ADR 064 gilt jede Änderung
    /// sofort, die Spalte wird nur noch geleert und nie gelesen.
    pub pending_change: Option<String>,
    /// Abgebrochen (ADR 060); dann ist auch `finished_at` gesetzt.
    pub cancelled_at: Option<f64>,
    /// `PendingCancel` als JSON.
    pub pending_cancel: Option<String>,
    /// Werte für die Stations-Skripte des Projekts.
    pub vars: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct PhaseRow {
    pub id: String,
    pub implementation_id: String,
    pub position: u32,
    pub key: String,
    pub title: String,
    pub description: String,
    pub wave: Option<u32>,
    pub mark: Option<PhaseMark>,
    pub vars: BTreeMap<String, String>,
    /// Claude-Modell der Fix-Runde dieser Phase; ohne Angabe gilt das Modell der Umsetzung.
    pub fix_model: Option<ModelId>,
    /// Claude-Modell des erneuten Reviews nach einer Fix-Runde; ohne Angabe das der meldenden Station.
    pub followup_review_model: Option<ModelId>,
}

/// Die Spalte `vars` als JSON-Text; die Karte ist schon geprüft, ein Fehler ist also unmöglich.
fn vars_to_text(vars: &BTreeMap<String, String>) -> String {
    serde_json::to_string(vars).unwrap_or_else(|_| "{}".to_owned())
}

/// Leer oder ungültig liest als leere Karte.
fn vars_from_text(text: &str) -> BTreeMap<String, String> {
    serde_json::from_str(text).unwrap_or_default()
}

#[derive(Debug, Clone)]
pub struct StationRow {
    pub id: String,
    pub phase_id: String,
    pub position: u32,
    pub stage: String,
    pub tier: Option<StationTier>,
    pub model: Option<ModelId>,
    pub by_user: bool,
    pub skill: Option<String>,
    pub brief: String,
    pub session_id: Option<String>,
    pub started_at: Option<f64>,
    pub completed_at: Option<f64>,
    pub result: Option<String>,
    pub effort: Option<Effort>,
    pub operating_mode: Option<OperatingMode>,
    pub agent_model: Option<String>,
    pub local_model: Option<String>,
    pub cloud_choice: Option<CloudChoice>,
}

#[derive(Debug, Clone)]
pub struct ChangeRow {
    pub id: String,
    pub implementation_id: String,
    pub session_id: Option<String>,
    pub at: f64,
    /// `ChangeSummary` als JSON.
    pub summary: String,
    pub after_station_id: Option<String>,
    pub stations_before: u32,
    pub stations_after: u32,
}

/// Eine Umsetzung mit allem, was an ihr hängt; Phasen und Stationen nach `position`.
#[derive(Debug, Clone)]
pub struct StoredImplementation {
    pub row: ImplementationRow,
    pub phases: Vec<PhaseRow>,
    pub stations: Vec<StationRow>,
    pub changes: Vec<ChangeRow>,
    /// Stationen, deren Fertigmeldung vorgemerkt ist (ADR 102).
    pub queued_completions: HashSet<String>,
}

const IMPLEMENTATION_COLUMNS: &str = "id, project_id, name, source, created_by_session_id, \
     created_at, finished_at, auto_start, stop_after_current, pending_change, cancelled_at, \
     pending_cancel, vars";
const PHASE_COLUMNS: &str = "id, implementation_id, position, key, title, description, wave, mark, \
     vars, fix_model, followup_review_model";
const STATION_COLUMNS: &str = "s.id, s.phase_id, s.position, s.stage, s.model, s.by_user, \
     s.skill, s.brief, s.session_id, s.started_at, s.completed_at, s.result, s.effort, \
     s.operating_mode, s.agent_model, s.local_model, s.tier, s.cloud_provider_id, s.cloud_model_id";

/// Legt die Umsetzung mit ihren Phasen und Stationen in einem Zug an.
pub fn insert(
    connection: &mut Connection,
    row: &ImplementationRow,
    phases: &[PhaseRow],
    stations: &[StationRow],
) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    transaction.execute(
        &format!(
            "INSERT INTO implementations ({IMPLEMENTATION_COLUMNS}) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)"
        ),
        params![
            row.id,
            row.project_id,
            row.name,
            row.source,
            row.created_by_session_id,
            row.created_at,
            row.finished_at,
            row.auto_start,
            row.stop_after_current,
            row.pending_change,
            row.cancelled_at,
            row.pending_cancel,
            vars_to_text(&row.vars),
        ],
    )?;
    insert_phases(&transaction, phases, stations)?;
    transaction.commit()?;
    Ok(())
}

fn insert_phases(
    connection: &Connection,
    phases: &[PhaseRow],
    stations: &[StationRow],
) -> Result<(), CommandError> {
    for phase in phases {
        connection.execute(
            &format!(
                "INSERT INTO implementation_phases ({PHASE_COLUMNS}) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)"
            ),
            params![
                phase.id,
                phase.implementation_id,
                phase.position,
                phase.key,
                phase.title,
                phase.description,
                phase.wave,
                phase.mark.as_ref().map(enum_to_text).transpose()?,
                vars_to_text(&phase.vars),
                phase.fix_model.as_ref().map(enum_to_text).transpose()?,
                phase
                    .followup_review_model
                    .as_ref()
                    .map(enum_to_text)
                    .transpose()?,
            ],
        )?;
    }
    for station in stations {
        let (provider, cloud_model) = CloudChoice::columns(station.cloud_choice.as_ref());
        connection.execute(
            "INSERT INTO implementation_stations (id, phase_id, position, stage, model, by_user, \
                 skill, brief, session_id, started_at, completed_at, result, effort, \
                 operating_mode, agent_model, local_model, tier, cloud_provider_id, cloud_model_id) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
            params![
                station.id,
                station.phase_id,
                station.position,
                station.stage,
                station.model.as_ref().map(enum_to_text).transpose()?,
                station.by_user,
                station.skill,
                station.brief,
                station.session_id,
                station.started_at,
                station.completed_at,
                station.result,
                station.effort.as_ref().map(enum_to_text).transpose()?,
                station
                    .operating_mode
                    .as_ref()
                    .map(enum_to_text)
                    .transpose()?,
                station.agent_model,
                station.local_model,
                station.tier.as_ref().map(enum_to_text).transpose()?,
                provider,
                cloud_model,
            ],
        )?;
    }
    Ok(())
}

/// Alle Umsetzungen, neueste zuerst.
pub fn load_all(connection: &Connection) -> Result<Vec<StoredImplementation>, CommandError> {
    let mut statement = connection.prepare(&format!(
        "SELECT {IMPLEMENTATION_COLUMNS} FROM implementations ORDER BY created_at DESC"
    ))?;
    let rows: Vec<ImplementationRow> = statement
        .query_map([], read_implementation)?
        .collect::<rusqlite::Result<_>>()?;
    rows.into_iter()
        .map(|row: ImplementationRow| load_parts(connection, row))
        .collect()
}

/// `None`, wenn es die Umsetzung nicht gibt.
pub fn load(
    connection: &Connection,
    id: &str,
) -> Result<Option<StoredImplementation>, CommandError> {
    let row = connection
        .query_row(
            &format!("SELECT {IMPLEMENTATION_COLUMNS} FROM implementations WHERE id = ?1"),
            params![id],
            read_implementation,
        )
        .optional()?;
    row.map(|row: ImplementationRow| load_parts(connection, row))
        .transpose()
}

/// Die unfertige Umsetzung des Vorhabens; es gibt höchstens eine.
pub fn unfinished_of_project(
    connection: &Connection,
    project_id: &str,
) -> Result<Option<(String, String)>, CommandError> {
    let found = connection
        .query_row(
            "SELECT id, name FROM implementations \
             WHERE project_id = ?1 AND finished_at IS NULL ORDER BY created_at DESC LIMIT 1",
            params![project_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(found)
}

/// Die neueste Umsetzung des Vorhabens, fertig oder nicht.
pub fn latest_of_project(
    connection: &Connection,
    project_id: &str,
) -> Result<Option<String>, CommandError> {
    let found = connection
        .query_row(
            "SELECT id FROM implementations WHERE project_id = ?1 \
             ORDER BY created_at DESC LIMIT 1",
            params![project_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(found)
}

fn load_parts(
    connection: &Connection,
    row: ImplementationRow,
) -> Result<StoredImplementation, CommandError> {
    let mut phase_statement = connection.prepare(&format!(
        "SELECT {PHASE_COLUMNS} FROM implementation_phases \
         WHERE implementation_id = ?1 ORDER BY position"
    ))?;
    let phases: Vec<PhaseRow> = phase_statement
        .query_map(params![row.id], StoredPhase::read)?
        .collect::<rusqlite::Result<Vec<StoredPhase>>>()?
        .into_iter()
        .map(StoredPhase::into_row)
        .collect::<Result<_, CommandError>>()?;
    let mut station_statement = connection.prepare(&format!(
        "SELECT {STATION_COLUMNS} FROM implementation_stations s \
         JOIN implementation_phases p ON p.id = s.phase_id \
         WHERE p.implementation_id = ?1 ORDER BY p.position, s.position"
    ))?;
    let stations: Vec<StationRow> = station_statement
        .query_map(params![row.id], StoredStation::read)?
        .collect::<rusqlite::Result<Vec<StoredStation>>>()?
        .into_iter()
        .map(StoredStation::into_row)
        .collect::<Result<_, CommandError>>()?;
    let mut change_statement = connection.prepare(
        "SELECT id, implementation_id, session_id, at, summary, after_station_id, \
             stations_before, stations_after \
         FROM implementation_changes WHERE implementation_id = ?1 ORDER BY at",
    )?;
    let changes: Vec<ChangeRow> = change_statement
        .query_map(params![row.id], |change| {
            Ok(ChangeRow {
                id: change.get(0)?,
                implementation_id: change.get(1)?,
                session_id: change.get(2)?,
                at: change.get(3)?,
                summary: change.get(4)?,
                after_station_id: change.get(5)?,
                stations_before: change.get(6)?,
                stations_after: change.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let queued_completions = station_completions::queued_of_implementation(connection, &row.id)?;
    Ok(StoredImplementation {
        row,
        phases,
        stations,
        changes,
        queued_completions,
    })
}

fn read_implementation(row: &Row<'_>) -> rusqlite::Result<ImplementationRow> {
    Ok(ImplementationRow {
        id: row.get(0)?,
        project_id: row.get(1)?,
        name: row.get(2)?,
        source: row.get(3)?,
        created_by_session_id: row.get(4)?,
        created_at: row.get(5)?,
        finished_at: row.get(6)?,
        auto_start: row.get(7)?,
        stop_after_current: row.get(8)?,
        pending_change: row.get(9)?,
        cancelled_at: row.get(10)?,
        pending_cancel: row.get(11)?,
        vars: vars_from_text(&row.get::<_, String>(12)?),
    })
}

/// Die Zeile, wie sie in der Datenbank steht; `mark` wird erst danach umgewandelt.
struct StoredPhase {
    row: PhaseRow,
    mark: Option<String>,
    fix_model: Option<String>,
    followup_review_model: Option<String>,
}

impl StoredPhase {
    fn read(row: &Row<'_>) -> rusqlite::Result<StoredPhase> {
        Ok(StoredPhase {
            row: PhaseRow {
                id: row.get(0)?,
                implementation_id: row.get(1)?,
                position: row.get(2)?,
                key: row.get(3)?,
                title: row.get(4)?,
                description: row.get(5)?,
                wave: row.get(6)?,
                mark: None,
                vars: vars_from_text(&row.get::<_, String>(8)?),
                fix_model: None,
                followup_review_model: None,
            },
            mark: row.get(7)?,
            fix_model: row.get(9)?,
            followup_review_model: row.get(10)?,
        })
    }

    fn into_row(self) -> Result<PhaseRow, CommandError> {
        Ok(PhaseRow {
            mark: self.mark.as_deref().map(enum_from_text).transpose()?,
            fix_model: self.fix_model.as_deref().map(enum_from_text).transpose()?,
            followup_review_model: self
                .followup_review_model
                .as_deref()
                .map(enum_from_text)
                .transpose()?,
            ..self.row
        })
    }
}

/// Die Zeile, wie sie in der Datenbank steht. Enum-Felder werden anschließend umgewandelt.
struct StoredStation {
    row: StationRow,
    tier: Option<String>,
    model: Option<String>,
    effort: Option<String>,
    operating_mode: Option<String>,
}

impl StoredStation {
    fn read(row: &Row<'_>) -> rusqlite::Result<StoredStation> {
        Ok(StoredStation {
            row: StationRow {
                id: row.get(0)?,
                phase_id: row.get(1)?,
                position: row.get(2)?,
                stage: row.get(3)?,
                tier: None,
                model: None,
                by_user: row.get(5)?,
                skill: row.get(6)?,
                brief: row.get(7)?,
                session_id: row.get(8)?,
                started_at: row.get(9)?,
                completed_at: row.get(10)?,
                result: row.get(11)?,
                effort: None,
                operating_mode: None,
                agent_model: row.get(14)?,
                local_model: row.get(15)?,
                cloud_choice: CloudChoice::from_columns(row.get(17)?, row.get(18)?),
            },
            model: row.get(4)?,
            effort: row.get(12)?,
            operating_mode: row.get(13)?,
            tier: row.get(16)?,
        })
    }

    fn into_row(self) -> Result<StationRow, CommandError> {
        Ok(StationRow {
            tier: self.tier.as_deref().map(enum_from_text).transpose()?,
            model: self.model.as_deref().map(enum_from_text).transpose()?,
            effort: self.effort.as_deref().map(enum_from_text).transpose()?,
            operating_mode: self
                .operating_mode
                .as_deref()
                .map(enum_from_text)
                .transpose()?,
            ..self.row
        })
    }
}

/// Titel, Beschreibung, Modelle und Werte einer Phase.
pub fn update_phase_head(
    connection: &Connection,
    phase_id: &str,
    title: &str,
    description: &str,
    fix_model: Option<&ModelId>,
    followup_review_model: Option<&ModelId>,
    vars: &BTreeMap<String, String>,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE implementation_phases SET title = ?2, description = ?3, fix_model = ?4, \
             followup_review_model = ?5, vars = ?6 WHERE id = ?1",
        params![
            phase_id,
            title,
            description,
            fix_model.map(enum_to_text).transpose()?,
            followup_review_model.map(enum_to_text).transpose()?,
            vars_to_text(vars)
        ],
    )?;
    Ok(())
}

/// Bindet die Station an ihre frisch gestartete Session.
pub(crate) fn set_station_session(
    connection: &Connection,
    station_id: &str,
    session_id: &str,
    started_at: f64,
    target: &SessionTarget,
) -> Result<(), CommandError> {
    let (provider, model) = CloudChoice::columns(target.cloud.as_ref());
    let changed = connection.execute(
        "UPDATE implementation_stations SET session_id = ?2, started_at = ?3,
             cloud_provider_id = ?4, cloud_model_id = ?5,
             operating_mode = CASE WHEN ?4 IS NOT NULL THEN ?6 ELSE operating_mode END
         WHERE id = ?1 AND session_id IS NULL AND completed_at IS NULL",
        params![
            station_id,
            session_id,
            started_at,
            provider,
            model,
            enum_to_text(&target.mode)?
        ],
    )?;
    if changed == 0 {
        return Err(CommandError::Implementation(
            "Die Station hat schon begonnen oder wurde entfernt.".to_owned(),
        ));
    }
    Ok(())
}

/// Ändert den Plan einer Station, die noch keine Session hat und nicht fertig ist; die Zahl
/// der geänderten Zeilen ist 0, wenn die Station schon begonnen hat.
pub fn set_station_plan(
    connection: &Connection,
    station_id: &str,
    plan: &StationPlan,
) -> Result<usize, CommandError> {
    let (provider, cloud_model) = CloudChoice::columns(plan.cloud_choice.as_ref());
    let changed: usize = connection.execute(
        "UPDATE implementation_stations SET model = ?2, effort = ?3, operating_mode = ?4, \
             agent_model = ?5, local_model = ?6, cloud_provider_id = ?7, cloud_model_id = ?8 \
         WHERE id = ?1 AND session_id IS NULL AND completed_at IS NULL",
        params![
            station_id,
            plan.model.as_ref().map(enum_to_text).transpose()?,
            plan.effort.as_ref().map(enum_to_text).transpose()?,
            plan.operating_mode.as_ref().map(enum_to_text).transpose()?,
            plan.agent_model,
            plan.local_model,
            provider,
            cloud_model,
        ],
    )?;
    Ok(changed)
}

/// Speichert die erste Nachricht, die an die Session der Station geht.
pub fn set_station_first_message(
    connection: &Connection,
    station_id: &str,
    message: &str,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE implementation_stations SET first_message = ?2 WHERE id = ?1",
        params![station_id, message],
    )?;
    Ok(())
}

/// Erste Nachricht und Bericht der Station (in dieser Reihenfolge); beide fehlen bei Stationen,
/// die vor Migration 33 begonnen oder ohne Bericht gemeldet wurden. Eine unbekannte Station
/// ist ein Fehler.
pub fn station_detail_row(
    connection: &Connection,
    station_id: &str,
) -> Result<(Option<String>, Option<String>), CommandError> {
    let row: Option<(Option<String>, Option<String>)> = connection
        .query_row(
            "SELECT first_message, bericht FROM implementation_stations WHERE id = ?1",
            params![station_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    row.ok_or_else(|| CommandError::Implementation("Die Station gibt es nicht.".to_owned()))
}

pub fn complete_station(
    connection: &Connection,
    station_id: &str,
    completed_at: f64,
    result: &str,
    bericht: Option<&str>,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE implementation_stations SET completed_at = ?2, result = ?3, bericht = ?4 \
         WHERE id = ?1",
        params![station_id, completed_at, result, bericht],
    )?;
    Ok(())
}

/// Meldet die Station fertig und hängt `followups` direkt dahinter in dieselbe Phase (Fix-Runde
/// und zweites Review); eine Vormerkung der Meldung endet damit. Alles in einem Zug. Die Stationen
/// dahinter rücken nach.
pub fn complete_station_with_followups(
    connection: &mut Connection,
    station_id: &str,
    completed_at: f64,
    result: &str,
    bericht: Option<&str>,
    followups: &[StationRow],
) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    complete_station(&transaction, station_id, completed_at, result, bericht)?;
    station_completions::delete_queued(&transaction, station_id)?;
    if !followups.is_empty() {
        let (phase_id, position): (String, u32) = transaction.query_row(
            "SELECT phase_id, position FROM implementation_stations WHERE id = ?1",
            params![station_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let shift = u32::try_from(followups.len()).unwrap_or(u32::MAX);
        transaction.execute(
            "UPDATE implementation_stations SET position = position + ?3 \
             WHERE phase_id = ?1 AND position > ?2",
            params![phase_id, position, shift],
        )?;
        for (offset, followup) in (1..).zip(followups) {
            let (provider, cloud_model) = CloudChoice::columns(followup.cloud_choice.as_ref());
            transaction.execute(
                "INSERT INTO implementation_stations (id, phase_id, position, stage, model, \
                     by_user, skill, brief, effort, operating_mode, agent_model, local_model, tier, \
                     cloud_provider_id, cloud_model_id) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                params![
                    followup.id,
                    phase_id,
                    position + offset,
                    followup.stage,
                    followup.model.as_ref().map(enum_to_text).transpose()?,
                    followup.by_user,
                    followup.skill,
                    followup.brief,
                    followup.effort.as_ref().map(enum_to_text).transpose()?,
                    followup
                        .operating_mode
                        .as_ref()
                        .map(enum_to_text)
                        .transpose()?,
                    followup.agent_model,
                    followup.local_model,
                    followup.tier.as_ref().map(enum_to_text).transpose()?,
                    provider,
                    cloud_model,
                ],
            )?;
        }
    }
    transaction.commit()?;
    Ok(())
}

pub fn set_flags(
    connection: &Connection,
    implementation_id: &str,
    auto_start: bool,
    stop_after_current: bool,
    finished_at: Option<f64>,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE implementations SET auto_start = ?2, stop_after_current = ?3, finished_at = ?4 \
         WHERE id = ?1",
        params![
            implementation_id,
            auto_start,
            stop_after_current,
            finished_at
        ],
    )?;
    Ok(())
}

pub fn rename(
    connection: &Connection,
    implementation_id: &str,
    name: &str,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE implementations SET name = ?2 WHERE id = ?1",
        params![implementation_id, name],
    )?;
    Ok(())
}

pub fn set_pending_change(
    connection: &Connection,
    implementation_id: &str,
    pending_change: Option<&str>,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE implementations SET pending_change = ?2 WHERE id = ?1",
        params![implementation_id, pending_change],
    )?;
    Ok(())
}

/// Bricht die Umsetzung ab (ADR 060): abgeschlossen und abgebrochen zugleich, Automatik und Halt
/// aus, offene Vorschläge und Anfragen verworfen. Phasen, Stationen und Verlauf bleiben.
pub fn cancel(connection: &Connection, id: &str, at: f64) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE implementations SET finished_at = ?2, cancelled_at = ?2, auto_start = 0, \
             stop_after_current = 0, pending_change = NULL, pending_cancel = NULL \
         WHERE id = ?1",
        params![id, at],
    )?;
    Ok(())
}

pub fn ids_of_project(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<String>, CommandError> {
    let mut statement =
        connection.prepare("SELECT id FROM implementations WHERE project_id = ?1")?;
    let ids = statement
        .query_map(params![project_id], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(ids)
}

/// Löscht die Umsetzung; Phasen, Stationen und Änderungen gehen per Kaskade mit. Rückfragen zeigen
/// danach auf keine Umsetzung mehr, die Sessions selbst bleiben. Ein Zug.
pub fn delete(connection: &mut Connection, id: &str) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    transaction.execute(
        "UPDATE sessions SET inquiry_of = NULL WHERE inquiry_of = ?1",
        params![id],
    )?;
    transaction.execute("DELETE FROM implementations WHERE id = ?1", params![id])?;
    transaction.commit()?;
    Ok(())
}

pub fn set_pending_cancel(
    connection: &Connection,
    id: &str,
    value: Option<&PendingCancel>,
) -> Result<(), CommandError> {
    let json: Option<String> = value
        .map(serde_json::to_string)
        .transpose()
        .map_err(|error| CommandError::Implementation(error.to_string()))?;
    connection.execute(
        "UPDATE implementations SET pending_cancel = ?2 WHERE id = ?1",
        params![id, json],
    )?;
    Ok(())
}

/// Eine begonnene Phase, deren noch nicht gestartete Stationen ein Vorschlag ersetzt (ADR 059).
#[derive(Debug, Clone)]
pub struct BegunPhaseChange {
    pub phase_id: String,
    pub title: String,
    pub description: String,
    pub fix_model: Option<ModelId>,
    pub followup_review_model: Option<ModelId>,
    pub vars: BTreeMap<String, String>,
    pub removed_station_ids: Vec<String>,
    /// Positionen ab 0; `replace_upcoming_phases` setzt sie hinter die verbleibenden Stationen.
    pub stations: Vec<StationRow>,
}

/// Ersetzt die kommenden Phasen: löscht `removed_phase_ids` samt ihren Stationen, ersetzt in jeder
/// Phase aus `begun` die noch nicht gestarteten Stationen und übernimmt Titel, Beschreibung und Werte,
/// legt `phases`/`stations` neu an (die Positionen der Phasen zählen ab 0 und werden hinter die
/// verbleibenden gesetzt), verwirft einen offenen Vorschlag und hält die Änderung fest. Alles oder
/// nichts: hat eine zu löschende Station inzwischen begonnen, bleibt die Datenbank unverändert.
pub fn replace_upcoming_phases(
    connection: &mut Connection,
    implementation_id: &str,
    removed_phase_ids: &[String],
    begun: &[BegunPhaseChange],
    phases: &[PhaseRow],
    stations: &[StationRow],
    change: Option<&ChangeRow>,
) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    for phase in begun {
        replace_upcoming_stations(&transaction, phase)?;
    }
    for phase_id in removed_phase_ids {
        transaction.execute(
            "DELETE FROM implementation_phases WHERE id = ?1",
            params![phase_id],
        )?;
    }
    let first_position: u32 = transaction.query_row(
        "SELECT COALESCE(MAX(position) + 1, 0) FROM implementation_phases \
         WHERE implementation_id = ?1",
        params![implementation_id],
        |row| row.get(0),
    )?;
    let shifted: Vec<PhaseRow> = phases
        .iter()
        .map(|phase: &PhaseRow| PhaseRow {
            position: first_position + phase.position,
            ..phase.clone()
        })
        .collect();
    insert_phases(&transaction, &shifted, stations)?;
    if let Some(change) = change {
        insert_change(&transaction, change)?;
    }
    set_pending_change(&transaction, implementation_id, None)?;
    transaction.commit()?;
    Ok(())
}

/// Löscht nur Stationen ohne Session und Fertigmeldung; fehlt eine, scheitert der ganze Zug.
fn replace_upcoming_stations(
    connection: &Connection,
    phase: &BegunPhaseChange,
) -> Result<(), CommandError> {
    for station_id in &phase.removed_station_ids {
        let deleted: usize = connection.execute(
            "DELETE FROM implementation_stations \
             WHERE id = ?1 AND phase_id = ?2 AND session_id IS NULL AND completed_at IS NULL",
            params![station_id, phase.phase_id],
        )?;
        if deleted == 0 {
            return Err(CommandError::Implementation(
                "Eine Station hat inzwischen begonnen; bitte den Plan neu setzen.".to_owned(),
            ));
        }
    }
    update_phase_head(
        connection,
        &phase.phase_id,
        &phase.title,
        &phase.description,
        phase.fix_model.as_ref(),
        phase.followup_review_model.as_ref(),
        &phase.vars,
    )?;
    let first_position: u32 = connection.query_row(
        "SELECT COALESCE(MAX(position) + 1, 0) FROM implementation_stations WHERE phase_id = ?1",
        params![phase.phase_id],
        |row| row.get(0),
    )?;
    let shifted: Vec<StationRow> = phase
        .stations
        .iter()
        .map(|station: &StationRow| StationRow {
            position: first_position + station.position,
            ..station.clone()
        })
        .collect();
    insert_phases(connection, &[], &shifted)
}

/// Nimmt die Marke „neu“/„vorgezogen“ von der Phase, sobald ihre erste Station startet.
pub fn clear_phase_mark(connection: &Connection, phase_id: &str) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE implementation_phases SET mark = NULL WHERE id = ?1",
        params![phase_id],
    )?;
    Ok(())
}

pub fn insert_change(connection: &Connection, change: &ChangeRow) -> Result<(), CommandError> {
    connection.execute(
        "INSERT INTO implementation_changes (id, implementation_id, session_id, at, summary, \
             after_station_id, stations_before, stations_after) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            change.id,
            change.implementation_id,
            change.session_id,
            change.at,
            change.summary,
            change.after_station_id,
            change.stations_before,
            change.stations_after,
        ],
    )?;
    Ok(())
}

/// (Umsetzung, Station) zu einer Session, die eine Station ist.
pub fn station_of_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Option<(String, String)>, CommandError> {
    let found = connection
        .query_row(
            "SELECT p.implementation_id, s.id FROM implementation_stations s \
             JOIN implementation_phases p ON p.id = s.phase_id WHERE s.session_id = ?1",
            params![session_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(found)
}

/// Alle Sessions, die Stationen sind, als (Session, Umsetzung) — für den App-Start.
pub fn station_sessions(connection: &Connection) -> Result<Vec<(String, String)>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT s.session_id, p.implementation_id FROM implementation_stations s \
         JOIN implementation_phases p ON p.id = s.phase_id WHERE s.session_id IS NOT NULL",
    )?;
    let pairs = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(pairs)
}
