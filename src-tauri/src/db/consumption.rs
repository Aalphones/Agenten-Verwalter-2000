//! Persistierte Kennzahlen je Session und Marken des Vergleichs ([ADR 080](../../../docs/decisions/080-verbrauchsbeleg.md)).
use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::consumption::model::ContextProbe;
use crate::consumption::summary::{BaseParts, SkillLoads, SummaryRow, TranscriptMeta};
use crate::error::CommandError;

const SUMMARY_COLUMNS: &str = "session_id, computed_at, transcript_bytes, transcript_modified, \
     first_call_at, stage, model, calls, usd, start_context, peak_context, base_tokens, \
     compactions, rewrites, themes, skills, base_parts, usd_buckets, rule_files";
/// Wie `SUMMARY_COLUMNS`, aber ohne die großen JSON-Spalten: für Vergleiche, die nur Kennzahlen brauchen.
const LIGHT_COLUMNS: &str = "session_id, computed_at, transcript_bytes, transcript_modified, \
     first_call_at, stage, model, calls, usd, start_context, peak_context, base_tokens, \
     compactions, rewrites, themes, '{}', '{}', usd_buckets, rule_files";

/// Eine Marke: ein Tag, an dem sich etwas geändert hat.
#[derive(Debug, Clone)]
pub struct MarkRow {
    pub id: i64,
    pub date: String,
    pub label: String,
    pub created_at: f64,
    pub created_by: String,
}

pub fn delete_for_session(connection: &Connection, session_id: &str) -> Result<(), CommandError> {
    connection.execute(
        "DELETE FROM consumption_summaries WHERE session_id = ?1",
        params![session_id],
    )?;
    Ok(())
}

/// Schreibt oder erneuert die Zeile der Session.
pub fn upsert_summary(connection: &Connection, row: &SummaryRow) -> Result<(), CommandError> {
    connection.execute(
        &format!(
            "INSERT OR REPLACE INTO consumption_summaries ({SUMMARY_COLUMNS}) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, \
                     ?18, ?19)"
        ),
        params![
            row.session_id,
            row.computed_at,
            i64::try_from(row.transcript.bytes).unwrap_or(i64::MAX),
            row.transcript.modified,
            row.first_call_at,
            row.stage,
            row.model,
            row.calls,
            row.usd,
            row.start_context,
            row.peak_context,
            row.base_tokens,
            row.compactions,
            row.rewrites,
            json_text(&row.themes)?,
            json_text(&row.skills)?,
            json_text(&row.base_parts)?,
            row.usd_buckets,
            row.rule_files,
        ],
    )?;
    Ok(())
}

/// Größe und Änderungszeit des Verlaufs, mit dem die Zeile gerechnet wurde.
pub fn summary_state(
    connection: &Connection,
    session_id: &str,
) -> Result<Option<TranscriptMeta>, CommandError> {
    let found = connection
        .query_row(
            "SELECT transcript_bytes, transcript_modified, usd_buckets, rule_files FROM consumption_summaries \
             WHERE session_id = ?1",
            params![session_id],
            |row| {
                let bytes: i64 = row.get(0)?;
                let buckets: String = row.get(2)?;
                let rules: String = row.get(3)?;
                if buckets == "{}" && rules == "{}" { return Ok(None); }
                Ok(Some(TranscriptMeta {
                    bytes: u64::try_from(bytes).unwrap_or(0),
                    modified: row.get(1)?,
                }))
            },
        )
        .optional()?;
    Ok(found.flatten())
}

/// Alle Zeilen; die Menge ist klein (1 174 am 2026-12-01).
pub fn load_summaries(connection: &Connection) -> Result<Vec<SummaryRow>, CommandError> {
    load_with(connection, SUMMARY_COLUMNS)
}

/// Alle Zeilen ohne Skill-Ladungen und Grundlast-Teile.
pub fn load_summaries_light(connection: &Connection) -> Result<Vec<SummaryRow>, CommandError> {
    load_with(connection, LIGHT_COLUMNS)
}

