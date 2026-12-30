//! Typen einer Umsetzung über die Tauri-Grenze und die Eingaben der Werkzeuge (ADR 048).
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agents::event::{Attachment, Effort, ModelId, Question, QuestionKind};
use crate::db::enum_from_text;
use crate::sessions::model::SessionSummary;
use crate::sessions::target::{CloudChoice, SessionTarget};
use crate::settings::model::OperatingMode;

pub const MAX_NAME_CHARS: usize = 80;
pub const MAX_SOURCE_CHARS: usize = 300;
pub const MAX_KEY_CHARS: usize = 12;
pub const MAX_TITLE_CHARS: usize = 80;
pub const MAX_DESCRIPTION_CHARS: usize = 500;
pub const MAX_STAGE_CHARS: usize = 40;
pub const MAX_SKILL_CHARS: usize = 40;
pub const MAX_BRIEF_CHARS: usize = 1000;
pub const MAX_VARS: usize = 20;
pub const MAX_VAR_KEY_CHARS: usize = 32;
pub const MAX_VAR_VALUE_CHARS: usize = 200;
pub const MAX_CANCEL_REASON_CHARS: usize = 300;
/// Für die Kennungen von Codex und LM Studio; die Claude-Namen sind eine feste Liste.
pub const MAX_MODEL_CHARS: usize = 200;

/// Eine neue Rückfrage: die Session und der Lagebericht, der als ungesendeter Anhang an ihr hängt.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InquiryCreated {
    pub session: SessionSummary,
    pub attachment: Attachment,
}

/// Zustand einer Station, abgeleitet aus ihrer Session; nie gespeichert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StationState {
    Pending,
    Ready,
    Countdown,
    /// Nach dem Countdown gehalten, weil die Speicherzusage über der Schwelle der Speicherbremse
    /// liegt; startet von selbst, sobald wieder Platz ist (ADR 100). Ohne Session.
    WaitsForMemory,
    /// Nach dem Countdown gehalten, weil schon so viele Stationen arbeiten, wie die Obergrenze
    /// erlaubt; startet von selbst, sobald ein Platz frei wird (ADR 100). Ohne Session.
    WaitsForSlot,
    Starting,
    Running,
    /// Antwort abgegeben, ein Hintergrund-Befehl (etwa der Testlauf) läuft noch; der Agent setzt
    /// fort, sobald er endet. Auch bei vorgemerkter Fertigmeldung, solange das Gate läuft
    /// (ADR 102). Der Benutzer muss nichts tun.
    WaitsForScript,
    /// Vom Kontingent-Limit gestoppt; läuft zur Reset-Zeit von selbst weiter (ADR 063).
    WaitsForLimit,
    Asking,
    WaitsForYou,
    Done,
    Error,
}

