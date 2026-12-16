//! Tabelle `pending_commit_scans`: Zeitfenster beendeter Git-Befehle, deren Commit-Suche noch
//! aussteht (ADR 097).
use rusqlite::{Connection, params};

use crate::error::CommandError;

/// Ein gespeichertes Zeitfenster, Anfang und Ende in ms seit 1970.
pub struct PendingCommitScan {
    pub id: i64,
    pub started_at: f64,
    pub ended_at: f64,
}

/// Schreibt die Zeitfenster `(Anfang, Ende)` einer Session in einer Transaktion.
pub fn insert_all(
    connection: &mut Connection,
    session_id: &str,
    windows: &[(f64, f64)],
    created_at: f64,
) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    {
        let mut statement = transaction.prepare(
            "INSERT INTO pending_commit_scans (session_id, started_at, ended_at, created_at) \
             VALUES (?1, ?2, ?3, ?4)",
        )?;
        for (started_at, ended_at) in windows {
            statement.execute(params![session_id, started_at, ended_at, created_at])?;
        }
    }
    transaction.commit()?;
    Ok(())
}

/// Die Zeitfenster der Session in der Reihenfolge, in der sie gespeichert wurden.
pub fn load_for(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<PendingCommitScan>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT id, started_at, ended_at FROM pending_commit_scans WHERE session_id = ?1 \
         ORDER BY id",
    )?;
    let scans = statement
        .query_map(params![session_id], |row| {
            Ok(PendingCommitScan {
                id: row.get(0)?,
                started_at: row.get(1)?,
                ended_at: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<PendingCommitScan>>>()?;
    Ok(scans)
}

/// Löscht die genannten Zeitfenster in einer Transaktion.
pub fn delete(connection: &mut Connection, ids: &[i64]) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    {
        let mut statement =
            transaction.prepare("DELETE FROM pending_commit_scans WHERE id = ?1")?;
        for id in ids {
            statement.execute(params![id])?;
        }
    }
    transaction.commit()?;
    Ok(())
}

/// Die Sessions, für die noch Zeitfenster gespeichert sind.
pub fn session_ids(connection: &Connection) -> Result<Vec<String>, CommandError> {
    let mut statement = connection
        .prepare("SELECT DISTINCT session_id FROM pending_commit_scans ORDER BY session_id")?;
    let ids = statement
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(ids)
}

/// Löscht die Zeitfenster, die vor `created_before` (ms seit 1970) gespeichert wurden; liefert ihre
/// Zahl.
pub fn delete_older_than(
    connection: &Connection,
    created_before: f64,
) -> Result<usize, CommandError> {
    let deleted = connection.execute(
        "DELETE FROM pending_commit_scans WHERE created_at < ?1",
        params![created_before],
    )?;
    Ok(deleted)
}
