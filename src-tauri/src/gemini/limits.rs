//! Limit-Stopp unter Gemini (ADR 063, ADR 103): Der Fehlertext von `agy` bei leerem Kontingent ist
//! nicht bekannt, deshalb entscheidet nach jedem gescheiterten Turn `agy usage --json`.
use chrono::{DateTime, Local};
use serde_json::Value;

use super::usage::{Bucket, buckets};
use crate::translator::limits::{Failure, rejected_line};

/// So lange wartet der Verwalter höchstens selbst: ein Wochenfenster hielte den Rechner sonst
/// tagelang wach.
const MAX_AUTO_WAIT_SECONDS: i64 = 24 * 60 * 60;
/// Anfang des Fehlersatzes; an diesem Wortlaut erkennt `limit_resume::is_limit_stop` den Stopp.
const ERROR_PREFIX: &str = "Gemini usage limit reached:";
/// `rateLimitType` der Zeile.
const LIMIT_TYPE: &str = "gemini";

/// `usage` ist die Antwort von `agy usage --json`, `message` der Fehlersatz von `agy`, `now` die
/// Zeit in Unix-Sekunden. Ohne leeres Fenster mit bekannter Reset-Zeit bleibt `message`.
pub fn failure(usage: Option<&Value>, message: String, now: i64) -> Failure {
    // Frei ist das Kontingent erst, wenn sich auch das letzte leere Fenster zurückgesetzt hat.
    let resets_at: Option<i64> = usage.and_then(|answer: &Value| {
        buckets(answer)
            .iter()
            .filter(|bucket: &&Bucket<'_>| bucket.remaining <= 0.0)
            .filter_map(|bucket: &Bucket<'_>| DateTime::parse_from_rfc3339(bucket.resets_at?).ok())
            .map(|reset| reset.timestamp())
            .max()
    });
    let Some(resets_at) = resets_at else {
        return Failure {
            limit_line: None,
            text: message,
        };
    };
    if resets_at - now <= MAX_AUTO_WAIT_SECONDS {
        return Failure {
            limit_line: Some(rejected_line(LIMIT_TYPE, Some(resets_at))),
            text: format!("{ERROR_PREFIX} {message}"),
        };
    }
    // Ohne die Wörter, auf die `is_limit_stop` reagiert, und ohne den Satz von `agy`.
    Failure {
        limit_line: None,
        text: format!(
            "Das Gemini-Kontingent ist aufgebraucht und erst am {} wieder frei.",
            local_time(resets_at)
        ),
    }
}

fn local_time(seconds: i64) -> String {
    DateTime::from_timestamp(seconds, 0).map_or_else(
        || "unbekannten Zeitpunkt".to_owned(),
        |time| {
            time.with_timezone(&Local)
                .format("%d.%m.%Y, %H:%M Uhr")
                .to_string()
        },
    )
}
