//! Verbrauchsbeleg: rechnet aus dem Transkript der Claude-Kommandozeile, wohin die Kosten einer
//! Session gingen ([ADR 080](../../../docs/decisions/080-verbrauchsbeleg.md)).
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::agents::claude::locate;
use crate::db::Database;
use crate::db::consumption as rows;

pub mod attribute;
pub mod backfill;
pub mod cache;
pub mod classify;
pub mod compare;
pub mod implementation;
pub mod kpis;
pub mod model;
pub mod overview;
pub mod probe;
pub mod quota;
pub mod receipt;
pub mod render;
pub mod retro;
pub mod rules;
pub mod summary;
pub mod tools;
pub mod transcript;
pub mod weights;
pub mod whatif;

pub use model::ConsumptionReceipt;

use summary::{SummaryRow, TranscriptMeta, summary_of};

const TRANSCRIPT_EXTENSION: &str = "jsonl";
/// Stufe einer gewöhnlichen Session, die keine Station ist.
pub const STAGE_SESSION: &str = "Session";

/// Rechnet den Beleg einer Transkript-Datei.
pub fn receipt_from_transcript(path: &Path) -> Result<ConsumptionReceipt, String> {
    if !path.is_file() {
        return Err(
            "Für diese Session gibt es keinen Verlauf der Claude-Kommandozeile.".to_string(),
        );
    }
    receipt::build(path).map_err(|error: std::io::Error| format!("Verlauf nicht lesbar: {error}"))
}

/// Sucht das Transkript einer Session: die erste `.jsonl` unter den Fundstellen der Kommandozeile.
pub fn transcript_of(session_id: &str) -> Option<PathBuf> {
    locate::transcript_paths(session_id)
        .into_iter()
        .find(|path: &PathBuf| {
            path.extension()
                .is_some_and(|extension: &std::ffi::OsStr| extension == TRANSCRIPT_EXTENSION)
                && path.is_file()
        })
}

/// Größe und Änderungszeit der Datei.
pub fn transcript_meta(path: &Path) -> std::io::Result<TranscriptMeta> {
    let metadata = fs::metadata(path)?;
    let modified = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_millis() as f64);
    Ok(TranscriptMeta {
        bytes: metadata.len(),
        modified,
    })
}

/// Liest den Verlauf und rechnet Beleg und Kennzahlen-Zeile. Der Beleg enthält noch keine Läufe des
/// Verwalters. Greift nicht auf die Datenbank zu: der Verlauf kann groß sein und die Verbindung
/// soll dabei frei bleiben.
pub fn summarize(path: &Path, stage: &str) -> Result<(ConsumptionReceipt, SummaryRow), String> {
    let meta = transcript_meta(path).map_err(|error| format!("Verlauf nicht lesbar: {error}"))?;
    let (mut receipt, parts) = receipt::build_with_parts(path)
        .map_err(|error: std::io::Error| format!("Verlauf nicht lesbar: {error}"))?;
    receipt.stage = stage.to_owned();
    let row = summary_of(&receipt, stage, meta, parts);
    Ok((receipt, row))
}

/// Beleg einer Session samt Vergleich mit der Gruppe. Schreibt dabei die Kennzahlen-Zeile der
/// Session neu.
pub fn receipt_for_session(
    database: &Database,
    session_id: &str,
) -> Result<ConsumptionReceipt, String> {
    let path = transcript_of(session_id)
        .ok_or_else(|| format!("Kein Transkript für Session {session_id} gefunden"))?;
    let stage = database
        .with(|connection| rows::stage_of_session(connection, session_id))
        .map_err(|error| error.to_string())?
        .unwrap_or_else(|| STAGE_SESSION.to_owned());
    let (receipt, row) = summarize(&path, &stage)?;
    finish_session_receipt(database, session_id, receipt, row)
}

/// Beleg einer Session aus dem Zwischenspeicher; Kennzahlen und Kassenbuch werden bei jedem Abruf
/// frisch angefügt, der Verlauf selbst nur bei geänderter Größe oder Änderungszeit neu gerechnet.
pub fn receipt_for_session_cached(
    database: &Database,
    session_id: &str,
    cache: &cache::ConsumptionCache,
) -> Result<ConsumptionReceipt, String> {
    let path = transcript_of(session_id)
        .ok_or_else(|| format!("Kein Transkript für Session {session_id} gefunden"))?;
    let (receipt, row) = analysis_cached(database, session_id, &path, cache)?;
    finish_session_receipt(database, session_id, receipt, row)
}

/// Beleg und Kennzahlen-Zeile aus dem Zwischenspeicher, ohne etwas in die Datenbank zu schreiben.
/// Die Datenbank wird nur kurz für die Stufe gelesen, nie während der Rechnung.
pub fn analysis_cached(
    database: &Database,
    session_id: &str,
    path: &Path,
    cache: &cache::ConsumptionCache,
) -> Result<(ConsumptionReceipt, SummaryRow), String> {
    let stage = database
        .with(|connection| rows::stage_of_session(connection, session_id))
        .map_err(|error| error.to_string())?
        .unwrap_or_else(|| STAGE_SESSION.to_owned());
    cache.get_or_compute(session_id, path, || summarize(path, &stage))
}

/// Kosten aller Aufrufe der Session mit Zeitstempel ab `since_ms`, aus demselben
/// zwischengespeicherten Durchlauf wie der Beleg.
pub fn usd_since(
    database: &Database,
    session_id: &str,
    cache: &cache::ConsumptionCache,
    since_ms: f64,
) -> Result<f64, String> {
    let path = transcript_of(session_id)
        .ok_or_else(|| format!("Kein Transkript für Session {session_id} gefunden"))?;
    let (_, row) = analysis_cached(database, session_id, &path, cache)?;
    Ok(row.usd_since(since_ms))
}

fn finish_session_receipt(
    database: &Database,
    session_id: &str,
    mut receipt: ConsumptionReceipt,
    row: SummaryRow,
) -> Result<ConsumptionReceipt, String> {
    if row.calls > 0 {
        let others = database
            .with(|connection| {
                rows::upsert_summary(connection, &row)?;
                rows::load_summaries_light(connection)
            })
            .map_err(|error| error.to_string())?;
        let values: Vec<(&str, f64)> = compare::RECEIPT_METRICS
            .iter()
            .filter_map(|metric: &&str| {
                compare::metric_value(&row, metric).map(|value: f64| (*metric, value))
            })
            .collect();
        receipt.comparison = compare::comparison_for(
            &others,
            &row.stage,
            row.family(),
            row.first_call_at,
            &values,
        );
    }
    receipt::add_own_runs_of_session(database, &mut receipt, session_id)?;
    Ok(receipt)
}
