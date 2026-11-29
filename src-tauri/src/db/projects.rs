//! Tabelle `projects`: eine Zeile je Vorhaben; seine Sessions verweisen über `sessions.project_id`.
use rusqlite::{Connection, OptionalExtension, params};

use crate::error::CommandError;

#[derive(Debug, Clone)]
pub struct ProjectRow {
    pub id: String,
    pub name: String,
    pub created_at: f64,
    /// TL;DR als JSON; nur gelesen — geschrieben wird es über `db::tldr`, `insert` lässt es leer.
    pub tldr: Option<String>,
    pub tldr_at: Option<f64>,
    pub tldr_sources: Option<u32>,
    /// Der Name ist automatisch entstanden und darf nachgezogen werden; von Hand gesetzt = `false`.
    pub name_auto: bool,
    /// „Automatisch weiter“ ist an (ADR 040).
    pub auto_handoff: bool,
}

pub fn insert(connection: &Connection, row: &ProjectRow) -> Result<(), CommandError> {
    connection.execute(
        "INSERT INTO projects (id, name, created_at, name_auto) VALUES (?1, ?2, ?3, ?4)",
        params![row.id, row.name, row.created_at, row.name_auto],
    )?;
    Ok(())
}

/// Alle nicht archivierten Vorhaben, neueste zuerst.
pub fn load_active(connection: &Connection) -> Result<Vec<ProjectRow>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT id, name, created_at, tldr, tldr_at, tldr_sources, name_auto, auto_handoff \
         FROM projects WHERE archived_at IS NULL ORDER BY created_at DESC",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok(ProjectRow {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
                tldr: row.get(3)?,
                tldr_at: row.get(4)?,
                tldr_sources: row.get(5)?,
                name_auto: row.get(6)?,
                auto_handoff: row.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<ProjectRow>>>()?;
    Ok(rows)
}

/// Ein Vorhaben unabhängig davon, ob es archiviert ist; `None`, wenn es die Zeile nicht gibt.
pub fn load_one(connection: &Connection, id: &str) -> Result<Option<ProjectRow>, CommandError> {
    let row = connection
        .query_row(
            "SELECT id, name, created_at, tldr, tldr_at, tldr_sources, name_auto, auto_handoff \
             FROM projects WHERE id = ?1",
            params![id],
            |row| {
                Ok(ProjectRow {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    tldr: row.get(3)?,
                    tldr_at: row.get(4)?,
                    tldr_sources: row.get(5)?,
                    name_auto: row.get(6)?,
                    auto_handoff: row.get(7)?,
                })
            },
        )
        .optional()?;
    Ok(row)
}

/// Ein archiviertes Vorhaben, wie die Archiv-Suche es braucht.
#[derive(Debug, Clone)]
pub struct ArchivedRow {
    pub id: String,
    pub name: String,
    pub created_at: f64,
    pub archived_at: f64,
}

/// Alle archivierten Vorhaben, jüngst archivierte zuerst; `id` macht die Reihenfolge eindeutig,
/// damit sich Seiten derselben Suche nicht überlappen.
pub fn load_archived(connection: &Connection) -> Result<Vec<ArchivedRow>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT id, name, created_at, archived_at FROM projects \
         WHERE archived_at IS NOT NULL ORDER BY archived_at DESC, id ASC",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok(ArchivedRow {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
                archived_at: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<ArchivedRow>>>()?;
    Ok(rows)
}

/// `auto`: der Name stammt nicht vom Benutzer und darf später nachgezogen werden.
pub fn rename(
    connection: &Connection,
    id: &str,
    name: &str,
    auto: bool,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE projects SET name = ?2, name_auto = ?3 WHERE id = ?1",
        params![id, name, auto],
    )?;
    Ok(())
}

pub fn set_auto_handoff(
    connection: &Connection,
    id: &str,
    enabled: bool,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE projects SET auto_handoff = ?2 WHERE id = ?1",
        params![id, enabled],
    )?;
    Ok(())
}

/// Archiviert das Vorhaben samt aller seiner Sessions in einer Transaktion — ein halb archiviertes
/// Vorhaben käme nach einem Neustart ohne seine Sessions oder mit Sessions ohne Vorhaben zurück.
pub fn archive(
    connection: &mut Connection,
    id: &str,
    archived_at: f64,
) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    transaction.execute(
        "UPDATE projects SET archived_at = ?2 WHERE id = ?1",
        params![id, archived_at],
    )?;
    transaction.execute(
        "UPDATE sessions SET archived_at = ?2 WHERE project_id = ?1",
        params![id, archived_at],
    )?;
    transaction.commit()?;
    Ok(())
}