impl StationState {
    /// Rang für `ImplementationView::urgency`; höher ist dringender.
    pub fn urgency_rank(self) -> u8 {
        match self {
            StationState::Asking => 7,
            StationState::WaitsForYou => 6,
            StationState::Error => 5,
            StationState::Countdown => 4,
            StationState::Running
            | StationState::WaitsForScript
            | StationState::WaitsForLimit
            | StationState::WaitsForMemory
            | StationState::WaitsForSlot
            | StationState::Starting => 3,
            StationState::Ready => 2,
            StationState::Pending => 1,
            StationState::Done => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PhaseMark {
    New,
    Moved,
}

/// Älteste offene Rückfrage oder Rechte-Abfrage einer Session, so wie der Chat sie zeigt.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OpenQuestion {
    pub seq: u32,
    pub request_id: String,
    pub question_kind: QuestionKind,
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StationTier {
    Mechanisch,
    Standard,
    Heikel,
}

impl StationTier {
    pub const ALL: [Self; 3] = [Self::Mechanisch, Self::Standard, Self::Heikel];

    pub fn claude_model(self) -> ModelId {
        match self {
            Self::Mechanisch | Self::Standard => ModelId::Sonnet,
            Self::Heikel => ModelId::Opus,
        }
    }

    pub fn codex_family(self) -> &'static str {
        match self {
            Self::Mechanisch => "luna",
            Self::Standard => "sol",
            Self::Heikel => "astra",
        }
    }

    /// Modellfamilie und Denkaufwand, die Gemini für die Stufe nimmt (vom Benutzer freigegeben,
    /// ADR 103). Der Denkaufwand gilt nur für Stationen ohne eigene Angabe.
    pub fn gemini_recommendation(self) -> (&'static str, Effort) {
        match self {
            Self::Mechanisch => ("helium", Effort::Low),
            Self::Standard => ("helium", Effort::Medium),
            Self::Heikel => ("helium", Effort::High),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mechanisch => "mechanisch",
            Self::Standard => "standard",
            Self::Heikel => "heikel",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StationView {
    pub id: String,
    pub position: u32,
    pub stage: String,
    pub tier: Option<StationTier>,
    pub recommended_model: Option<ModelId>,
    /// Denkaufwand der Stufe unter Gemini (ADR 103); gilt nur ohne eigene Angabe.
    pub recommended_gemini_effort: Option<Effort>,
    /// Geplante Betriebsart; `None`: die Station erbt sie beim Start (ADR 079).
    pub operating_mode: Option<OperatingMode>,
    /// Geplantes Claude-Modell.
    pub model: Option<ModelId>,
    /// Geplantes Modell einer Übersetzer-Betriebsart; gilt nur für die eigene `operating_mode`.
    pub agent_model: Option<String>,
    pub local_model: Option<String>,
    pub cloud_choice: Option<CloudChoice>,
    pub effort: Option<Effort>,
    pub by_user: bool,
    pub skill: Option<String>,
    pub brief: String,
    pub session_id: Option<String>,
    pub session_number: Option<u32>,
    pub state: StationState,
    /// Ende des Countdowns, ms seit der Epoche.
    #[ts(type = "number | null")]
    pub starts_at: Option<f64>,
    #[ts(type = "number | null")]
    pub started_at: Option<f64>,
    #[ts(type = "number | null")]
    pub completed_at: Option<f64>,
    /// Die Fertigmeldung ist vorgemerkt, das Gate läuft noch (ADR 102).
    pub completion_queued: bool,
    pub result: Option<String>,
    /// Zeitpunkt des automatischen Weiterschickens, ms seit der Epoche; nur bei `WaitsForLimit`.
    #[ts(type = "number | null")]
    pub resumes_at: Option<f64>,
    /// Die Reset-Zeit ist erreicht, die Speicherbremse hält das Weiterschicken (ADR 100); nur bei
    /// `WaitsForLimit`.
    pub resume_held: bool,
    /// Älteste offene Anfrage der Session; nur bei `Asking`.
    pub open_question: Option<OpenQuestion>,
    /// Laufzeit der Session in ms (abgeschlossene Abschnitte + laufender).
    #[ts(type = "number")]
    pub running_ms: f64,
}

impl StationView {
    pub fn plan(&self) -> StationPlan {
        // Eine begonnene Station kann ihre Cloud-Wahl noch mit Claude Code führen; eine Folgestation
        // mit derselben Wahl läuft in Autark (ADR 108).
        let operating_mode = if self.cloud_choice.is_some() {
            Some(OperatingMode::Standalone)
        } else {
            self.operating_mode
        };
        StationPlan {
            operating_mode,
            model: self.model.clone(),
            agent_model: self.agent_model.clone(),
            local_model: self.local_model.clone(),
            cloud_choice: self.cloud_choice.clone(),
            effort: self.effort,
        }
    }
}

/// Womit eine Station laufen soll (ADR 057, ADR 079). Jedes `None` heißt: die frische Session
/// behält den geerbten Wert. Die Werkzeuge des Agenten füllen von den drei Modellen nur das der
/// Betriebsart.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StationPlan {
    pub operating_mode: Option<OperatingMode>,
    pub model: Option<ModelId>,
    pub agent_model: Option<String>,
    pub local_model: Option<String>,
    pub cloud_choice: Option<CloudChoice>,
    pub effort: Option<Effort>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PhaseView {
    pub id: String,
    pub key: String,
    pub title: String,
    pub description: String,
    pub wave: Option<u32>,
    pub mark: Option<PhaseMark>,
    /// Werte für die Stations-Skripte; gelten vor denen der Umsetzung.
    pub vars: BTreeMap<String, String>,
    /// Claude-Modell der Fix-Runde dieser Phase; ohne Angabe gilt das Modell der Umsetzung.
    pub fix_model: Option<ModelId>,
    /// Claude-Modell des erneuten Reviews nach einer Fix-Runde; ohne Angabe das der meldenden Station.
    pub followup_review_model: Option<ModelId>,
    pub stations: Vec<StationView>,
}

/// Schlüssel der Phasen, die eine Plan-Änderung hinzufügt, vorzieht oder streicht, und der
/// begonnenen Phasen, deren noch nicht gestartete Stationen sie ändert.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChangeSummary {
    pub added: Vec<String>,
    pub moved: Vec<String>,
    pub removed: Vec<String>,
    /// Begonnene Phasen, deren noch nicht gestartete Stationen sich ändern (ADR 059).
    // `default`: gespeicherte Zusammenfassungen ohne das Feld; ohne läse `change_view` sie leer.
    #[serde(default)]
    pub changed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChangeView {
    pub id: String,
    #[ts(type = "number")]
    pub at: f64,
    pub session_id: String,
    pub session_number: u32,
    pub summary: ChangeSummary,
    /// Station, nach der die Marke auf der Linie steht; `None` = ganz oben.
    pub after_station_id: Option<String>,
    pub stations_before: u32,
    pub stations_after: u32,
}

/// Anfrage eines Agenten, die Umsetzung abzubrechen und bei `delete` danach zu löschen (ADR 060);
/// wirkt erst, wenn der Benutzer sie bestätigt.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PendingCancel {
    pub session_id: String,
    pub session_number: u32,
    #[ts(type = "number")]
    pub at: f64,
    pub reason: String,
    pub delete: bool,
}

/// Startprompt und Bericht einer Station, die die Karte erst beim Aufklappen holt (ADR 096).
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StationDetail {
    /// Die an die Session gesendete erste Nachricht, oder bei `prompt_is_preview` die Vorschau.
    pub prompt: String,
    /// Die Station hat noch keine gespeicherte erste Nachricht; `prompt` zeigt nur die festen Teile.
    pub prompt_is_preview: bool,
    /// Der volle Stationskommentar; `None` bei Stationen ohne gemeldeten Bericht.
    pub bericht: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImplementationView {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub source: String,
    #[ts(type = "number")]
    pub created_at: f64,
    #[ts(type = "number | null")]
    pub finished_at: Option<f64>,
    pub auto_start: bool,
    pub stop_after_current: bool,
    /// Werte für die Stations-Skripte des Projekts, z. B. `task`.
    pub vars: BTreeMap<String, String>,
    pub phases: Vec<PhaseView>,
    pub changes: Vec<ChangeView>,
    /// Abgebrochen (ADR 060); dann ist auch `finished_at` gesetzt.
    #[ts(type = "number | null")]
    pub cancelled_at: Option<f64>,
    /// Offene Anfrage eines Agenten; solange sie liegt, startet keine Station.
    pub pending_cancel: Option<PendingCancel>,
    pub stations_done: u32,
    pub stations_total: u32,
    /// Phase der ersten nicht fertigen Station (1-basiert in Plan-Reihenfolge); `phases.len()`,
    /// wenn alles fertig ist.
    pub current_phase: u32,
    /// Dringendster Zustand über alle Stationen (`StationState::urgency_rank`).
    pub urgency: StationState,
    #[ts(type = "number")]
    pub last_activity_at: f64,
    pub unread: bool,
}

/// Gesendet als `implementation://changed`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImplementationChangedEvent {
    pub implementation: ImplementationView,
}

/// Gesendet als `implementation://removed`, nachdem die Umsetzung gelöscht ist (ADR 060).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImplementationRemovedEvent {
    pub id: String,
}

/// Eine Phase, wie der Agent sie übergibt. Fehlende Texte werden leer gelesen, damit `validate`
/// das Feld beim Namen nennt statt eines allgemeinen Fehlers beim Lesen.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PhaseInput {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub wave: Option<u32>,
    #[serde(default)]
    pub stations: Vec<StationInput>,
    /// Werte für die Stations-Skripte des Projekts; als Text gelesen, damit `check_vars` einen
    /// Wert, der kein String ist, beim Namen nennt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "{ [key: string]: string }")]
    pub vars: Option<serde_json::Map<String, serde_json::Value>>,
    /// Claude-Modell der Fix-Runde dieser Phase; als Text gelesen, damit `validate` einen
    /// unbekannten Namen beim Feld nennt.
    #[serde(default, rename = "fix_model", skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "'fable' | 'opusplan' | 'opus' | 'sonnet' | 'haiku'")]
    pub fix_model: Option<String>,
    /// Claude-Modell des erneuten Reviews nach einer Fix-Runde; als Text wie `fix_model`.
    #[serde(
        default,
        rename = "followup_review_model",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional, type = "'fable' | 'opusplan' | 'opus' | 'sonnet' | 'haiku'")]
    pub followup_review_model: Option<String>,
}

