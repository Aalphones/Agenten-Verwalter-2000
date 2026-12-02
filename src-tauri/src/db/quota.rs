//! Gespeicherte Messpunkte des fünfstündigen Claude-Kontingents.
use rusqlite::{Connection, OptionalExtension, params};

use crate::consumption::model::QuotaSample;
use crate::error::CommandError;

pub fn insert_sample(connection: &Connection, sample: &QuotaSample) -> Result<(), CommandError> {
    let Some(resets_at) = sample.resets_at else {
        return Ok(());
    };
    let Some(five_hour) = sample.five_hour else {
        return Ok(());
    };
    let rounded = (five_hour * 100.0).round() / 100.0;
    let previous: Option<(Option<i64>, Option<f64>)> = connection
        .query_row(
            "SELECT resets_at, five_hour FROM quota_samples ORDER BY at DESC, id DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if previous.is_some_and(|(reset, share)| {
        reset == Some(resets_at)
            && share.is_some_and(|v| (v * 100.0).round() == (rounded * 100.0).round())
    }) {
        return Ok(());
    }
    connection.execute(
        "INSERT INTO quota_samples (at, source, five_hour, seven_day, resets_at, limited, session_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![sample.at, sample.source, rounded, sample.seven_day, resets_at, sample.limited, sample.session_id],
    )?;
    Ok(())
}

pub fn insert_transcript_hit(
    connection: &Connection,
    resets_at_s: i64,
    at_ms: f64,
) -> Result<(), CommandError> {
    connection.execute(
        "INSERT OR IGNORE INTO quota_samples (at, source, five_hour, resets_at, limited) VALUES (?1, 'transcript', 1.0, ?2, 1)",
        params![at_ms, resets_at_s],
    )?;
    Ok(())
}

pub fn samples_since(
    connection: &Connection,
    at_ms: f64,
) -> Result<Vec<QuotaSample>, CommandError> {
    let mut statement = connection.prepare("SELECT at, source, five_hour, seven_day, resets_at, limited, session_id FROM quota_samples WHERE at >= ?1 ORDER BY at, id")?;
    let result = statement
        .query_map(params![at_ms], |row| {
            Ok(QuotaSample {
                at: row.get(0)?,
                source: row.get(1)?,
                five_hour: row.get(2)?,
                seven_day: row.get(3)?,
                resets_at: row.get(4)?,
                limited: row.get::<_, i64>(5)? != 0,
                session_id: row.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(result)
}
