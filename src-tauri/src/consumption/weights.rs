//! Gewichte, mit denen Tokens zu Kosten werden: das Preisverhältnis der API je Token-Art.
use serde_json::Value;

pub const WEIGHT_INPUT: f64 = 1.0;
pub const WEIGHT_WRITE_1H: f64 = 2.0;
pub const WEIGHT_WRITE_5M: f64 = 1.25;
pub const WEIGHT_READ: f64 = 0.1;
pub const WEIGHT_OUTPUT: f64 = 5.0;

/// Mittlere Zeichen je Token, um den Zuwachs eines Aufrufs auf Text und Bilder zu verteilen.
pub const CHARS_PER_TOKEN: f64 = 3.6;
/// Kleinere Abweichungen sind Schätzrauschen, kein Neu-Schreiben des Caches.
pub const REWRITE_MIN_TOKENS: f64 = 2000.0;
/// Ab dieser Pause zwischen zwei Aufrufen gilt der 1-Stunden-Cache als abgelaufen.
pub const PAUSE_MINUTES: f64 = 55.0;

/// Ersatz, wenn ein Transkript keinen `cost-state` hat: Dollar je Gewichts-Token je Modellfamilie.
/// Median über 14 Tage, gemessen 2026-12-01 über alle Transkripte dieses Rechners.
const FALLBACK_FACTORS: [(&str, f64); 4] = [
    ("opus", 2.96e-6),
    ("sonnet", 1.53e-6),
    ("haiku", 0.51e-6),
    ("fable", 5.62e-6),
];
const DEFAULT_FAMILY: &str = "sonnet";

/// Token-Zahlen eines Aufrufs nach Art.
#[derive(Debug, Clone, Copy, Default)]
pub struct Usage {
    pub input: f64,
    pub write_1h: f64,
    pub write_5m: f64,
    pub read: f64,
    pub output: f64,
    pub thinking: f64,
}

impl Usage {
    /// Liest `message.usage`. Cache-Schreiben ohne Aufteilung gilt als 1-Stunden-Cache.
    pub fn from_value(usage: &Value) -> Usage {
        let cache_creation = usage.get("cache_creation");
        let write_1h = number(cache_creation, "ephemeral_1h_input_tokens");
        let write_5m = number(cache_creation, "ephemeral_5m_input_tokens");
        let unsplit =
            (number(Some(usage), "cache_creation_input_tokens") - write_1h - write_5m).max(0.0);
        Usage {
            input: number(Some(usage), "input_tokens"),
            write_1h: write_1h + unsplit,
            write_5m,
            read: number(Some(usage), "cache_read_input_tokens"),
            output: number(Some(usage), "output_tokens"),
            thinking: number(usage.get("output_tokens_details"), "thinking_tokens"),
        }
    }

    /// Alles, was im Fenster des Aufrufs stand.
    pub fn context(&self) -> f64 {
        self.input + self.write_1h + self.write_5m + self.read
    }

    /// Tokens, die der Aufruf geschrieben (nicht gelesen) hat.
    pub fn written(&self) -> f64 {
        self.write_1h + self.write_5m + self.input
    }

    pub fn weighted_units(&self) -> f64 {
        self.input * WEIGHT_INPUT
            + self.write_1h * WEIGHT_WRITE_1H
            + self.write_5m * WEIGHT_WRITE_5M
            + self.read * WEIGHT_READ
            + self.output * WEIGHT_OUTPUT
    }
}

fn number(object: Option<&Value>, key: &str) -> f64 {
    object
        .and_then(|value: &Value| value.get(key))
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
}

/// Dollar je Gewichts-Token einer Modellfamilie; unbekannte Modelle rechnen wie Sonnet.
pub fn fallback_factor(model: &str) -> f64 {
    let lower = model.to_lowercase();
    FALLBACK_FACTORS
        .iter()
        .find(|(family, _): &&(&str, f64)| lower.contains(family))
        .or_else(|| {
            FALLBACK_FACTORS
                .iter()
                .find(|(family, _): &&(&str, f64)| *family == DEFAULT_FAMILY)
        })
        .map_or(0.0, |(_, factor): &(&str, f64)| *factor)
}
