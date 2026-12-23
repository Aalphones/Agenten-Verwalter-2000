//! Fertigmeldungen der Stationen (ADR 102): `pending_station_completions` hält vorgemerkte bis zum
//! Ende des Gates, `station_completion_calls` zählt jeden Aufruf und jedes Ende einer Vormerkung.
use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::db::enum_to_text;
use crate::error::CommandError;

/// Wie ein Aufruf der Fertigmeldung oder eine Vormerkung ausging.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallOutcome {
    Ok,
    Rejected,
    Queued,
    QueuedOk,
    QueuedFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallReason {
    GateRunning,
    GateFailed,
    GateGone,
    Result,
    Notes,
    ReportGap,
    AlreadyDone,
    Other,
}

/// Eine vorgemerkte Station und ihre Umsetzung.
pub struct QueuedStation {
    pub station_id: String,
    pub implementation_id: String,
}

/// Merkt die Meldung vor; eine schon vorgemerkte bleibt, wie sie ist.
pub fn queue(
    connection: &Connection,
    station_id: &str,
    payload: &str,
    created_at_ms: i64,
) -> Result<(), CommandError> {
    connection.execute(
        "INSERT INTO pending_station_completions (station_id, payload, created_at) \
         VALUES (?1, ?2, ?3) ON CONFLICT (station_id) DO NOTHING",
        params![station_id, payload, created_at_ms],
    )?;
    Ok(())
}

pub fn queued_payload(
    connection: &Connection,
    station_id: &str,
) -> Result<Option<String>, CommandError> {
    let payload = connection
        .query_row(
            "SELECT payload FROM pending_station_completions WHERE station_id = ?1",
            params![station_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(payload)
}

/// Alle Vormerkungen, älteste zuerst — für den App-Start.
pub fn queued_stations(connection: &Connection) -> Result<Vec<QueuedStation>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT q.station_id, p.implementation_id FROM pending_station_completions q \
         JOIN implementation_stations s ON s.id = q.station_id \
         JOIN implementation_phases p ON p.id = s.phase_id ORDER BY q.created_at",
    )?;
    let stations = statement
        .query_map([], |row| {
            Ok(QueuedStation {
                station_id: row.get(0)?,
                implementation_id: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(stations)
}

/// Die vorgemerkten Stationen einer Umsetzung.
pub fn queued_of_implementation(
    connection: &Connection,
    implementation_id: &str,
) -> Result<HashSet<String>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT q.station_id FROM pending_station_completions q \
         JOIN implementation_stations s ON s.id = q.station_id \
         JOIN implementation_phases p ON p.id = s.phase_id WHERE p.implementation_id = ?1",
    )?;
    let ids = statement
        .query_map(params![implementation_id], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(ids)
}

pub fn delete_queued(connection: &Connection, station_id: &str) -> Result<(), CommandError> {
    connection.execute(
        "DELETE FROM pending_station_completions WHERE station_id = ?1",
        params![station_id],
    )?;
    Ok(())
}

pub fn insert_call(
    connection: &Connection,
    station_id: &str,
    at_ms: i64,
    outcome: CallOutcome,
    reason: Option<CallReason>,
) -> Result<(), CommandError> {
    connection.execute(
        "INSERT INTO station_completion_calls (station_id, at, outcome, reason) \
         VALUES (?1, ?2, ?3, ?4)",
        params![
            station_id,
            at_ms,
            enum_to_text(&outcome)?,
            reason.as_ref().map(enum_to_text).transpose()?,
        ],
    )?;
    Ok(())
}
