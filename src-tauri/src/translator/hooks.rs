//! Argumente, Standardeingabe und Antwort der Hook-Unterbefehle (ADR 079 und 103).
use std::io::{self, Read, Write};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;

/// Der Agent darf den Adapter nicht vor dessen eigenem Zeitlimit beenden.
const TIMEOUT_MARGIN: Duration = Duration::from_secs(15);
const BYTE_ORDER_MARK: char = '\u{feff}';
const EXIT_ADAPTER_FAILED: i32 = 1;

pub fn agent_timeout(timeout: Duration) -> u64 {
    timeout.saturating_add(TIMEOUT_MARGIN).as_secs()
}

pub fn encode(command: &str) -> String {
    URL_SAFE_NO_PAD.encode(command)
}

pub fn read_call(
    agent: &str,
    encoded: &str,
    seconds: &str,
) -> Result<(String, Duration, Value), String> {
    let command = URL_SAFE_NO_PAD
        .decode(encoded)
        .ok()
        .and_then(|bytes: Vec<u8>| String::from_utf8(bytes).ok())
        .ok_or("Hook-Befehl ist kein gültiges Base64")?;
    let timeout = seconds
        .parse()
        .map(Duration::from_secs)
        .map_err(|_| format!("Zeitlimit ist keine Zahl: {seconds}"))?;
    let mut text = String::new();
    io::stdin()
        .read_to_string(&mut text)
        .map_err(|error: io::Error| format!("Eingabe von {agent} nicht lesbar: {error}"))?;
    let input: Value = serde_json::from_str(text.trim_start_matches(BYTE_ORDER_MARK))
        .map_err(|error| format!("Eingabe von {agent} ist kein JSON: {error}"))?;
    Ok((command, timeout, input))
}

pub fn write_answer(agent: &str, answer: &Value) -> i32 {
    match writeln!(io::stdout(), "{}", ascii_json(answer)) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("Antwort an {agent} nicht schreibbar: {error}");
            EXIT_ADAPTER_FAILED
        }
    }
}

/// JSON nur aus ASCII-Zeichen: PowerShell liest die Ausgabe in der Codepage der Konsole und
/// schreibt sie neu, Umlaute kämen sonst nicht sicher an.
fn ascii_json(value: &Value) -> String {
    let mut ascii = String::new();
    for character in value.to_string().chars() {
        if character.is_ascii() {
            ascii.push(character);
            continue;
        }
        // Außerhalb von ASCII liegt in serialisiertem JSON nur Text innerhalb von Strings.
        let mut units = [0_u16; 2];
        for unit in character.encode_utf16(&mut units) {
            ascii.push_str(&format!("\\u{unit:04x}"));
        }
    }
    ascii
}
