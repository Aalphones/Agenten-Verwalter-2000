//! Nachrechnen: legt für alle Claude-Sessions mit Verlauf die Kennzahlen-Zeile an oder erneuert sie,
//! wenn sich der Verlauf geändert hat ([ADR 080](../../../docs/decisions/080-verbrauchsbeleg.md)).
//! Je Session eine eigene kurze Schreibtransaktion; der Verlauf wird außerhalb der Verbindung gelesen.
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Local, LocalResult, NaiveTime, TimeZone};
use regex::Regex;

use tauri::{AppHandle, Emitter, Manager};

use super::model::BackfillState;
use super::{STAGE_SESSION, summarize, transcript_meta, transcript_of};
use crate::db::Database;
use crate::db::consumption as rows;

const BACKFILL_EVENT: &str = "consumption://backfill";
const THREAD_NAME: &str = "consumption-backfill";
static RESET_TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)resets\s+(\d{1,2})(?::(\d{2}))?\s*(am|pm)").expect("valid regex")
});

static STATE: Mutex<BackfillState> = Mutex::new(BackfillState {
    running: false,
    done: 0,
    total: 0,
    last_at: None,
});

/// Ergebnis eines Durchlaufs.
#[derive(Debug, Clone, Copy)]
pub struct BackfillReport {
    /// Claude-Sessions mit Verlauf auf der Platte.
    pub with_transcript: u32,
    /// Davon neu gerechnet, weil die Zeile fehlte oder der Verlauf sich geändert hat.
    pub recomputed: u32,
    /// Verläufe, die sich nicht lesen ließen oder keinen Aufruf enthalten.
    pub skipped: u32,
}

pub fn current() -> BackfillState {
    STATE.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn update(change: impl FnOnce(&mut BackfillState)) -> BackfillState {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    change(&mut state);
    state.clone()
}

/// Setzt `running`, wenn gerade kein Durchlauf läuft.
fn try_begin() -> bool {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    if state.running {
        return false;
    }
    state.running = true;
    state.done = 0;
    state.total = 0;
    true
}

fn now_millis() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_millis() as f64)
}

/// Rechnet alle Sessions nach, deren Zeile fehlt oder veraltet ist. `step` bekommt nach jeder
/// Session (erledigt, gesamt, Kurz-Kennung); `gesamt` zählt nur die neu zu rechnenden.
pub fn backfill_all(
    database: &Database,
    step: &mut dyn FnMut(u32, u32, &str),
) -> Result<BackfillReport, String> {
    let ids = database
        .with(|connection| rows::claude_session_ids(connection))
        .map_err(|error| error.to_string())?;
    let mut with_transcript = 0_u32;
    let mut pending: Vec<(String, PathBuf)> = Vec::new();
    for id in ids {
        let Some(path) = transcript_of(&id) else {
            continue;
        };
        if let Err(error) = backfill_transcript_hits(database, &path) {
            eprintln!(
                "Kontingentmeldungen aus {} nicht gelesen: {error}",
                path.display()
            );
        }
        with_transcript += 1;
        let Ok(meta) = transcript_meta(&path) else {
            continue;
        };
        let stored = database
            .with(|connection| rows::summary_state(connection, &id))
            .map_err(|error| error.to_string())?;
        if stored != Some(meta) {
            pending.push((id, path));
        }
    }
    let total = u32::try_from(pending.len()).unwrap_or(u32::MAX);
    let mut recomputed = 0_u32;
    let mut skipped = 0_u32;
    for (index, (id, path)) in pending.iter().enumerate() {
        let stage = database
            .with(|connection| rows::stage_of_session(connection, id))
            .map_err(|error| error.to_string())?
            .unwrap_or_else(|| STAGE_SESSION.to_owned());
        match summarize(path, &stage) {
            Ok((_, row)) if row.calls > 0 => {
                database
                    .with(|connection| rows::upsert_summary(connection, &row))
                    .map_err(|error| error.to_string())?;
                recomputed += 1;
            }
            _ => skipped += 1,
        }
        let done = u32::try_from(index + 1).unwrap_or(u32::MAX);
        step(done, total, id.get(..8).unwrap_or(id));
    }
    Ok(BackfillReport {
        with_transcript,
        recomputed,
        skipped,
    })
}

