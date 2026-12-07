//! Tabelle `design_candidates` (ADR 091): Vorschläge des Agenten für den Design-Baukasten der
//! Bibliothek. Sie liegen lokal im Verwalter, bis der Benutzer sie übernimmt oder verwirft.
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{enum_from_text, enum_to_text};
use crate::error::CommandError;

/// Was der Vorschlag verändert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum CandidateKind {
    Bauteil,
    Regel,
    Muster,
    Grundsatz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum CandidateStatus {
    Offen,
    Uebernommen,
    Verworfen,
    Zurueckgenommen,
}

/// Ein neuer Vorschlag; die Kennung vergibt `insert`.
pub struct NewCandidate {
    pub project_id: String,
    pub session_id: String,
    pub created_at: f64,
    pub kind: CandidateKind,
    pub title: String,
    pub reason: String,
    pub operations_json: String,
    pub preview_path: Option<String>,
}

/// Eine gespeicherte Zeile mit allen Spalten.
#[derive(Debug, Clone)]
pub struct CandidateRow {
    pub id: i64,
    pub project_id: String,
    pub session_id: String,
    pub created_at: f64,
    pub kind: CandidateKind,
    pub title: String,
    pub reason: String,
    pub operations_json: String,
    pub preview_path: Option<String>,
    pub status: CandidateStatus,
    pub before_json: Option<String>,
    pub result_text: Option<String>,
    pub decided_at: Option<f64>,
}

/// Was eine Entscheidung zur Zeile schreibt; `None` lässt die Spalte, wie sie ist.
pub struct Decision<'a> {
    pub status: CandidateStatus,
    pub before_json: Option<&'a str>,
    pub result_text: Option<&'a str>,
    /// `None` für einen gescheiterten Versuch: der Vorschlag bleibt offen.
    pub decided_at: Option<f64>,
}

const COLUMNS: &str = "id, project_id, session_id, created_at, kind, title, reason, \
     operations_json, preview_path, status, before_json, result_text, decided_at";

pub fn insert(connection: &Connection, candidate: &NewCandidate) -> Result<i64, CommandError> {
    connection.execute(
        "INSERT INTO design_candidates (project_id, session_id, created_at, kind, title, reason, \
         operations_json, preview_path, status) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            candidate.project_id,
            candidate.session_id,
            candidate.created_at,
            enum_to_text(&candidate.kind)?,
            candidate.title,
            candidate.reason,
            candidate.operations_json,
            candidate.preview_path,
            enum_to_text(&CandidateStatus::Offen)?,
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

/// Alle Vorschläge, neueste zuerst; mit `status` nur die dieses Zustands.
pub fn list(
    connection: &Connection,
    status: Option<CandidateStatus>,
) -> Result<Vec<CandidateRow>, CommandError> {
    let wanted: Option<String> = status.as_ref().map(enum_to_text).transpose()?;
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM design_candidates WHERE (?1 IS NULL OR status = ?1) \
         ORDER BY created_at DESC, id DESC"
    ))?;
    let mut rows = statement.query(params![wanted])?;
    let mut candidates: Vec<CandidateRow> = Vec::new();
    while let Some(row) = rows.next()? {
        candidates.push(row_of(row)?);
    }
    Ok(candidates)
}

pub fn get(connection: &Connection, id: i64) -> Result<Option<CandidateRow>, CommandError> {
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM design_candidates WHERE id = ?1"
    ))?;
    let mut rows = statement.query(params![id])?;
    rows.next()?.map(row_of).transpose()
}

/// Das Vorhaben der Session; wie überall `COALESCE(project_id, id)`.
pub fn project_of_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Option<String>, CommandError> {
    let project: Option<String> = connection
        .query_row(
            "SELECT COALESCE(project_id, id) FROM sessions WHERE id = ?1",
            params![session_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(project)
}

pub fn set_status(
    connection: &Connection,
    id: i64,
    decision: &Decision<'_>,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE design_candidates SET status = ?2, before_json = COALESCE(?3, before_json), \
         result_text = ?4, decided_at = ?5 WHERE id = ?1",
        params![
            id,
            enum_to_text(&decision.status)?,
            decision.before_json,
            decision.result_text,
            decision.decided_at,
        ],
    )?;
    Ok(())
}

fn row_of(row: &Row<'_>) -> Result<CandidateRow, CommandError> {
    let kind: String = row.get(4)?;
    let status: String = row.get(9)?;
    Ok(CandidateRow {
        id: row.get(0)?,
        project_id: row.get(1)?,
        session_id: row.get(2)?,
        created_at: row.get(3)?,
        kind: enum_from_text(&kind)?,
        title: row.get(5)?,
        reason: row.get(6)?,
        operations_json: row.get(7)?,
        preview_path: row.get(8)?,
        status: enum_from_text(&status)?,
        before_json: row.get(10)?,
        result_text: row.get(11)?,
        decided_at: row.get(12)?,
    })
}