impl PhaseInput {
    /// Nur nach `validate` aufrufen: dann ist ein gesetzter Name bekannt.
    pub fn fix_model_id(&self) -> Option<ModelId> {
        self.fix_model.as_deref().and_then(ModelId::family)
    }

    /// Nur nach `validate` aufrufen: dann ist ein gesetzter Name bekannt.
    pub fn followup_review_model_id(&self) -> Option<ModelId> {
        self.followup_review_model
            .as_deref()
            .and_then(ModelId::family)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StationInput {
    #[serde(default)]
    pub stage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, as = "Option<StationTier>")]
    pub tier: Option<String>,
    /// Wie `model` als Text. Heißt in den Werkzeugen wie `fix_needed` mit Unterstrich.
    #[serde(
        default,
        rename = "operating_mode",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(
        optional,
        type = "'claude' | 'codex' | 'gemini' | 'claudeCodeLocal' | 'standalone'"
    )]
    pub operating_mode: Option<String>,
    /// Modell in der Betriebsart der Station: ohne `operating_mode` und bei `claude` ein
    /// Claude-Name, sonst die Kennung von Codex, Gemini oder LM Studio. Als Text, damit `validate` einen
    /// unbekannten Namen mit seinem Feld meldet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "string")]
    pub model: Option<String>,
    /// Anbieter und Modell für Autark in der Cloud.
    #[serde(
        default,
        rename = "cloudChoice",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub cloud_choice: Option<CloudChoice>,
    /// Wie `model` als Text, damit `validate` ein unbekanntes Wort mit seinem Feld meldet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "'low' | 'medium' | 'high' | 'xhigh' | 'max'")]
    pub effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "'agent' | 'you'")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub skill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub brief: Option<String>,
}

