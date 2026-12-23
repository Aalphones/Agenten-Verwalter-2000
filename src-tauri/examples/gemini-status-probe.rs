//! Zeigt, was der Core über Gemini liest: Konto, Modelle, Kontingent und Versionen (Aufrufe in
//! docs/probes.md). Kein Modellaufruf; `agy logout`, `agy login` und `agy update` startet sie nie.
use chrono::DateTime;
use serde_json::Value;
use verwalter_lib::account::model::AccountInfo;
use verwalter_lib::agents::gemini::find_agy;
use verwalter_lib::agents::models::{AgentModel, AgentModels};
use verwalter_lib::gemini::models::GeminiService;
use verwalter_lib::gemini::{limits, usage};
use verwalter_lib::gemini_account::read_account;
use verwalter_lib::gemini_update::{has_update, manifest_version, read_installed, read_manifest};
use verwalter_lib::implementation::model::StationTier;
use verwalter_lib::usage::model::{UsageLimit, UsageSnapshot};

const USAGE: &str = "Aufruf: gemini-status-probe [--manifest-version <Version>] | gemini-status-probe limit <usage.json> <Jetzt nach RFC 3339>";
/// Fehlersatz, den die Limit-Probe an die Stelle der Meldung von `agy` setzt.
const PROBE_ERROR: &str = "<Meldung von agy>";

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let parts: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let outcome: Result<(), String> = match parts.as_slice() {
        [] => status(None),
        ["--manifest-version", version] => status(Some(version)),
        ["limit", file, now] => limit(file, now),
        _ => Err(USAGE.to_owned()),
    };
    if let Err(error) = outcome {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn status(replaced_version: Option<&str>) -> Result<(), String> {
    let Some(exe) = find_agy() else {
        println!("Gemini: nicht installiert");
        return Ok(());
    };
    println!("Gemini: {}", exe.display());
    match read_account() {
        Ok(account) => println!("Konto: {}", account_line(&account)),
        Err(error) => println!("Konto: Fehler — {error}"),
    }

    let list: AgentModels = GeminiService::new().models();
    if let Some(error) = &list.error {
        println!("Modelle: Fehler — {error}");
    }
    for model in &list.models {
        println!("Modell: {}", model_line(model));
    }

    match usage::fetch() {
        Ok(snapshot) => print_usage(&snapshot),
        Err(error) => println!("Kontingent: Fehler — {error}"),
    }

    let installed: Result<String, String> = read_installed(&exe);
    let latest: Result<String, String> = read_manifest().and_then(|manifest: String| {
        let manifest: String = match replaced_version {
            Some(version) => replace_version(&manifest, version)?,
            None => manifest,
        };
        manifest_version(&manifest)
    });
    println!("Installiert: {}", text_of(&installed));
    println!("Neueste: {}", text_of(&latest));
    if let (Ok(installed), Ok(latest)) = (&installed, &latest) {
        println!("has_update: {}", has_update(installed, latest));
    }
    Ok(())
}

/// Die Adresse gekürzt, damit sie nicht in Protokollen und Berichten steht.
fn account_line(account: &AccountInfo) -> String {
    if !account.logged_in {
        return "nicht angemeldet".to_owned();
    }
    let email: &str = account.email.as_deref().unwrap_or_default();
    let shortened: String = match email.split_once('@') {
        Some((name, domain)) => {
            format!("{}…@{domain}", name.chars().take(2).collect::<String>())
        }
        None => "…".to_owned(),
    };
    format!(
        "angemeldet als {shortened} ({})",
        account
            .auth_method
            .as_deref()
            .unwrap_or("Verfahren unbekannt")
    )
}

fn model_line(model: &AgentModel) -> String {
    let efforts: Vec<String> = model
        .efforts
        .iter()
        .map(|effort| format!("{effort:?}").to_lowercase())
        .collect();
    let tiers: Vec<String> = model
        .recommended_for
        .iter()
        .map(|tier: &StationTier| {
            format!(
                "{} ({})",
                tier.label(),
                format!("{:?}", tier.gemini_recommendation().1).to_lowercase()
            )
        })
        .collect();
    format!(
        "{} · {} · Stufen {} · voreingestellt {} · Standardmodell {} · empfohlen für {}",
        model.id,
        model.display_name,
        efforts.join(", "),
        format!("{:?}", model.default_effort).to_lowercase(),
        if model.is_default { "ja" } else { "nein" },
        if tiers.is_empty() {
            "—".to_owned()
        } else {
            tiers.join(", ")
        }
    )
}

fn print_usage(snapshot: &UsageSnapshot) {
    for limit in &snapshot.limits {
        println!("Kontingent: {}", usage_line(limit));
    }
}

fn usage_line(limit: &UsageLimit) -> String {
    format!(
        "{} · {} % verbraucht · Fenster {} · zurück {}",
        limit.kind,
        limit.percent,
        limit.window_minutes.map_or_else(
            || "unbekannt".to_owned(),
            |minutes| format!("{minutes} min")
        ),
        limit.resets_at.as_deref().unwrap_or("unbekannt")
    )
}

/// Die Version im Manifest durch `version` ersetzt, der Rest bleibt.
fn replace_version(manifest: &str, version: &str) -> Result<String, String> {
    let mut value: Value =
        serde_json::from_str(manifest).map_err(|_| "Manifest unlesbar".to_owned())?;
    value["version"] = Value::from(version);
    Ok(value.to_string())
}

fn text_of(result: &Result<String, String>) -> String {
    match result {
        Ok(text) => text.clone(),
        Err(error) => format!("Fehler — {error}"),
    }
}

/// Was der Übersetzer aus einer festen Antwort von `agy usage --json` nach einem gescheiterten
/// Turn macht.
fn limit(file: &str, now: &str) -> Result<(), String> {
    let text: String = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let answer: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|error| format!("{file}: {error}"))?;
    let now: i64 = DateTime::parse_from_rfc3339(now)
        .map_err(|error| format!("{now}: {error}"))?
        .timestamp();
    print_usage(&usage::parse(&answer)?);
    let failure = limits::failure(Some(&answer), PROBE_ERROR.to_owned(), now);
    match &failure.limit_line {
        Some(line) => println!("Limit-Zeile: {line}"),
        None => println!("Limit-Zeile: keine"),
    }
    println!("Fehlersatz: {}", failure.text);
    Ok(())
}
