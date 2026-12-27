use rusqlite::{Connection, OptionalExtension, Transaction, params};

pub(crate) struct Snapshot {
    pub revision: u32,
    pub fetched_at: String,
    pub refresh_failed: bool,
    pub entries: Vec<String>,
}

pub(crate) fn load(connection: &Connection, id: &str) -> rusqlite::Result<Option<Snapshot>> {
    let header = connection
        .query_row(
            "SELECT revision, fetched_at, refresh_failed FROM model_catalogs
             WHERE provider_id = ?1 ORDER BY revision DESC LIMIT 1",
            [id],
            |row| Ok((row.get::<_, u32>(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((revision, fetched_at, refresh_failed)) = header else {
        return Ok(None);
    };
    let entries = connection
        .prepare(
            "SELECT details FROM model_catalog_entries
             WHERE provider_id = ?1 AND revision = ?2 ORDER BY model_id",
        )?
        .query_map(params![id, revision], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(Snapshot {
        revision,
        fetched_at,
        refresh_failed,
        entries,
    }))
}

pub(crate) fn replace(
    transaction: &Transaction<'_>,
    id: &str,
    revision: u32,
    entries: &[(String, String)],
) -> rusqlite::Result<String> {
    // Pro Anbieter bleibt nur die letzte erfolgreiche Revision bestehen.
    transaction.execute("DELETE FROM model_catalogs WHERE provider_id = ?1", [id])?;
    let fetched_at = transaction.query_row(
        "INSERT INTO model_catalogs (provider_id, revision, fetched_at)
         VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) RETURNING fetched_at",
        params![id, revision],
        |row| row.get(0),
    )?;
    let mut insert = transaction.prepare_cached(
        "INSERT INTO model_catalog_entries (provider_id, revision, model_id, details)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for (model_id, details) in entries {
        insert.execute(params![id, revision, model_id, details])?;
    }
    Ok(fetched_at)
}

pub(crate) fn mark_stale(connection: &Connection, id: &str) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE model_catalogs SET refresh_failed = 1 WHERE provider_id = ?1",
        [id],
    )?;
    Ok(())
}

pub(crate) fn current_entry(
    connection: &Connection,
    provider_id: &str,
    revision: u32,
    model_id: &str,
) -> rusqlite::Result<Option<String>> {
    connection
        .query_row(
            "SELECT entries.details FROM model_catalog_entries entries
         JOIN model_catalogs catalog USING (provider_id, revision)
         WHERE entries.provider_id = ?1 AND entries.revision = ?2 AND entries.model_id = ?3
           AND catalog.refresh_failed = 0",
            params![provider_id, revision, model_id],
            |row| row.get(0),
        )
        .optional()
}

/// Letzter bekannter Eintrag dieser Revision. Eine Abrufstörung entzieht dem Modell keine
/// Fähigkeiten. Für die Kostenfreigabe gilt weiterhin ausschließlich `current_entry`.
pub(crate) fn known_entry(
    connection: &Connection,
    provider_id: &str,
    revision: u32,
    model_id: &str,
) -> rusqlite::Result<Option<String>> {
    connection.query_row(
        "SELECT details FROM model_catalog_entries WHERE provider_id = ?1 AND revision = ?2 AND model_id = ?3",
        params![provider_id, revision, model_id],
        |row| row.get(0),
    ).optional()
}