const BY_AGENT: &str = "agent";
const BY_USER: &str = "you";

impl StationInput {
    /// Nur nach `validate` aufrufen: dann ist eine gesetzte Stufe bekannt.
    pub fn tier_id(&self) -> Option<StationTier> {
        self.tier
            .as_deref()
            .and_then(|tier| enum_from_text(tier).ok())
    }

    /// Nur nach `validate` aufrufen: dann ist ein gesetzter Name bekannt.
    pub fn operating_mode(&self) -> Option<OperatingMode> {
        if self.cloud_choice.is_some() {
            return Some(OperatingMode::Standalone);
        }
        self.operating_mode
            .as_deref()
            .and_then(|name: &str| enum_from_text::<OperatingMode>(name).ok())
    }

    /// Das Claude-Modell; `None`, wenn `model` für eine andere Betriebsart gilt. Nur nach
    /// `validate` aufrufen: dann ist ein gesetzter Name bekannt.
    pub fn model_id(&self) -> Option<ModelId> {
        if !matches!(self.operating_mode(), None | Some(OperatingMode::Claude)) {
            return None;
        }
        self.model.as_deref().and_then(ModelId::family)
    }

    pub fn agent_model(&self) -> Option<String> {
        self.operating_mode()
            .and_then(OperatingMode::translator)
            .and_then(|_| self.model_text())
    }

