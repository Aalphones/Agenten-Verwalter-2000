//! Typen, die eine Session über die Tauri-Grenze beschreiben.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agents::event::{ChatEntry, Effort, Mode, ModelId};
use crate::prompt_cache::model::PromptCache;
use crate::runs::model::{RunProgress, RunStatus};
pub use crate::sessions::target::CloudChoice;
use crate::settings::model::OperatingMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SessionStatus {
    Starting,
    Running,
    Waiting,
    Paused,
    Completed,
    Cancelled,
    Error,
    /// Angelegt, Agent nie gestartet (neue Session in einem Vorhaben).
    New,
}

pub(crate) const CLOUD_ACTIVITY_PREFIX: &str = "verwalter-cloud-status ";
/// Zeilen des Cloud-Protokolls; `CloudActivityLine.tsx` filtert danach, `verwalter.log` hebt sie auf.
pub(crate) const CLOUD_NOTE_PREFIX: &str = "Cloud · ";
/// Meldungstext des Anbieters. Er kann die Anfrage zitieren und fehlt deshalb in `verwalter.log`.
pub(crate) const CLOUD_MESSAGE_PREFIX: &str = "Cloud · Meldung des Anbieters: ";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloudPhase {
    Queued,
    Catalog,
    Waiting,
    Receiving,
    Tool,
    Backoff,
    RateLimit,
    Interrupted,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudActivity {
    pub phase: CloudPhase,
    pub model: String,
    pub provider: String,
    pub started_at: f64,
    pub timeout_seconds: Option<u32>,
    pub attempt: Option<u32>,
    pub max_attempts: u32,
    pub billed_usd: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub id: String,
    pub name: String,
    /// Anzeige-Status: solange ein Subagent nach der abgegebenen Antwort noch arbeitet, `Running`.
    pub status: SessionStatus,
    /// Der Hauptagent hat abgegeben und wartet auf einen laufenden Subagenten; `status` ist dann `Running`.
    pub awaiting_subagent: bool,
    pub model: ModelId,
    pub effort: Effort,
    pub mode: Mode,
    /// Browser-Zugriff gewünscht; wirkt ab dem nächsten Start des Agenten.
    pub chrome: bool,
    /// Modell der Übersetzer-Betriebsart in `operating_mode`; `None` = deren Standardmodell.
    pub agent_model: Option<String>,
    /// Betriebsart dieser Session (ADR 079).
    pub operating_mode: OperatingMode,
    /// Modell in LM Studio für die lokalen Betriebsarten; `None`, solange keins gewählt ist.
    pub local_model: Option<String>,
    pub cloud_choice: Option<CloudChoice>,
    /// Laufender Cloud-Zustand, ausschließlich im Speicher.
    pub cloud_activity: Option<CloudActivity>,
    pub target_locked: bool,
    /// Der Agent hat schon einen Verlauf: die Betriebsart ist damit fest (ADR 079).
    pub has_agent_history: bool,
    pub created_at: f64,
    /// Summe der abgeschlossenen Laufzeiten; ein laufender Abschnitt kommt über `running_since` dazu.
    pub running_ms: f64,
    pub running_since: Option<f64>,
    pub context_used: u32,
    pub context_window: u32,
    /// Zustand des Prompt-Caches (ADR 033); `None` vor der ersten Antwort und außerhalb der Betriebsart Claude.
    pub prompt_cache: Option<PromptCache>,
    /// Modell, auf das Claude nach einer Markierung durch den Sicherheitsfilter ausgewichen ist,
    /// wie die Kommandozeile es meldet; `None` ohne Ausweichen (ADR 033).
    pub fallback_model: Option<String>,
    /// `fallback_model` als bekanntes Modell; `None`, wenn die Kennung dem Verwalter fremd ist.
    pub fallback_model_id: Option<ModelId>,
    pub repository_count: u32,
    pub project_id: String,
    /// Laufende Nummer im Vorhaben, ab 1; angezeigt als `#N`.
    pub number: u32,
    /// Server mit Status `Failed` oder `NeedsAuth`; 0 ohne Liste.
    pub mcp_problems: u32,
    /// Letztes Senden des Users oder Abgeben des Agenten (Rückfrage, fertig, Fehler); beim Anlegen `created_at`.
    pub last_activity_at: f64,
    /// Seit dem letzten Blick des Users hat der Agent abgegeben.
    pub unread: bool,
    /// Einstiegszeilen der letzten Antwort in Antwort-Reihenfolge (ADR 027, ADR 040); leer ohne oder nach einer neueren Nutzernachricht.
    pub handoff_lines: Vec<HandoffLine>,
    /// Stand der Automatik unter der letzten Antwort (ADR 040); nur im Speicher, `None` ohne.
    pub auto_handoff: Option<AutoHandoff>,
    /// Zeitpunkt in ms, zu dem der Verwalter die Session nach einem Limit-Stopp selbst weiterschickt (ADR 063); nur im Speicher, `None` ohne Warten.
    pub limit_resume_at: Option<f64>,
    /// Die Reset-Zeit ist erreicht, die Speicherbremse hält das Weiterschicken (ADR 100); nur im Speicher.
    pub limit_resume_held: bool,
    /// Antwort abgegeben, ein Hintergrund-Befehl ohne lokale Adresse läuft noch (ADR 032); `status` bleibt `Completed`.
    pub awaited_script: Option<AwaitedScript>,
    /// Der älteste laufende Vordergrund-Befehl des Hauptagenten; nur im Speicher, `None` ohne.
    pub running_command: Option<RunStatus>,
    /// Zeitpunkt in ms seit Epoche, seit dem der Agent denkt und noch nichts anderes tut; nur im Speicher, `None` ohne Denken.
    pub thinking_since: Option<f64>,
    /// Umsetzung, deren Station diese Session ist (ADR 048); die Sidebar zeigt sie nicht als Zeile.
    pub station_of: Option<String>,
    /// Umsetzung, zu der diese Session eine Rückfrage ist (ADR 048).
    pub inquiry_of: Option<String>,
}

/// Art einer Einstiegszeile (ADR 040).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum HandoffKind {
    /// „Weiter: …“ — nächste Session im selben Vorhaben.
    Session,
    /// „Neues Vorhaben … : …“ — Auftrag für ein neues Vorhaben.
    Project,
}

