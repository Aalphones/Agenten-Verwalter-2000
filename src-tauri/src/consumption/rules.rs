//! Kosten und ungenutzte Regeldateien aus den Kennzahlen-Zeilen.
use std::collections::{BTreeMap, HashSet};

use super::model::{RuleCost, RuleInventory};
use super::summary::SummaryRow;

pub fn rule_inventory(
    rows: &[SummaryRow],
    roots: &[(String, u32)],
    range_days: u32,
    now: f64,
) -> RuleInventory {
    let cutoff = now - f64::from(range_days) * 86_400_000.0;
    let relevant: Vec<&SummaryRow> = rows
        .iter()
        .filter(|row| row.first_call_at >= cutoff)
        .collect();
    let total_usd: f64 = relevant.iter().map(|row| row.usd).sum();
    let mut totals: BTreeMap<String, (u32, u32, f64)> = BTreeMap::new();
    for row in &relevant {
        if let Ok(files) =
            serde_json::from_str::<BTreeMap<String, (u32, u32, f64)>>(&row.rule_files)
        {
            for (key, (loads, chars, usd)) in files {
                let entry = totals.entry(key).or_default();
                entry.0 = entry.0.saturating_add(loads);
                entry.1 = entry.1.max(chars);
                entry.2 += usd;
            }
        }
    }
    let mut costs: Vec<RuleCost> = totals
        .iter()
        .map(|(key, (loads, chars, usd))| RuleCost {
            key: key.clone(),
            loads: *loads,
            tokens_per_load: *chars / 4,
            usd: *usd,
            share: if total_usd > 0.0 {
                usd / total_usd
            } else {
                0.0
            },
        })
        .collect();
    costs.sort_by(|a, b| b.usd.total_cmp(&a.usd));
    costs.truncate(25);
    let used: HashSet<String> = totals.keys().cloned().collect();
    let mut unused: Vec<(String, u32)> = roots
        .iter()
        .filter(|(key, _)| !used.contains(key))
        .cloned()
        .collect();
    unused.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    unused.truncate(15);
    RuleInventory { costs, unused }
}
