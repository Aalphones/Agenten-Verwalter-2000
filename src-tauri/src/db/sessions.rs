//! Tabelle `sessions`: ein Zeile je Session mit allem, was ein Neustart wiederherstellen muss.
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::agents::event::{Effort, Mode, ModelId};
use crate::db::{enum_from_text, enum_to_text};
use crate::error::CommandError;
use crate::prompt_cache::model::PromptCache;
use crate::sessions::model::SessionStatus;
use crate::sessions::target::CloudChoice;
use crate::settings::model::OperatingMode;

#[derive(Debug, Clone)]
pub struct SessionRow {
    pub id: String,
    pub name: String,
    pub status: SessionStatus,
    pub model: ModelId,
    pub effort: Effort,
    pub mode: Mode,
    pub created_at: f64,
    pub running_ms: f64,
    pub context_used: u32,
    pub context_window: u32,
    /// `system/init` wurde mindestens einmal gesehen — erst dann kennt Claude die Session (`--resume`).
    pub has_agent_history: bool,
    /// Arbeitsordner der Session; `None` bei Sessions von vor Meilenstein 3 (`workspaces\<id>`).
    pub workspace_dir: Option<String>,
    /// Claudes Scratchpad-Ordner aus `system/init`; `None`, solange der Agent der Session nie lief.
    pub scratchpad_dir: Option<String>,
    pub project_id: String,
    /// Laufende Nummer im Vorhaben, ab 1.
    pub number: u32,
    /// TL;DR als JSON; nur gelesen — geschrieben wird es über `db::tldr`, `upsert` lässt es stehen.
    pub tldr: Option<String>,
    pub tldr_at: Option<f64>,
    pub tldr_seq: Option<u32>,
    /// Letztes Senden oder Abgeben des Agenten.
    pub last_activity_at: f64,
    /// Wann der User die Session zuletzt gesehen hat.
    pub seen_at: f64,
    /// Einstiegszeilen der letzten Antwort, durch `\n` getrennt (ADR 027, ADR 040); `None` ohne.
    pub handoff_line: Option<String>,
    /// Browser-Zugriff (Claude in Chrome) beim nächsten Start; ADR 030.
    pub chrome: bool,
    /// Modell der Übersetzer-Betriebsart in `operating_mode`; `None` = deren Standardmodell.
    pub agent_model: Option<String>,
    /// Zustand des Prompt-Caches als JSON gespeichert (ADR 033); unlesbar gilt als nicht vorhanden.
    pub prompt_cache: Option<PromptCache>,
    /// Der Name ist automatisch entstanden und darf vom TL;DR nachgezogen werden; ein von Hand
    /// gesetzter Name steht auf `false`.
    pub name_auto: bool,
    /// Umsetzung, zu der diese Session eine Rückfrage ist (ADR 048); nach dem Anlegen unveränderlich.
    pub inquiry_of: Option<String>,
    /// Scratchpad-Ordner, den die Kommandozeile meldet (ADR 071); nur gelesen — geschrieben wird er
    /// über `set_cli_scratchpad`, `upsert` lässt ihn stehen.
    pub cli_scratchpad_dir: Option<String>,
    /// Betriebsart dieser Session (ADR 079); ein unbekannter Text gilt als `Claude`.
    pub operating_mode: OperatingMode,
    /// Modell in LM Studio für die lokalen Betriebsarten; `None`, solange keins gewählt ist.
    pub local_model: Option<String>,
    pub cloud_choice: Option<CloudChoice>,
    pub target_locked: bool,
}

/// Die Zeile, wie sie in der Datenbank steht; die Enum-Texte werden erst danach umgewandelt,
/// weil ein Fehler dabei kein `rusqlite`-Fehler ist.
struct StoredRow {
    id: String,
    name: String,
    status: String,
    model: String,
    effort: String,
    mode: String,
    created_at: f64,
    running_ms: f64,
    context_used: u32,
    context_window: u32,
    has_agent_history: bool,
    workspace_dir: Option<String>,
    scratchpad_dir: Option<String>,
    project_id: String,
    number: u32,
    tldr: Option<String>,
    tldr_at: Option<f64>,
    tldr_seq: Option<u32>,
    last_activity_at: f64,
    seen_at: f64,
    handoff_line: Option<String>,
    chrome: bool,
    agent_model: Option<String>,
    prompt_cache: Option<String>,
    name_auto: bool,
    inquiry_of: Option<String>,
    cli_scratchpad_dir: Option<String>,
    operating_mode: String,
    local_model: Option<String>,
    cloud_choice: Option<CloudChoice>,
    target_locked: bool,
}