    pub fn local_model(&self) -> Option<String> {
        self.operating_mode()
            .filter(|mode: &OperatingMode| mode.is_local())
            .and_then(|_| self.model_text())
    }

    fn model_text(&self) -> Option<String> {
        self.model
            .as_deref()
            .map(|model: &str| model.trim().to_owned())
    }

    /// Nur nach `validate` aufrufen.
    pub fn plan(&self) -> StationPlan {
        StationPlan {
            operating_mode: self.operating_mode(),
            model: self.model_id(),
            agent_model: self.agent_model(),
            local_model: self.local_model(),
            cloud_choice: self.cloud_choice.clone(),
            effort: self.effort_id(),
        }
    }

    /// Nur nach `validate` aufrufen: dann ist ein gesetzter Name bekannt.
    pub fn effort_id(&self) -> Option<Effort> {
        self.effort
            .as_deref()
            .and_then(|name: &str| enum_from_text::<Effort>(name).ok())
    }

    pub fn is_by_user(&self) -> bool {
        self.by.as_deref() == Some(BY_USER)
    }

    /// Ohne führenden „/“, wie die erste Nachricht ihn voranstellt.
    pub fn skill_name(&self) -> Option<String> {
        self.skill
            .as_deref()
            .map(|skill: &str| skill.trim().trim_start_matches('/').to_owned())
            .filter(|skill: &String| !skill.is_empty())
    }
}

/// Was die Prüfung der Stationen vom Rechner wissen muss — als Werte, damit `validate` ohne
/// laufende App auskommt.
#[derive(Debug, Clone, Default)]
pub struct StationCheckContext {
    pub codex_available: bool,
    /// Kennungen aus der Modellliste von Codex; `None`, wenn sie nicht abrufbar ist — dann gilt
    /// jede nicht leere Kennung.
    pub codex_ids: Option<Vec<String>>,
    pub gemini_available: bool,
    /// Wie `codex_ids`, für die Liste aus `agy models`.
    pub gemini_ids: Option<Vec<String>>,
}

/// Prüft Längen, Eindeutigkeit der Schlüssel, Betriebsart-, Modell- und Bearbeiter-Namen. Der Satz
/// nennt das Feld. Ohne Stationen darf nur eine Phase aus `begun_keys` stehen: dort streicht die
/// leere Liste die noch nicht gestarteten Stationen (ADR 059).
pub fn validate(
    phases: &[PhaseInput],
    begun_keys: &[&str],
    context: &StationCheckContext,
) -> Result<(), String> {
    if phases.is_empty() {
        return Err("phases: mindestens eine Phase".to_owned());
    }
    let mut keys: Vec<&str> = Vec::with_capacity(phases.len());
    for (index, phase) in phases.iter().enumerate() {
        let field = format!("phases[{index}]");
        let key = phase.key.trim();
        check_length(&format!("{field}.key"), key, 1, MAX_KEY_CHARS)?;
        if keys.contains(&key) {
            return Err(format!("{field}.key: Schlüssel „{key}“ kommt doppelt vor"));
        }
        keys.push(key);
        check_length(
            &format!("{field}.title"),
            phase.title.trim(),
            1,
            MAX_TITLE_CHARS,
        )?;
        if let Some(description) = &phase.description {
            check_length(
                &format!("{field}.description"),
                description,
                0,
                MAX_DESCRIPTION_CHARS,
            )?;
        }
        if phase.wave == Some(0) {
            return Err(format!("{field}.wave: mindestens 1"));
        }
        if let Some(vars) = &phase.vars {
            check_vars(&format!("{field}.vars"), vars)?;
        }
        for (name, model) in [
            ("fix_model", &phase.fix_model),
            ("followup_review_model", &phase.followup_review_model),
        ] {
            if let Some(model) = model {
                check_model(
                    &format!("{field}.{name}"),
                    model,
                    Some(OperatingMode::Claude),
                    context,
                )?;
            }
        }
        if phase.stations.is_empty() && !begun_keys.contains(&key) {
            return Err(format!("{field}.stations: mindestens eine Station"));
        }
        for (station_index, station) in phase.stations.iter().enumerate() {
            validate_station(
                &format!("{field}.stations[{station_index}]"),
                station,
                context,
            )?;
        }
    }
    Ok(())
}