/// Holt ein archiviertes Vorhaben samt aller seiner Sessions zurück, in einer Transaktion wie
/// `archive`. Ein unbekanntes oder nicht archiviertes Vorhaben ist ein Fehler; die Transaktion
/// wird dann ohne Änderung verworfen.
pub fn restore(connection: &mut Connection, id: &str) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    let restored = transaction.execute(
        "UPDATE projects SET archived_at = NULL, trimmed_at = NULL \
         WHERE id = ?1 AND archived_at IS NOT NULL",
        params![id],
    )?;
    if restored == 0 {
        return Err(CommandError::Internal(format!(
            "Kein archiviertes Vorhaben: {id}"
        )));
    }
    transaction.execute(
        "UPDATE sessions SET archived_at = NULL WHERE project_id = ?1",
        params![id],
    )?;
    transaction.commit()?;
    Ok(())
}

/// `false` auch für ein unbekanntes Vorhaben.
pub fn is_archived(connection: &Connection, id: &str) -> Result<bool, CommandError> {
    let is_archived = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM projects WHERE id = ?1 AND archived_at IS NOT NULL)",
        params![id],
        |row| row.get(0),
    )?;
    Ok(is_archived)
}

/// Merkt den Zeitpunkt (ms seit 1970), zu dem das Scratchpad zuletzt ausgedünnt wurde (ADR 078).
pub fn set_trimmed(connection: &Connection, id: &str, at: f64) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE projects SET trimmed_at = ?2 WHERE id = ?1",
        params![id, at],
    )?;
    Ok(())
}

/// IDs der archivierten Vorhaben, die noch nicht ausgedünnt sind (ADR 078).
pub fn untrimmed_archived(connection: &Connection) -> Result<Vec<String>, CommandError> {
    let mut statement = connection
        .prepare("SELECT id FROM projects WHERE archived_at IS NOT NULL AND trimmed_at IS NULL")?;
    let ids = statement
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(ids)
}

/// Vorhaben, die vor `cutoff` (ms seit 1970) archiviert wurden, ältestes zuerst: `(ID, Name)`.
pub fn archived_before(
    connection: &Connection,
    cutoff: f64,
) -> Result<Vec<(String, String)>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT id, name FROM projects WHERE archived_at IS NOT NULL AND archived_at < ?1 \
         ORDER BY archived_at ASC, id ASC",
    )?;
    let rows = statement
        .query_map(params![cutoff], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
    Ok(rows)
}

/// `false` auch für ein unbekanntes, aktives oder nicht vor `cutoff` archiviertes Vorhaben.
pub fn is_archived_before(
    connection: &Connection,
    id: &str,
    cutoff: f64,
) -> Result<bool, CommandError> {
    let is_due = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM projects \
         WHERE id = ?1 AND archived_at IS NOT NULL AND archived_at < ?2)",
        params![id, cutoff],
        |row| row.get(0),
    )?;
    Ok(is_due)
}

/// Zahl der vor `cutoff` archivierten Vorhaben und ihrer Sessions.
pub fn count_archived_before(
    connection: &Connection,
    cutoff: f64,
) -> Result<(u32, u32), CommandError> {
    let counts = connection.query_row(
        "SELECT COUNT(DISTINCT projects.id), COUNT(sessions.id) FROM projects \
         LEFT JOIN sessions ON sessions.project_id = projects.id \
         WHERE projects.archived_at IS NOT NULL AND projects.archived_at < ?1",
        params![cutoff],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(counts)
}

/// Löscht die Zeile nur, solange das Vorhaben archiviert ist; `false`: keine Zeile betroffen.
/// Vorher müssen seine Sessions gelöscht sein.
pub fn delete_archived(connection: &Connection, id: &str) -> Result<bool, CommandError> {
    let deleted = connection.execute(
        "DELETE FROM projects WHERE id = ?1 AND archived_at IS NOT NULL",
        params![id],
    )?;
    Ok(deleted > 0)
}

/// Nur für ein Vorhaben ohne Sessions: `sessions.project_id` verweist auf die Zeile.
pub fn delete(connection: &Connection, id: &str) -> Result<(), CommandError> {
    connection.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    Ok(())
}
