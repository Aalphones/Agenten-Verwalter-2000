//! Rechnet Einsparungen gegen gespeicherte Kennzahlen.
use super::model::{WhatIfRequest, WhatIfResult};
use super::summary::{SummaryRow, model_family};

pub fn factor(model: &str) -> f64 {
    match model_family(model) {
        "opus" => 2.96,
        "sonnet" => 1.53,
        "haiku" => 0.51,
        "fable" => 5.62,
        _ => 1.53,
    }
}

pub fn whatif(rows: &[SummaryRow], request: &WhatIfRequest, now: f64) -> WhatIfResult {
    let cutoff = now - f64::from(request.range_days) * 86_400_000.0;
    let selected: Vec<&SummaryRow> = rows
        .iter()
        .filter(|row| row.first_call_at >= cutoff)
        .filter(|row| {
            request
                .stage
                .as_ref()
                .is_none_or(|stage| &row.stage == stage)
        })
        .collect();
    let mut usd = 0.0;
    let mut projected = 0.0;
    for row in &selected {
        usd += row.usd;
        let current_factor = factor(&row.model);
        let projected_factor = request.model.as_deref().map_or(current_factor, factor);
        let replacement = row.usd * projected_factor / current_factor;
        let removed = request.base_minus_tokens.map_or(0.0, |tokens| {
            f64::from(tokens)
                * projected_factor
                * (1.25 + 0.1 * f64::from(row.calls.saturating_sub(1)))
                / 1_000_000.0
        });
        projected += (replacement - removed).max(0.0);
    }
    let saving = (usd - projected).max(0.0);
    WhatIfResult {
        sessions: u32::try_from(selected.len()).unwrap_or(u32::MAX),
        usd,
        saving_usd: saving,
        saving_share: if usd > 0.0 { saving / usd } else { 0.0 },
        method: format!(
            "{} Tage; Grundlast −{} Tokens{}",
            request.range_days,
            request.base_minus_tokens.unwrap_or(0),
            request
                .model
                .as_ref()
                .map_or(String::new(), |m| format!("; Modell {m}"))
        ),
    }
}
