//! Die Zeilen zu einem am Kontingent-Limit gescheiterten Turn, wie die Claude-Kommandozeile sie
//! schreibt (ADR 063): damit behandelt der Verwalter den Limit-Stopp bei jedem Agenten gleich.
use serde_json::{Value, json};

/// Was ein Übersetzer zu einem gescheiterten Turn meldet.
pub struct Failure {
    /// Steht vor der Fehlerzeile.
    pub limit_line: Option<Value>,
    /// Text der Fehlerzeile.
    pub text: String,
}

/// `rate_limit_event` mit Status `rejected`; `resets_at` in Unix-Sekunden.
pub fn rejected_line(limit_type: &str, resets_at: Option<i64>) -> Value {
    let mut info = json!({ "status": "rejected", "rateLimitType": limit_type });
    if let Some(seconds) = resets_at {
        info["resetsAt"] = json!(seconds);
    }
    json!({ "type": "rate_limit_event", "rate_limit_info": info })
}