fn backfill_transcript_hits(database: &Database, path: &std::path::Path) -> Result<(), String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        let strings = strings_in(&value);
        let text = strings.join(" ");
        let lower = text.to_lowercase();
        let error_row = value
            .get("isApiErrorMessage")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
            || value.get("error").is_some();
        if !error_row || !lower.contains("hit your") || !lower.contains("limit") {
            continue;
        }
        let Some(captures) = RESET_TIME.captures(&text) else {
            continue;
        };
        let hour: u32 = captures
            .get(1)
            .and_then(|v| v.as_str().parse().ok())
            .unwrap_or(0);
        let minute: u32 = captures
            .get(2)
            .and_then(|v| v.as_str().parse().ok())
            .unwrap_or(0);
        let pm = captures
            .get(3)
            .is_some_and(|v| v.as_str().eq_ignore_ascii_case("pm"));
        if hour == 0 || hour > 12 || minute > 59 {
            continue;
        }
        let hour24 = (hour % 12) + if pm { 12 } else { 0 };
        let observed_at = value
            .get("timestamp")
            .and_then(serde_json::Value::as_str)
            .and_then(|stamp| chrono::DateTime::parse_from_rfc3339(stamp).ok())
            .map_or_else(Local::now, |stamp| stamp.with_timezone(&Local));
        let reset_time = NaiveTime::from_hms_opt(hour24, minute, 0).unwrap_or_default();
        let mut date = observed_at.date_naive();
        if reset_time <= observed_at.time() {
            date = date.succ_opt().unwrap_or(date);
        }
        let local = match Local.from_local_datetime(&date.and_time(reset_time)) {
            LocalResult::Single(value) => value,
            LocalResult::Ambiguous(first, _) => first,
            LocalResult::None => continue,
        };
        let resets_at = local.timestamp();
        let at_ms = observed_at.timestamp_millis() as f64;
        database
            .with(|connection| {
                crate::db::quota::insert_transcript_hit(connection, resets_at, at_ms)
            })
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn strings_in(value: &serde_json::Value) -> Vec<String> {
    match value {
        serde_json::Value::String(text) => vec![text.clone()],
        serde_json::Value::Array(items) => items.iter().flat_map(strings_in).collect(),
        serde_json::Value::Object(items) => items.values().flat_map(strings_in).collect(),
        _ => Vec::new(),
    }
}

fn emit(app: &AppHandle, state: &BackfillState) {
    let _ = app.emit(BACKFILL_EVENT, state);
}

/// Startet das Nachrechnen im Hintergrund und meldet den Stand über `consumption://backfill`.
/// Läuft schon ein Durchlauf, ändert sich nichts. Gibt den Stand nach dem Start zurück.
pub fn start_backfill(app: &AppHandle) -> BackfillState {
    if !try_begin() {
        return current();
    }
    let database: Arc<Database> = Arc::clone(&app.state::<Arc<Database>>());
    let handle = app.clone();
    let spawned = thread::Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || {
            emit(&handle, &current());
            let mut step = |done: u32, total: u32, _id: &str| {
                let state = update(|state: &mut BackfillState| {
                    state.done = done;
                    state.total = total;
                });
                emit(&handle, &state);
            };
            let _ = backfill_all(&database, &mut step);
            let state = update(|state: &mut BackfillState| {
                state.running = false;
                state.last_at = Some(now_millis());
            });
            emit(&handle, &state);
        });
    if spawned.is_err() {
        update(|state: &mut BackfillState| state.running = false);
    }
    current()
}
