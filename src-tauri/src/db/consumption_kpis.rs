//! Abfragen für die Kennzahlen über alle Umsetzungen (`consumption::kpis`).
use rusqlite::{Connection, params};

use crate::db::enum_from_text;
use crate::db::station_completions::{CallOutcome, CallReason};
use crate::error::CommandError;

/// Eine Station, wie die Schleifen je Phasenart sie brauchen.
pub struct PhaseStationRow {
    pub phase_id: String,
    pub stage: String,
    pub started_at: Option<f64>,
    pub completed_at: Option<f64>,
}

/// Aufrufe und Vormerkungs-Enden mit demselben Ausgang und Grund.
pub struct CompletionCount {
    pub outcome: CallOutcome,
    pub reason: Option<CallReason>,
    pub count: u32,
}

pub struct PlanChangeRow {
    pub implementation_id: String,
    /// `ChangeSummary` als JSON.
    pub summary: String,
}

/// Alle Stationen, je Phase zusammenhängend und in ihrer Reihenfolge.
pub fn phase_stations(connection: &Connection) -> Result<Vec<PhaseStationRow>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT phase_id, stage, started_at, completed_at FROM implementation_stations \
         ORDER BY phase_id, position",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok(PhaseStationRow {
                phase_id: row.get(0)?,
                stage: row.get(1)?,
                started_at: row.get(2)?,
                completed_at: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// `true`, sobald je eine Fertigmeldung gezählt wurde.
pub fn has_completion_calls(connection: &Connection) -> Result<bool, CommandError> {
    let found = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM station_completion_calls)",
        [],
        |row| row.get(0),
    )?;
    Ok(found)
}

pub fn completion_counts(
    connection: &Connection,
    since_ms: f64,
) -> Result<Vec<CompletionCount>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT outcome, reason, COUNT(*) FROM station_completion_calls WHERE at >= ?1 \
         GROUP BY outcome, reason ORDER BY COUNT(*) DESC, outcome, reason",
    )?;
    let rows = statement
        .query_map(params![since_ms], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, u32>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(outcome, reason, count)| {
            Ok(CompletionCount {
                outcome: enum_from_text(&outcome)?,
                reason: reason.as_deref().map(enum_from_text).transpose()?,
                count,
            })
        })
        .collect()
}

pub fn plan_changes(
    connection: &Connection,
    since_ms: f64,
) -> Result<Vec<PlanChangeRow>, CommandError> {
    let mut statement = connection
        .prepare("SELECT implementation_id, summary FROM implementation_changes WHERE at >= ?1")?;
    let rows = statement
        .query_map(params![since_ms], |row| {
            Ok(PlanChangeRow {
                implementation_id: row.get(0)?,
                summary: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}
