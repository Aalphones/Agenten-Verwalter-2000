//! Limit-Stopp unter Codex (ADR 063, ADR 079): merkt sich die Fenster des Kontingents und meldet
//! einen am Limit gescheiterten Turn wie die Claude-Kommandozeile, damit der Verwalter ihn genauso
//! behandelt.
use serde_json::{Value, json};

/// Trägt keine `threadId`: das Kontingent gilt dem Konto.
pub const UPDATE_NOTIFICATION: &str = "account/rateLimits/updated";
/// Das Kontingent ist aufgebraucht; erst das Zurücksetzen eines Fensters hilft.
const USAGE_LIMIT: &str = "usageLimitExceeded";
/// Eine kurze Drosselung. Wann sie endet, sagen die Fenster nicht.
const RATE_LIMIT: &str = "rateLimitExceeded";
/// Anfang des Fehlersatzes. Ohne Reset-Zeit erkennt der Verwalter den Limit-Stopp nur an diesem
/// Wortlaut (`limit_resume::is_limit_stop`).
const ERROR_PREFIX: &str = "Codex usage limit reached:";
/// `rateLimitType` der Zeile.
const LIMIT_TYPE: &str = "codex";

#[derive(Debug, Clone, Copy)]
struct Window {
    used_percent: i64,
    /// Unix-Sekunden, wie in `rate_limits`.
    resets_at: Option<i64>,
}

/// Letzter Stand der Fenster aus `account/rateLimits/updated`.
#[derive(Debug, Default)]
pub struct LimitWindows {
    primary: Option<Window>,
    secondary: Option<Window>,
}

impl LimitWindows {
    /// Laut Schema ist die Meldung lückenhaft: ein fehlendes Fenster löscht den letzten Stand nicht.
    pub fn update(&mut self, params: &Value) {
        let snapshot = params.get("rateLimits").unwrap_or(&Value::Null);
        if let Some(primary) = snapshot.get("primary").and_then(window) {
            self.primary = Some(primary);
        }
        if let Some(secondary) = snapshot.get("secondary").and_then(window) {
            self.secondary = Some(secondary);
        }
    }

    /// Reset-Zeit des vollsten Fensters; sind beide gleich voll, gilt die spätere.
    fn reset_of_fullest(&self) -> Option<i64> {
        [self.primary, self.secondary]
            .into_iter()
            .flatten()
            .max_by_key(|window: &Window| (window.used_percent, window.resets_at))?
            .resets_at
    }
}

/// Ein Fenster ohne `usedPercent` zählt nicht.
fn window(value: &Value) -> Option<Window> {
    Some(Window {
        used_percent: value.get("usedPercent")?.as_i64()?,
        resets_at: value.get("resetsAt").and_then(Value::as_i64),
    })
}

/// Die Zeile `rate_limit_event`, wenn der Turn am Limit gescheitert ist, sonst `None`. `resetsAt`
/// steht nur beim aufgebrauchten Kontingent: bei einer Drosselung wartete die Session sonst bis zu
/// einem Zurücksetzen, das mit ihr nichts zu tun hat.
pub fn limit_line(turn: &Value, windows: &LimitWindows) -> Option<Value> {
    let resets_at = match turn.pointer("/error/codexErrorInfo")?.as_str()? {
        USAGE_LIMIT => windows.reset_of_fullest(),
        RATE_LIMIT => None,
        _ => return None,
    };
    let mut info = json!({ "status": "rejected", "rateLimitType": LIMIT_TYPE });
    if let Some(seconds) = resets_at {
        info["resetsAt"] = json!(seconds);
    }
    Some(json!({ "type": "rate_limit_event", "rate_limit_info": info }))
}

/// Was der Übersetzer zu einem gescheiterten Turn meldet.
pub struct Failure {
    /// Steht vor der Fehlerzeile.
    pub limit_line: Option<Value>,
    /// Text der Fehlerzeile.
    pub text: String,
}

/// `message` ist der Fehlersatz von Codex.
pub fn failure(turn: &Value, message: String, windows: &LimitWindows) -> Failure {
    let limit_line = limit_line(turn, windows);
    let text = if limit_line.is_some() {
        format!("{ERROR_PREFIX} {message}")
    } else {
        message
    };
    Failure { limit_line, text }
}