/// Eine Einstiegszeile am Ende einer Antwort (ADR 027, ADR 040).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HandoffLine {
    pub kind: HandoffKind,
    /// Die bereinigte Zeile, wie sie gesendet bzw. als Auftrag übernommen wird.
    pub text: String,
    /// `Modell <name>` aus der Zeile; `None` ohne Angabe.
    pub model: Option<ModelId>,
}

/// Warum eine Einstiegszeile nicht automatisch gesendet wird (ADR 040).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum HandoffHalt {
    Red,
    Question,
    Merge,
    SeveralLines,
    PendingSession,
    ChainLimit,
    Cancelled,
}

/// Stand der Automatik unter der letzten Antwort; nur im Speicher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AutoHandoff {
    /// Startet zum Zeitpunkt `starts_at` (Millisekunden seit Epoche) auf `model` (`None` = übernommen).
    #[serde(rename_all = "camelCase")]
    Countdown {
        starts_at: f64,
        model: Option<ModelId>,
    },
    /// Der Countdown ist abgelaufen, die Speicherbremse hält den Start (ADR 100); startet auf
    /// `model`, sobald wieder Platz ist.
    #[serde(rename_all = "camelCase")]
    Held { model: Option<ModelId> },
    #[serde(rename_all = "camelCase")]
    Halted { reason: HandoffHalt },
    #[serde(rename_all = "camelCase")]
    Failed { message: String },
}

/// Gesendet als `session://handoff-started`, nachdem eine Folgesession automatisch gestartet ist.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HandoffStartedEvent {
    pub from_session_id: String,
    pub to_session_id: String,
}

/// Eine laufende Session, die im selben Schreib-Ordner arbeitet wie eine andere (ADR 037).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SessionOverlap {
    pub session_id: String,
    /// Gemeinsamer Ordner, wie er angezeigt wird (nicht normalisiert).
    pub folder: String,
    pub other_session_id: String,
    pub other_number: u32,
    pub other_name: String,
    pub other_project_name: String,
    /// Weitere Sessions im selben Ordner außer `other_*`.
    pub more: u32,
    /// Schlüssel fürs Ausblenden und für den Satz an den Agenten.
    pub key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AwaitedScript {
    /// Befehl des ältesten laufenden Eintrags.
    pub title: String,
    /// `started_at` des ältesten laufenden Eintrags, ms seit der Epoche.
    pub started_at: f64,
    /// Zahl der laufenden Einträge, ab 1.
    pub count: u32,
    /// Befehlsbeschreibung des ältesten laufenden Eintrags, wenn es eine gibt.
    #[serde(default)]
    pub description: Option<String>,
    /// Schätzung des ältesten laufenden Eintrags, Millisekunden.
    #[serde(default)]
    pub expected_ms: Option<f64>,
    #[serde(default)]
    pub progress: Option<RunProgress>,
    #[serde(default)]
    pub last_line: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatPage {
    pub entries: Vec<ChatEntry>,
    pub has_more: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatEntryEvent {
    pub session_id: String,
    pub entry: ChatEntry,
}