fn load_with(connection: &Connection, columns: &str) -> Result<Vec<SummaryRow>, CommandError> {
    let mut statement = connection.prepare(&format!(
        "SELECT {columns} FROM consumption_summaries ORDER BY first_call_at"
    ))?;
    let rows = statement
        .query_map([], read_summary)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn read_summary(row: &Row<'_>) -> rusqlite::Result<SummaryRow> {
    let bytes: i64 = row.get(2)?;
    let themes: String = row.get(14)?;
    let skills: String = row.get(15)?;
    let base_parts: String = row.get(16)?;
    Ok(SummaryRow {
        session_id: row.get(0)?,
        computed_at: row.get(1)?,
        transcript: TranscriptMeta {
            bytes: u64::try_from(bytes).unwrap_or(0),
            modified: row.get(3)?,
        },
        first_call_at: row.get(4)?,
        stage: row.get(5)?,
        model: row.get(6)?,
        calls: row.get(7)?,
        usd: row.get(8)?,
        start_context: row.get(9)?,
        peak_context: row.get(10)?,
        base_tokens: row.get(11)?,
        compactions: row.get(12)?,
        rewrites: row.get(13)?,
        themes: serde_json::from_str::<BTreeMap<String, f64>>(&themes).unwrap_or_default(),
        skills: serde_json::from_str::<SkillLoads>(&skills).unwrap_or_default(),
        base_parts: serde_json::from_str::<BaseParts>(&base_parts).unwrap_or_default(),
        usd_buckets: row.get(17)?,
        rule_files: row.get(18)?,
        call_costs: Vec::new(),
    })
}

fn json_text<T: serde::Serialize>(value: &T) -> Result<String, CommandError> {
    serde_json::to_string(value).map_err(|error| CommandError::Database(error.to_string()))
}

/// Legt eine Marke an; `date` ist `YYYY-MM-DD`.
pub fn add_mark(
    connection: &Connection,
    date: &str,
    label: &str,
    created_by: &str,
    now: f64,
) -> Result<i64, CommandError> {
    connection.execute(
        "INSERT INTO consumption_marks (date, label, created_at, created_by) \
         VALUES (?1, ?2, ?3, ?4)",
        params![date, label, now, created_by],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn remove_mark(connection: &Connection, id: i64) -> Result<(), CommandError> {
    connection.execute("DELETE FROM consumption_marks WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn list_marks(connection: &Connection) -> Result<Vec<MarkRow>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT id, date, label, created_at, created_by FROM consumption_marks \
         ORDER BY date, id",
    )?;
    let marks = statement
        .query_map([], |row| {
            Ok(MarkRow {
                id: row.get(0)?,
                date: row.get(1)?,
                label: row.get(2)?,
                created_at: row.get(3)?,
                created_by: row.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(marks)
}

/// Sessions der Betriebsart Claude: die Kandidaten fürs Nachrechnen.
pub fn claude_session_ids(connection: &Connection) -> Result<Vec<String>, CommandError> {
    let mut statement = connection
        .prepare("SELECT id FROM sessions WHERE operating_mode = 'claude' ORDER BY id")?;
    let ids = statement
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(ids)
}

/// Eine Claude-Session eines nicht archivierten Vorhabens, wie die Session-Übersicht sie braucht.
#[derive(Debug, Clone)]
pub struct OverviewSession {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub running_ms: f64,
}

/// Claude-Sessions nicht archivierter Vorhaben; eine kurze Abfrage, keine Verbindung über die Rechnung.
pub fn overview_sessions(connection: &Connection) -> Result<Vec<OverviewSession>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT s.id, s.project_id, s.name, s.running_ms FROM sessions s \
         JOIN projects p ON p.id = s.project_id \
         WHERE s.operating_mode = 'claude' AND s.archived_at IS NULL AND p.archived_at IS NULL",
    )?;
    let sessions = statement
        .query_map([], |row| {
            Ok(OverviewSession {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                running_ms: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(sessions)
}

/// Stufe der Station, die diese Session ist; `None` bei einer gewöhnlichen Session.
pub fn stage_of_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Option<String>, CommandError> {
    let stage = connection
        .query_row(
            "SELECT stage FROM implementation_stations WHERE session_id = ?1",
            params![session_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(stage)
}

/// Betriebsart und Nummer im Vorhaben einer Session.
pub fn mode_and_number(
    connection: &Connection,
    session_id: &str,
) -> Result<Option<(String, u32)>, CommandError> {
    let found = connection
        .query_row(
            "SELECT operating_mode, number FROM sessions WHERE id = ?1",
            params![session_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(found)
}

pub fn insert_probe(connection: &Connection, probe: &ContextProbe) -> Result<(), CommandError> {
    let parts = serde_json::json!({"categories": probe.categories, "files": probe.files, "skills": probe.skills});
    connection.execute("INSERT INTO context_probes (at, workspace, label, total, parts) VALUES (?1, ?2, ?3, ?4, ?5)", params![probe.at, probe.workspace, probe.label, probe.total, parts.to_string()])?;
    Ok(())
}

pub fn last_probe(
    connection: &Connection,
    workspace: &str,
) -> Result<Option<ContextProbe>, CommandError> {
    let result = connection.query_row("SELECT at, workspace, label, total, parts FROM context_probes WHERE workspace = ?1 ORDER BY at DESC, id DESC LIMIT 1", params![workspace], |row| {
        let parts: String = row.get(4)?;
        let parts: serde_json::Value = serde_json::from_str(&parts).unwrap_or_default();
        let read = |key: &str| -> Vec<(String, u32)> { serde_json::from_value(parts.get(key).cloned().unwrap_or_default()).unwrap_or_default() };
        Ok(ContextProbe { at: row.get(0)?, workspace: row.get(1)?, label: row.get(2)?, total: row.get(3)?, categories: read("categories"), files: read("files"), skills: read("skills") })
    }).optional()?;
    Ok(result)
}
