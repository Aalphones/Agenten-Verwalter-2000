//! Persistierte Verbrauchsbelege einer Session.
use rusqlite::{Connection, params};

use crate::error::CommandError;

pub fn delete_for_session(connection: &Connection, session_id: &str) -> Result<(), CommandError> {
    connection.execute(
        "DELETE FROM consumption_summaries WHERE session_id = ?1",
        params![session_id],
    )?;
    Ok(())
}
