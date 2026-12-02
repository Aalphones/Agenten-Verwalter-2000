//! Kassenbuch für einmalige Aufrufe des Verwalters.
use rusqlite::{Connection, params};

use crate::consumption::model::OwnRunSum;
use crate::error::CommandError;

pub struct OwnRunRecord<'a> {
    pub at: f64,
    pub purpose: &'a str,
    pub model: &'a str,
    pub session_id: Option<&'a str>,
    pub project_id: Option<&'a str>,
    pub implementation_id: Option<&'a str>,
    pub phase_key: Option<&'a str>,
    pub input_tokens: i64,
    pub cache_write_tokens: i64,
    pub cache_read_tokens: i64,
    pub output_tokens: i64,
    pub usd: Option<f64>,
    pub duration_ms: Option<i64>,
    pub ok: bool,
}

pub fn insert(connection: &Connection, run: &OwnRunRecord<'_>) -> Result<(), CommandError> {
    connection.execute(
        "INSERT INTO own_runs (at, purpose, model, session_id, project_id, implementation_id, \
             phase_key, input_tokens, cache_write_tokens, cache_read_tokens, output_tokens, usd, \
             duration_ms, ok) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            run.at,
            run.purpose,
            run.model,
            run.session_id,
            run.project_id,
            run.implementation_id,
            run.phase_key,
            run.input_tokens,
            run.cache_write_tokens,
            run.cache_read_tokens,
            run.output_tokens,
            run.usd,
            run.duration_ms,
            run.ok,
        ],
    )?;
    Ok(())
}

pub fn sums_for_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<OwnRunSum>, CommandError> {
    sums_by(connection, "session_id", session_id, "")
}

pub fn sums_for_implementation(
    connection: &Connection,
    implementation_id: &str,
) -> Result<Vec<OwnRunSum>, CommandError> {
    sums_by(connection, "implementation_id", implementation_id, "")
}

/// Läufe der Umsetzung, die keiner Session gehören (etwa das Ordnen des Berichts). Die Läufe der
/// Station-Sessions stehen schon im Beleg der Station und zählen hier nicht noch einmal.
pub fn sums_for_implementation_without_session(
    connection: &Connection,
    implementation_id: &str,
) -> Result<Vec<OwnRunSum>, CommandError> {
    sums_by(
        connection,
        "implementation_id",
        implementation_id,
        "AND session_id IS NULL",
    )
}

pub fn sums_for_project(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<OwnRunSum>, CommandError> {
    sums_by(connection, "project_id", project_id, "")
}

fn sums_by(
    connection: &Connection,
    column: &str,
    value: &str,
    extra: &str,
) -> Result<Vec<OwnRunSum>, CommandError> {
    let sql = format!(
        "SELECT purpose, model, COUNT(*), \
             SUM(input_tokens + cache_write_tokens + cache_read_tokens + output_tokens), SUM(usd) \
         FROM own_runs WHERE {column} = ?1 {extra} GROUP BY purpose, model \
         ORDER BY purpose, model"
    );
    let mut statement = connection.prepare(&sql)?;
    let sums = statement
        .query_map(params![value], |row| {
            let runs: i64 = row.get(2)?;
            let tokens: i64 = row.get(3)?;
            Ok(OwnRunSum {
                purpose: row.get(0)?,
                model: row.get(1)?,
                runs: u32::try_from(runs).unwrap_or(u32::MAX),
                tokens: u32::try_from(tokens).unwrap_or(u32::MAX),
                usd: row.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(sums)
}

pub fn delete_for_session(connection: &Connection, session_id: &str) -> Result<(), CommandError> {
    connection.execute(
        "DELETE FROM own_runs WHERE session_id = ?1",
        params![session_id],
    )?;
    Ok(())
}

pub fn delete_for_project(connection: &Connection, project_id: &str) -> Result<(), CommandError> {
    connection.execute(
        "DELETE FROM own_runs WHERE project_id = ?1",
        params![project_id],
    )?;
    Ok(())
}