impl StoredRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<StoredRow> {
        Ok(StoredRow {
            id: row.get(0)?,
            name: row.get(1)?,
            status: row.get(2)?,
            model: row.get(3)?,
            effort: row.get(4)?,
            mode: row.get(5)?,
            created_at: row.get(6)?,
            running_ms: row.get(7)?,
            context_used: row.get(8)?,
            context_window: row.get(9)?,
            has_agent_history: row.get(10)?,
            workspace_dir: row.get(11)?,
            scratchpad_dir: row.get(12)?,
            project_id: row.get(13)?,
            number: row.get(14)?,
            tldr: row.get(15)?,
            tldr_at: row.get(16)?,
            tldr_seq: row.get(17)?,
            last_activity_at: row.get(18)?,
            seen_at: row.get(19)?,
            handoff_line: row.get(20)?,
            chrome: row.get(21)?,
            agent_model: row.get(22)?,
            prompt_cache: row.get(23)?,
            name_auto: row.get(24)?,
            inquiry_of: row.get(25)?,
            cli_scratchpad_dir: row.get(26)?,
            operating_mode: row.get(27)?,
            local_model: row.get(28)?,
            cloud_choice: CloudChoice::from_columns(row.get(29)?, row.get(30)?),
            target_locked: row.get(31)?,
        })
    }

    fn into_row(self) -> Result<SessionRow, CommandError> {
        Ok(SessionRow {
            status: enum_from_text(&self.status)?,
            model: enum_from_text(&self.model)?,
            effort: enum_from_text(&self.effort)?,
            mode: enum_from_text(&self.mode)?,
            id: self.id,
            name: self.name,
            created_at: self.created_at,
            running_ms: self.running_ms,
            context_used: self.context_used,
            context_window: self.context_window,
            has_agent_history: self.has_agent_history,
            workspace_dir: self.workspace_dir,
            scratchpad_dir: self.scratchpad_dir,
            project_id: self.project_id,
            number: self.number,
            tldr: self.tldr,
            tldr_at: self.tldr_at,
            tldr_seq: self.tldr_seq,
            last_activity_at: self.last_activity_at,
            seen_at: self.seen_at,
            handoff_line: self.handoff_line,
            chrome: self.chrome,
            agent_model: self.agent_model,
            name_auto: self.name_auto,
            inquiry_of: self.inquiry_of,
            cli_scratchpad_dir: self.cli_scratchpad_dir,
            // Anders als bei Modell und Modus: eine Betriebsart, die diese Version nicht kennt,
            // soll nicht den Start der App verhindern.
            operating_mode: enum_from_text(&self.operating_mode).unwrap_or(OperatingMode::Claude),
            local_model: self.local_model,
            cloud_choice: self.cloud_choice,
            target_locked: self.target_locked,
            prompt_cache: self
                .prompt_cache
                .as_deref()
                .and_then(|json: &str| serde_json::from_str(json).ok()),
        })
    }
}

