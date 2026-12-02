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
    /// `None` bei Läufen ohne Claude-Betrag (Codex, LM Studio).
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
    pub vs_stage_high: bool,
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
