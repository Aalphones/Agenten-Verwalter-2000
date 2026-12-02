//! Laufprotokoll der Stations-Skripte: eine Zeile je ausgeführtem oder übersprungenem Schritt.
use std::collections::BTreeMap;

use rusqlite::{Connection, params};

use crate::error::CommandError;

/// Eine Zeile des Laufprotokolls, wie sie geschrieben wird.
pub struct RunRow {
    pub project_id: String,
    pub station_id: String,
    pub repo: String,
    pub hook: String,
    pub step: String,
    pub outcome: String,
    pub reason: Option<String>,
    pub duration_ms: u64,
    pub output_chars: u64,
    pub at: f64,
}

/// Repo, Hook und Schritt.
type StepKey = (String, String, String);
/// Ergebnis, Dauer in ms und Zeitpunkt eines Laufs.
type RunSample = (String, u64, f64);

/// Auswertung je Repo · Hook · Schritt.
#[derive(Debug, Clone)]
pub struct StepStats {
    pub repo: String,
    pub hook: String,
    pub step: String,
    pub runs: u32,
    pub failed: u32,
    pub skipped: u32,
    pub median_ms: u64,
    pub last_at: f64,
}

/// Schreibt alle Zeilen in einer Transaktion.
pub fn insert_runs(connection: &mut Connection, rows: &[RunRow]) -> Result<(), CommandError> {
    let transaction = connection.transaction()?;
    {
        let mut statement = transaction.prepare(
            "INSERT INTO station_hook_runs
                 (project_id, station_id, repo, hook, step, outcome, reason, duration_ms,
                  output_chars, at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        )?;
        for row in rows {
            statement.execute(params![
                row.project_id,
                row.station_id,
                row.repo,
                row.hook,
                row.step,
                row.outcome,
                row.reason,
                i64::try_from(row.duration_ms).unwrap_or(i64::MAX),
                i64::try_from(row.output_chars).unwrap_or(i64::MAX),
                row.at,
            ])?;
        }
    }
    transaction.commit()?;
    Ok(())
}

/// Läufe seit `since_ms` je Repo · Hook · Schritt, nach Repo, Hook und Schritt geordnet.
pub fn stats(connection: &Connection, since_ms: f64) -> Result<Vec<StepStats>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT repo, hook, step, outcome, duration_ms, at
         FROM station_hook_runs
         WHERE at >= ?1
         ORDER BY repo, hook, step, at",
    )?;
    let rows = statement.query_map(params![since_ms], |row| {
        Ok((
            (
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ),
            row.get::<_, String>(3)?,
            u64::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
            row.get::<_, f64>(5)?,
        ))
    })?;
    let mut grouped: BTreeMap<StepKey, Vec<RunSample>> = BTreeMap::new();
    for row in rows {
        let (key, outcome, duration_ms, at) = row?;
        grouped
            .entry(key)
            .or_default()
            .push((outcome, duration_ms, at));
    }
    Ok(grouped
        .into_iter()
        .map(|((repo, hook, step), runs)| summarize(repo, hook, step, &runs))
        .collect())
}

fn summarize(repo: String, hook: String, step: String, runs: &[RunSample]) -> StepStats {
    let count_of = |wanted: &str| {
        let count = runs
            .iter()
            .filter(|(outcome, _, _): &&(String, u64, f64)| outcome == wanted)
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    };
    // Übersprungene Schritte haben keine Dauer; sie verfälschten den Median.
    let mut durations: Vec<u64> = runs
        .iter()
        .filter(|(outcome, _, _): &&(String, u64, f64)| outcome != "skipped")
        .map(|(_, duration_ms, _): &(String, u64, f64)| *duration_ms)
        .collect();
    durations.sort_unstable();
    let median_ms = durations.get(durations.len() / 2).copied().unwrap_or(0);
    StepStats {
        repo,
        hook,
        step,
        runs: u32::try_from(runs.len()).unwrap_or(u32::MAX),
        failed: count_of("failed"),
        skipped: count_of("skipped"),
        median_ms,
        last_at: runs
            .iter()
            .map(|(_, _, at): &(String, u64, f64)| *at)
            .fold(0.0, f64::max),
    }
}