/// Legt die Zeile an oder aktualisiert sie; `scratchpad_dir` kommt mit dem ersten `init` dazu.
/// `created_at`, `workspace_dir`, `project_id`, `number`, `inquiry_of` und `archived_at` bleiben,
/// wie sie sind: der Arbeitsordner einer Session ändert sich nie, ihr Vorhaben, ihre Nummer und
/// ihre Umsetzung auch nicht. Die TL;DR-Spalten schreibt nur `db::tldr`, `cli_scratchpad_dir` nur
/// `set_cli_scratchpad`.
pub fn upsert(connection: &Connection, row: &SessionRow) -> Result<(), CommandError> {
    let (provider, cloud_model) = CloudChoice::columns(row.cloud_choice.as_ref());
    connection.execute(
        "INSERT INTO sessions (id, name, status, model, effort, mode, created_at, running_ms, \
             context_used, context_window, has_agent_history, workspace_dir, scratchpad_dir, \
             project_id, number, last_activity_at, seen_at, handoff_line, chrome, agent_model, \
             prompt_cache, name_auto, inquiry_of, operating_mode, local_model, \
             cloud_provider_id, cloud_model_id, target_locked) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, \
             ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28) \
         ON CONFLICT(id) DO UPDATE SET \
             name = excluded.name, \
             status = excluded.status, \
             model = excluded.model, \
             effort = excluded.effort, \
             mode = excluded.mode, \
             running_ms = excluded.running_ms, \
             context_used = excluded.context_used, \
             context_window = excluded.context_window, \
             has_agent_history = excluded.has_agent_history, \
             scratchpad_dir = excluded.scratchpad_dir, \
             last_activity_at = excluded.last_activity_at, \
             seen_at = excluded.seen_at, \
             handoff_line = excluded.handoff_line, \
             chrome = excluded.chrome, \
             agent_model = excluded.agent_model, \
             prompt_cache = excluded.prompt_cache, \
             name_auto = excluded.name_auto, \
             operating_mode = excluded.operating_mode, \
             local_model = excluded.local_model, cloud_provider_id = excluded.cloud_provider_id, \
             cloud_model_id = excluded.cloud_model_id, target_locked = excluded.target_locked",
        params![
            row.id,
            row.name,
            enum_to_text(&row.status)?,
            enum_to_text(&row.model)?,
            enum_to_text(&row.effort)?,
            enum_to_text(&row.mode)?,
            row.created_at,
            row.running_ms,
            row.context_used,
            row.context_window,
            row.has_agent_history,
            row.workspace_dir,
            row.scratchpad_dir,
            row.project_id,
            row.number,
            row.last_activity_at,
            row.seen_at,
            row.handoff_line,
            row.chrome,
            row.agent_model,
            row.prompt_cache
                .as_ref()
                .and_then(|cache: &PromptCache| serde_json::to_string(cache).ok()),
            row.name_auto,
            row.inquiry_of,
            enum_to_text(&row.operating_mode)?,
            row.local_model,
            provider,
            cloud_model,
            row.target_locked,
        ],
    )?;
    Ok(())
}

/// Merkt den Scratchpad-Ordner, den die Kommandozeile meldet (ADR 071).
pub fn set_cli_scratchpad(
    connection: &Connection,
    session_id: &str,
    dir: &str,
) -> Result<(), CommandError> {
    connection.execute(
        "UPDATE sessions SET cli_scratchpad_dir = ?2 WHERE id = ?1",
        params![session_id, dir],
    )?;
    Ok(())
}

/// Der zuletzt gemeldete Scratchpad-Ordner der Kommandozeile; `None`, solange keiner gemeldet ist.
pub fn load_cli_scratchpad(
    connection: &Connection,
    session_id: &str,
) -> Result<Option<String>, CommandError> {
    let dir: Option<String> = connection
        .query_row(
            "SELECT cli_scratchpad_dir FROM sessions WHERE id = ?1",
            params![session_id],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    Ok(dir)
}

/// Alle nicht archivierten Sessions, neueste zuerst. `COALESCE` fängt eine Zeile ohne Vorhaben ab:
/// die Session ist dann ihr eigenes Vorhaben, wie die Migration es für alle Altbestände festlegt.
pub fn load_active(connection: &Connection) -> Result<Vec<SessionRow>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT id, name, status, model, effort, mode, created_at, running_ms, \
             context_used, context_window, has_agent_history, workspace_dir, scratchpad_dir, \
             COALESCE(project_id, id), number, tldr, tldr_at, tldr_seq, last_activity_at, seen_at, \
             handoff_line, chrome, agent_model, prompt_cache, name_auto, inquiry_of, \
             cli_scratchpad_dir, operating_mode, local_model, cloud_provider_id, cloud_model_id, target_locked \
         FROM sessions WHERE archived_at IS NULL ORDER BY created_at DESC",
    )?;
    let stored: Vec<StoredRow> = statement
        .query_map([], StoredRow::read)?
        .collect::<rusqlite::Result<_>>()?;
    stored.into_iter().map(StoredRow::into_row).collect()
}

