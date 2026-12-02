//! Die Kennzahlen einer Session, die dauerhaft in `consumption_summaries` liegen: nach dem Löschen
//! des Verlaufs bleiben sie, und der Vergleich rechnet nur noch mit ihnen.
use std::collections::BTreeMap;

use super::classify::{SUB_SKILL_PREFIX, THEME_RULES};
use super::model::ConsumptionReceipt;
use super::transcript::{Block, Parsed};

const SKILL_FILE_LABEL: &str = "SKILL.md";
const INSTRUCTIONS_SUB: &str = "Anweisungen";
const INSTRUCTIONS_PREFIX: &str = "Anweisungen:";
const MODEL_PREFIX: &str = "claude-";
const EMPTY_OBJECT: &str = "{}";

/// Größe und Änderungszeit des Verlaufs: Ändert sich eines davon, rechnet das Nachrechnen neu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TranscriptMeta {
    pub bytes: u64,
    /// Millisekunden seit 1970.
    pub modified: f64,
}

/// Je geladenem Skill die Zeitpunkte der Ladung (Millisekunden seit 1970) und die Zeichenzahl des Blocks.
pub type SkillLoads = BTreeMap<String, Vec<(f64, u32)>>;
/// Zeichen der Grundlast-Teile; Anweisungen je Datei als `Anweisungen:<Dateiname>`.
pub type BaseParts = BTreeMap<String, u32>;

/// Rohwerte aus den Blöcken eines Verlaufs, die der Beleg selbst nicht trägt.
#[derive(Debug, Default)]
pub struct SummaryParts {
    pub skills: SkillLoads,
    pub base_parts: BaseParts,
    pub usd_buckets: BTreeMap<String, f64>,
    pub rule_files: BTreeMap<String, (u32, u32, f64)>,
    pub call_costs: Vec<CallCost>,
}

/// Kosten eines Aufrufs der Hauptsession mit seinem Zeitpunkt (Millisekunden seit 1970).
#[derive(Debug, Clone, Copy)]
pub struct CallCost {
    pub at: f64,
    pub usd: f64,
}

#[derive(Debug, Clone)]
pub struct SummaryRow {
    pub session_id: String,
    pub computed_at: f64,
    pub transcript: TranscriptMeta,
    pub first_call_at: f64,
    pub stage: String,
    /// Hauptmodell ohne Vorsatz `claude-`.
    pub model: String,
    pub calls: u32,
    pub usd: f64,
    pub start_context: u32,
    pub peak_context: u32,
    pub base_tokens: u32,
    pub compactions: u32,
    pub rewrites: u32,
    /// Kosten je Thema in Dollar.
    pub themes: BTreeMap<String, f64>,
    pub skills: SkillLoads,
    pub base_parts: BaseParts,
    /// Phase 9: Kosten je Eimer, als JSON-Objekt.
    pub usd_buckets: String,
    /// Phase 9: Kosten je Regeldatei, als JSON-Objekt.
    pub rule_files: String,
    /// Nur im Zwischenspeicher, nicht in der Datenbank: Kosten je Aufruf für `usd_since`.
    pub call_costs: Vec<CallCost>,
}

impl SummaryRow {
    /// Summe der Kosten aller Aufrufe der Hauptsession ab `since_ms` (einschließlich).
    pub fn usd_since(&self, since_ms: f64) -> f64 {
        self.call_costs
            .iter()
            .filter(|call: &&CallCost| call.at >= since_ms)
            .map(|call: &CallCost| call.usd)
            .sum()
    }

    /// Modellfamilie: der Teil vor dem ersten `-` nach `claude-`.
    pub fn family(&self) -> &str {
        model_family(&self.model)
    }

    pub fn is_station(&self) -> bool {
        self.stage != super::STAGE_SESSION
    }
}

/// `claude-opus-4-7` und `opus-4-7` sind beide `opus`.
pub fn model_family(model: &str) -> &str {
    let name = model.strip_prefix(MODEL_PREFIX).unwrap_or(model);
    name.split('-').next().unwrap_or(name)
}

pub fn empty_object() -> String {
    EMPTY_OBJECT.to_owned()
}

/// Sammelt Skill-Ladungen und Grundlast-Teile aus den Blöcken eines gelesenen Verlaufs.
pub fn parts_of(parsed: &Parsed) -> SummaryParts {
    let mut parts = SummaryParts::default();
    for block in &parsed.blocks {
        if block.theme == THEME_RULES
            && block.label == SKILL_FILE_LABEL
            && let Some(name) = block.sub.strip_prefix(SUB_SKILL_PREFIX)
        {
            let at = parsed
                .calls
                .get(block.at_call.min(parsed.calls.len().saturating_sub(1)))
                .map_or(0.0, |call| call.at);
            parts
                .skills
                .entry(name.to_owned())
                .or_default()
                .push((at, chars_u32(block)));
        }
        if block.is_base {
            let key = if block.sub == INSTRUCTIONS_SUB {
                format!("{INSTRUCTIONS_PREFIX}{}", block.label)
            } else {
                block.sub.clone()
            };
            let sum = parts.base_parts.entry(key).or_insert(0);
            *sum = sum.saturating_add(chars_u32(block));
        }
    }
    parts
}

fn chars_u32(block: &Block) -> u32 {
    u32::try_from(block.chars).unwrap_or(u32::MAX)
}

/// Die Zeile aus dem Beleg. Der Beleg darf noch keine Läufe des Verwalters enthalten: die wachsen
/// später und gehören nicht zum Verlauf.
pub fn summary_of(
    receipt: &ConsumptionReceipt,
    stage: &str,
    transcript: TranscriptMeta,
    parts: SummaryParts,
) -> SummaryRow {
    let mut themes: BTreeMap<String, f64> = BTreeMap::new();
    for theme in &receipt.themes {
        if theme.usd > 0.0 {
            *themes.entry(theme.name.clone()).or_insert(0.0) += theme.usd;
        }
    }
    SummaryRow {
        session_id: receipt.session_id.clone(),
        computed_at: receipt.computed_at,
        transcript,
        first_call_at: receipt.first_call_at,
        stage: stage.to_owned(),
        model: receipt
            .models
            .first()
            .map(|share| {
                share
                    .model
                    .strip_prefix(MODEL_PREFIX)
                    .unwrap_or(&share.model)
                    .to_owned()
            })
            .unwrap_or_default(),
        calls: receipt.calls,
        usd: receipt.usd,
        start_context: receipt.start_context,
        peak_context: receipt.peak_context,
        base_tokens: receipt.base_tokens,
        compactions: u32::try_from(receipt.compactions.len()).unwrap_or(u32::MAX),
        rewrites: u32::try_from(receipt.rewrites.len()).unwrap_or(u32::MAX),
        themes,
        skills: parts.skills,
        base_parts: parts.base_parts,
        usd_buckets: serde_json::to_string(&parts.usd_buckets).unwrap_or_else(|_| empty_object()),
        rule_files: serde_json::to_string(&parts.rule_files).unwrap_or_else(|_| empty_object()),
        call_costs: parts.call_costs,
    }
}
