use rusqlite::{Connection, OptionalExtension, Row, params};

pub(crate) struct ProviderRow {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub credential_ref: Option<String>,
    pub revision: u32,
    pub default_model_id: Option<String>,
}

fn provider(row: &Row<'_>) -> rusqlite::Result<ProviderRow> {
    Ok(ProviderRow {
        id: row.get(0)?,
        name: row.get(1)?,
        base_url: row.get(2)?,
        credential_ref: row.get(3)?,
        revision: row.get(4)?,
        default_model_id: row.get(5)?,
    })
}

pub(crate) fn list(connection: &Connection) -> rusqlite::Result<Vec<ProviderRow>> {
    connection
        .prepare(
            "SELECT id, name, base_url, credential_ref, revision, default_model_id FROM model_providers
             WHERE deleted_at IS NULL ORDER BY name, id",
        )?
        .query_map([], provider)?
        .collect()
}

pub(crate) fn active(connection: &Connection, id: &str) -> rusqlite::Result<Option<ProviderRow>> {
    connection
        .query_row(
            "SELECT id, name, base_url, credential_ref, revision, default_model_id FROM model_providers
             WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            provider,
        )
        .optional()
}

pub(crate) fn name_taken(
    connection: &Connection,
    name: &str,
    except: Option<&str>,
) -> rusqlite::Result<bool> {
    connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM model_providers WHERE name = ?1 AND deleted_at IS NULL
         AND (?2 IS NULL OR id <> ?2))",
        params![name, except],
        |row| row.get(0),
    )
}

pub(crate) fn insert(connection: &Connection, row: &ProviderRow) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO model_providers (id, name, base_url, credential_ref)
         VALUES (?1, ?2, ?3, ?4)",
        params![row.id, row.name, row.base_url, row.credential_ref],
    )?;
    Ok(())
}

pub(crate) fn update(connection: &Connection, row: &ProviderRow) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE model_providers SET name = ?2, credential_ref = ?3, revision = revision + 1
         WHERE id = ?1",
        params![row.id, row.name, row.credential_ref],
    )?;
    Ok(())
}

pub(crate) fn set_default_model(
    connection: &Connection,
    id: &str,
    model_id: Option<&str>,
) -> rusqlite::Result<usize> {
    connection.execute(
        "UPDATE model_providers SET default_model_id = ?2
         WHERE id = ?1 AND deleted_at IS NULL",
        params![id, model_id],
    )
}

pub(crate) fn deactivate(connection: &Connection, row: &ProviderRow) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE model_providers SET deleted_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
         credential_ref = NULL, revision = revision + 1 WHERE id = ?1",
        [&row.id],
    )?;
    if let Some(reference) = row.credential_ref.as_deref() {
        queue_cleanup(connection, reference)?;
    }
    Ok(())
}

pub(crate) fn queue_cleanup(connection: &Connection, reference: &str) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO model_provider_credential_cleanup (credential_ref) VALUES (?1)
         ON CONFLICT(credential_ref) DO NOTHING",
        [reference],
    )?;
    Ok(())
}

pub(crate) fn finish_cleanup(connection: &Connection, reference: &str) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM model_provider_credential_cleanup WHERE credential_ref = ?1",
        [reference],
    )?;
    Ok(())
}

pub(crate) fn unreferenced_credentials(connection: &Connection) -> rusqlite::Result<Vec<String>> {
    connection
        .prepare(
            "SELECT credential_ref FROM model_provider_credential_cleanup AS pending
             WHERE NOT EXISTS (SELECT 1 FROM model_providers
                 WHERE credential_ref = pending.credential_ref)",
        )?
        .query_map([], |row| row.get(0))?
        .collect()
}

pub(crate) fn cleanup_pending(connection: &Connection) -> rusqlite::Result<bool> {
    connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM model_provider_credential_cleanup)",
        [],
        |row| row.get(0),
    )
}
