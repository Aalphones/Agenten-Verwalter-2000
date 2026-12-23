//! Typen des Verbrauchsbelegs, die über die Tauri-Grenze gehen ([ADR 080](../../../docs/decisions/080-verbrauchsbeleg.md)).
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Anteil eines Modells an den Kosten einer Session.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelShare {
    pub model: String,
    pub share: f64,
}

/// Kosten der Session nach Art des Tokens, in Dollar; nur der Hauptverlauf.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Billing {
    pub read: f64,
    pub write: f64,
    pub input: f64,
    pub output: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Compaction {
    pub at_call: u32,
    pub pre_tokens: Option<u32>,
    pub trigger: Option<String>,
}

/// Ein Aufruf, der mehr als `REWRITE_MIN_TOKENS` über den Zuwachs hinaus in den Cache schreibt.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Rewrite {
    pub at_call: u32,
    pub tokens: u32,
    pub usd: f64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CallPoint {
    pub index: u32,
    pub context: u32,
    pub usd: f64,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptItem {
    pub label: String,
    pub detail: String,
    pub calls: u32,
    pub tokens: u32,
    pub at_call: u32,
    pub carried: u32,
    pub usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ThemeSub {
    pub name: String,
    pub usd: f64,
    pub tokens: u32,
    pub calls: u32,
    /// Höchstens 40, nach Kosten absteigend.
    pub items: Vec<ReceiptItem>,
    /// Zahl der Einträge, die über die 40 hinaus fehlen.
    pub more: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub name: String,
    pub usd: f64,
    pub tokens: u32,
    pub subs: Vec<ThemeSub>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptBlock {
    pub theme: String,
    pub sub: String,
    pub label: String,
    pub detail: String,
    pub tokens: u32,
    pub at_call: u32,
    pub carried: u32,
    pub usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RepeatedRead {
    pub path: String,
    pub name: String,
    pub count: u32,
    pub tokens: u32,
    pub usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SubagentReceipt {
    pub agent_type: String,
    pub description: String,
    pub model: String,
    pub calls: u32,
    pub peak_context: u32,
    pub usd: f64,
}

/// Summe der Läufe des Verwalters (Review ordnen, TL;DR, Retro, Nebenfragen) je Zweck und Modell.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OwnRunSum {
    pub purpose: String,
    pub model: String,
    pub runs: u32,
    pub tokens: u32,
    /// `None` bei Läufen ohne Claude-Betrag (Codex, Gemini, LM Studio).
    pub usd: Option<f64>,
}

/// Eine Kennzahl der Session gegen das Übliche ihrer Vergleichsgruppe.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonLine {
    pub metric: String,
    pub median: f64,
    pub p75: f64,
    pub n: u32,
    pub high: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConsumptionReceipt {
    pub session_id: String,
    /// API-Aufrufe: verschiedene `message.id` ohne `<synthetic>`.
    pub calls: u32,
    /// Gesamt inklusive Unteragenten und Läufe des Verwalters.
    pub usd: f64,
    pub usd_estimated: bool,
    pub models: Vec<ModelShare>,
    pub start_context: u32,
    pub peak_context: u32,
    pub base_tokens: u32,
    pub billing: Billing,
    pub thinking_share: f64,
    pub compactions: Vec<Compaction>,
    pub rewrites: Vec<Rewrite>,
    pub curve: Vec<CallPoint>,
    pub themes: Vec<Theme>,
    pub top: Vec<ReceiptBlock>,
    pub repeated: Vec<RepeatedRead>,
    pub subagents: Vec<SubagentReceipt>,
    pub own_runs: Vec<OwnRunSum>,
    pub comparison: Vec<ComparisonLine>,
    /// Stationsstufe oder `Session`.
    pub stage: String,
    /// Millisekunden seit 1970.
    pub first_call_at: f64,
    pub computed_at: f64,
    #[ts(type = "number")]
    pub transcript_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StageSum {
    pub stage: String,
    pub stations: u32,
    pub calls: u32,
    pub usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StationConsumption {
    pub station_id: String,
    pub phase_key: String,
    pub phase_title: String,
    pub stage: String,
    pub session_id: Option<String>,
    pub session_number: Option<u32>,
    /// `done`, `not_started`, `no_transcript` oder `not_claude`.
    pub state: String,
    pub model: Option<String>,
    pub calls: u32,
    pub usd: f64,
    pub start_context: u32,
    pub peak_context: u32,
    pub compactions: u32,
    pub rewrites: u32,
    pub top_theme: Option<String>,
    pub top_theme_share: f64,
    pub vs_stage: Option<f64>,
    pub vs_stage_median_usd: Option<f64>,
    pub vs_stage_n: Option<u32>,
    pub vs_stage_high: bool,
}

/// Filter der Vergleichsansicht. `stage`: `all`, `stations` (alles außer `Session`), `Session` oder
/// eine Stufe.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CompareFilter {
    pub range_days: Option<u32>,
    pub stage: String,
    pub model_family: Option<String>,
}

impl Default for CompareFilter {
    fn default() -> CompareFilter {
        CompareFilter {
            range_days: None,
            stage: "all".to_owned(),
            model_family: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CompareKpis {
    pub usd_sum: f64,
    pub median_usd: f64,
    pub median_usd_per_call: f64,
    pub median_start: f64,
    pub opus_share: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WeekPoint {
    /// Montag der Woche (UTC) als `YYYY-MM-DD`.
    pub week_start: String,
    pub n: u32,
    pub median: f64,
    pub p25: f64,
    pub p75: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MetricSeries {
    pub metric: String,
    pub points: Vec<WeekPoint>,
}

/// Median einer Kennzahl in den 7 Tagen nach der Marke gegen die 7 Tage davor.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Effect {
    pub metric: String,
    pub before_n: u32,
    pub before_median: f64,
    pub after_n: u32,
    pub after_median: f64,
    /// Nachher gegen vorher als Anteil; `None` bei weniger als 3 Sessions je Seite.
    pub delta: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MarkEffect {
    pub id: Option<i64>,
    pub date: String,
    pub label: String,
    /// `auto` oder `hand`.
    pub kind: String,
    pub from_tokens: Option<u32>,
    pub to_tokens: Option<u32>,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SkillSize {
    pub name: String,
    pub loads_since: u32,
    pub now_tokens: Option<u32>,
    pub before_tokens: Option<u32>,
    /// Datum der letzten Marke dieses Skills.
    pub changed: Option<String>,
}

/// Stand des Nachrechnens aller Verläufe.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BackfillState {
    pub running: bool,
    pub done: u32,
    pub total: u32,
    pub last_at: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CompareView {
    pub total_sessions: u32,
    pub sessions: u32,
    pub kpis: CompareKpis,
    pub series: Vec<MetricSeries>,
    pub marks: Vec<MarkEffect>,
    pub skills: Vec<SkillSize>,
    pub backfill: BackfillState,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImplementationConsumption {
    pub implementation_id: String,
    pub usd: f64,
    pub calls: u32,
    pub opus_share: f64,
    pub stations: Vec<StationConsumption>,
    /// Summe über alle Stationen, `items` leer.
    pub themes: Vec<Theme>,
    pub stages: Vec<StageSum>,
    pub own_runs: Vec<OwnRunSum>,
}

#[derive(Debug, Clone)]
pub struct QuotaSample {
    pub at: f64,
    pub source: String,
    pub five_hour: Option<f64>,
    pub seven_day: Option<f64>,
    pub resets_at: Option<i64>,
    pub limited: bool,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct QuotaWindow {
    pub resets_at: i64,
    pub peak_share: f64,
    pub limited: bool,
    pub usd: f64,
    pub usd_per_percent: Option<f64>,
    pub sessions: u32,
    pub foreign_suspect: bool,
}

#[derive(Debug, Clone)]
pub struct ContextProbe {
    pub at: f64,
    pub workspace: String,
    pub label: Option<String>,
    pub total: u32,
    pub categories: Vec<(String, u32)>,
    pub files: Vec<(String, u32)>,
    pub skills: Vec<(String, u32)>,
}

#[derive(Debug, Clone)]
pub struct WhatIfRequest {
    pub base_minus_tokens: Option<u32>,
    pub stage: Option<String>,
    pub model: Option<String>,
    pub range_days: u32,
}

#[derive(Debug, Clone)]
pub struct WhatIfResult {
    pub sessions: u32,
    pub usd: f64,
    pub saving_usd: f64,
    pub saving_share: f64,
    pub method: String,
}

#[derive(Debug, Clone)]
pub struct RuleCost {
    pub key: String,
    pub loads: u32,
    pub tokens_per_load: u32,
    pub usd: f64,
    pub share: f64,
}

#[derive(Debug, Clone)]
pub struct RuleInventory {
    pub costs: Vec<RuleCost>,
    pub unused: Vec<(String, u32)>,
}