fn validate_station(
    field: &str,
    station: &StationInput,
    context: &StationCheckContext,
) -> Result<(), String> {
    check_length(
        &format!("{field}.stage"),
        station.stage.trim(),
        1,
        MAX_STAGE_CHARS,
    )?;
    let explicit_mode = station
        .operating_mode
        .as_deref()
        .map(enum_from_text::<OperatingMode>);
    if let Some(Err(_)) = explicit_mode {
        let name = station.operating_mode.as_deref().unwrap_or_default();
        return Err(format!(
            "{field}.operating_mode: unbekannte Betriebsart „{name}“ (claude, codex, gemini, \
             claudeCodeLocal, standalone)"
        ));
    }
    if let Some(choice) = &station.cloud_choice {
        if station.model.is_some() || station.is_by_user() {
            return Err(format!(
                "{field}.cloudChoice: nur für eine Agenten-Station und ohne zusätzliches Modell zulässig"
            ));
        }
        check_length(
            &format!("{field}.cloudChoice.providerId"),
            choice.provider_id.trim(),
            1,
            MAX_MODEL_CHARS,
        )?;
        check_length(
            &format!("{field}.cloudChoice.modelId"),
            choice.model_id.trim(),
            1,
            MAX_MODEL_CHARS,
        )?;
        let defaults = SessionTarget {
            mode: OperatingMode::Claude,
            cloud: None,
            local_model: None,
        };
        SessionTarget::resolve(
            explicit_mode.and_then(Result::ok),
            None,
            Some(choice.clone()),
            &defaults,
        )
        .map_err(|error| format!("{field}.cloudChoice: {error}"))?;
    }
    let operating_mode: Option<OperatingMode> = station.operating_mode();
    if operating_mode == Some(OperatingMode::Gemini) && !context.gemini_available {
        return Err(format!(
            "{field}.operating_mode: Gemini ist auf diesem Rechner nicht eingerichtet"
        ));
    }
    if operating_mode == Some(OperatingMode::Codex) && !context.codex_available {
        return Err(format!(
            "{field}.operating_mode: Codex ist auf diesem Rechner nicht eingerichtet"
        ));
    }
    if let Some(model) = &station.model {
        check_model(&format!("{field}.model"), model, operating_mode, context)?;
    }
    if let Some(tier) = &station.tier
        && station.tier_id().is_none()
    {
        return Err(format!(
            "{field}.tier: unbekannte Stufe „{tier}“ (mechanisch, standard, heikel)"
        ));
    }
    if let Some(effort) = &station.effort
        && enum_from_text::<Effort>(effort).is_err()
    {
        return Err(format!(
            "{field}.effort: unbekannter Denkaufwand „{effort}“ (low, medium, high, xhigh, max)"
        ));
    }
    if let Some(by) = &station.by
        && by != BY_AGENT
        && by != BY_USER
    {
        return Err(format!(
            "{field}.by: „{BY_AGENT}“ oder „{BY_USER}“, nicht „{by}“"
        ));
    }
    if let Some(skill) = &station.skill {
        check_length(
            &format!("{field}.skill"),
            skill.trim().trim_start_matches('/'),
            1,
            MAX_SKILL_CHARS,
        )?;
    }
    if let Some(brief) = &station.brief {
        check_length(&format!("{field}.brief"), brief, 0, MAX_BRIEF_CHARS)?;
    }
    Ok(())
}