/// Alle Sessions eines Vorhabens, archiviert oder nicht, nach Nummer.
pub fn load_for_project(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<SessionRow>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT id, name, status, model, effort, mode, created_at, running_ms, \
             context_used, context_window, has_agent_history, workspace_dir, scratchpad_dir, \
             project_id, number, tldr, tldr_at, tldr_seq, last_activity_at, seen_at, handoff_line, \
             chrome, agent_model, prompt_cache, name_auto, inquiry_of, cli_scratchpad_dir, \
             operating_mode, local_model, cloud_provider_id, cloud_model_id, target_locked \
         FROM sessions WHERE project_id = ?1 ORDER BY number",
    )?;
    let stored: Vec<StoredRow> = statement
        .query_map(params![project_id], StoredRow::read)?
        .collect::<rusqlite::Result<_>>()?;
    stored.into_iter().map(StoredRow::into_row).collect()
}

/// Wann die Aufzeichnung für die älteste Session der Auswahl begann; `None`, wenn alle ab Anlegen
/// aufgezeichnet sind.
pub fn untracked_before(
    connection: &Connection,
    session_ids: &[String],
) -> Result<Option<f64>, CommandError> {
    let mut statement =
        connection.prepare("SELECT changes_tracked_at FROM sessions WHERE id = ?1")?;
    let mut latest: Option<f64> = None;
    for session_id in session_ids {
        let tracked_at: Option<f64> = statement
            .query_row(params![session_id], |row| row.get(0))
            .optional()?
            .flatten();
        latest = match (latest, tracked_at) {
            (Some(current), Some(candidate)) => Some(current.max(candidate)),
            (current, candidate) => current.or(candidate),
        };
    }
    Ok(latest)
}

/// Was von einer Session außerhalb der Datenbank liegt, so weit die Zeile es nennt.
#[derive(Debug, Clone)]
pub struct SessionPaths {
    pub id: String,
    pub workspace_dir: Option<String>,
    pub cli_scratchpad_dir: Option<String>,
}

/// Liest nur diese Spalten, damit ein unlesbarer Wert anderswo in der Zeile das Löschen nicht
/// verhindert.
pub fn load_session_paths(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<SessionPaths>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT id, workspace_dir, cli_scratchpad_dir FROM sessions \
         WHERE project_id = ?1 ORDER BY number",
    )?;
    let rows = statement
        .query_map(params![project_id], |row| {
            Ok(SessionPaths {
                id: row.get(0)?,
                workspace_dir: row.get(1)?,
                cli_scratchpad_dir: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<SessionPaths>>>()?;
    Ok(rows)
}

/// Ob eine Session eines anderen Vorhabens `workspace_dir` nennt.
pub fn is_workspace_used_elsewhere(
    connection: &Connection,
    project_id: &str,
    workspace_dir: &str,
) -> Result<bool, CommandError> {
    let is_used = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sessions \
         WHERE project_id <> ?1 AND workspace_dir = ?2 COLLATE NOCASE)",
        params![project_id, workspace_dir],
        |row| row.get(0),
    )?;
    Ok(is_used)
}

pub fn delete_for_project(connection: &Connection, project_id: &str) -> Result<(), CommandError> {
    connection.execute(
        "DELETE FROM sessions WHERE project_id = ?1",
        params![project_id],
    )?;
    Ok(())
}

/// Bis zu drei verschiedene Cloud-Modelle dieses Anbieters, nach letzter Aktivität absteigend.
pub fn recent_cloud_models(
    connection: &Connection,
    provider_id: &str,
) -> Result<Vec<String>, CommandError> {
    let mut statement = connection.prepare(
        "SELECT cloud_model_id FROM sessions \
         WHERE cloud_provider_id = ?1 AND cloud_model_id IS NOT NULL \
         GROUP BY cloud_model_id \
         ORDER BY MAX(last_activity_at) DESC, cloud_model_id ASC \
         LIMIT 3",
    )?;
    let models = statement
        .query_map(params![provider_id], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(models)
}

/// Löscht die Zeile samt ihrer Chat-Einträge (`ON DELETE CASCADE`).
pub fn delete(connection: &Connection, id: &str) -> Result<(), CommandError> {
    connection.execute("DELETE FROM sessions WHERE id = ?1", params![id])?;
    Ok(())
}