/// Welche Modellnamen gelten, hängt an der Betriebsart; ohne Angabe ist es ein Claude-Name.
fn check_model(
    field: &str,
    model: &str,
    operating_mode: Option<OperatingMode>,
    context: &StationCheckContext,
) -> Result<(), String> {
    match operating_mode {
        None | Some(OperatingMode::Claude) => {
            if ModelId::family(model).is_none() {
                return Err(format!(
                    "{field}: unbekanntes Modell „{model}“ (fable, opusplan, opus, sonnet, haiku)"
                ));
            }
        }
        Some(OperatingMode::Codex) => {
            check_agent_model(field, model, "Codex", context.codex_ids.as_deref())?;
        }
        Some(OperatingMode::Gemini) => {
            check_agent_model(field, model, "Gemini", context.gemini_ids.as_deref())?;
        }
        Some(OperatingMode::ClaudeCodeLocal | OperatingMode::Standalone) => {
            check_length(field, model.trim(), 1, MAX_MODEL_CHARS)?;
        }
    }
    Ok(())
}

/// Eine Kennung aus der Modellliste einer Übersetzer-Betriebsart; `known` ist `None`, wenn die
/// Liste nicht abrufbar ist.
fn check_agent_model(
    field: &str,
    model: &str,
    agent: &str,
    known: Option<&[String]>,
) -> Result<(), String> {
    check_length(field, model.trim(), 1, MAX_MODEL_CHARS)?;
    if let Some(known) = known
        && !known.iter().any(|id: &String| id == model.trim())
    {
        return Err(format!(
            "{field}: unbekanntes {agent}-Modell „{model}“ ({})",
            known.join(", ")
        ));
    }
    Ok(())
}

/// Prüft die Werte für die Stations-Skripte: höchstens `MAX_VARS` Schlüssel der Form
/// `^[a-z][a-z0-9_]{0,31}$`, Werte als Text bis `MAX_VAR_VALUE_CHARS`. Der Satz nennt Feld,
/// Schlüssel und Regel.
pub fn check_vars(
    field: &str,
    vars: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), String> {
    if vars.len() > MAX_VARS {
        return Err(format!(
            "{field}: höchstens {MAX_VARS} Schlüssel, nicht {}",
            vars.len()
        ));
    }
    for (key, value) in vars {
        let mut chars = key.chars();
        let valid_key: bool = chars
            .next()
            .is_some_and(|first: char| first.is_ascii_lowercase())
            && key.chars().count() <= MAX_VAR_KEY_CHARS
            && chars.all(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !valid_key {
            return Err(format!(
                "{field}.{key}: Schlüssel nur a–z, 0–9 und _, mit Buchstaben am Anfang, höchstens \
                 {MAX_VAR_KEY_CHARS} Zeichen"
            ));
        }
        let Some(text) = value.as_str() else {
            return Err(format!("{field}.{key}: der Wert muss ein Text sein"));
        };
        let length: usize = text.chars().count();
        if length > MAX_VAR_VALUE_CHARS {
            return Err(format!(
                "{field}.{key}: Wert höchstens {MAX_VAR_VALUE_CHARS} Zeichen, nicht {length}"
            ));
        }
    }
    Ok(())
}

/// Die geprüften Werte als Karte; nur nach `check_vars` aufrufen. `None` ist die leere Karte.
pub fn vars_of(
    vars: Option<&serde_json::Map<String, serde_json::Value>>,
) -> BTreeMap<String, String> {
    vars.into_iter()
        .flatten()
        .filter_map(|(key, value): (&String, &serde_json::Value)| {
            value
                .as_str()
                .map(|text: &str| (key.clone(), text.to_owned()))
        })
        .collect()
}

pub fn check_length(field: &str, text: &str, min: usize, max: usize) -> Result<(), String> {
    let length = text.chars().count();
    if length < min {
        return Err(format!("{field}: darf nicht leer sein"));
    }
    if length > max {
        return Err(format!("{field}: höchstens {max} Zeichen, nicht {length}"));
    }
    Ok(())
}
