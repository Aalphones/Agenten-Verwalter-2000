//! Cloud-Verbrauch für Session, Umsetzung und Gesamtvergleich, nur aus dem Anfragejournal.
//! Jede Zeile von `cloud_requests` ist ein Versuch und wird ohne Verknüpfung gelesen, damit
//! Nachrichten, Unteragenten oder Stationszeilen nichts vervielfachen.
use chrono::{Duration, Utc};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::cloud_costs::{self, CloudLimits, Usage};
use crate::providers::budget::{BudgetError, Quote, add_decimal, format_usd};

#[derive(Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CloudScope {
    Session { session_id: String },
    Implementation { implementation_id: String },
    All { range_days: Option<u32> },
}

/// Summe einer Token-Art. `missing` zählt Versuche ohne diese Angabe.
#[derive(Default, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudTokens {
    #[ts(type = "number")]
    pub tokens: u64,
    pub missing: u32,
}

impl CloudTokens {
    fn add(&mut self, value: Option<u32>) {
        match value {
            Some(value) => self.tokens = self.tokens.saturating_add(value.into()),
            None => self.missing += 1,
        }
    }
}

#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudTotals {
    /// Versuche ohne die freigegebenen.
    pub attempts: u32,
    pub billed_usd: String,
    pub billed_diem: String,
    /// Versuche mit abgerechnetem USD-Betrag.
    pub billed_count: u32,
    /// Ein Betrag ließ sich nicht addieren.
    pub billed_incomplete: bool,
    /// Auf die Grenzen angerechneter Betrag der Versuche ohne USD-Abrechnung.
    pub held_usd: String,
    pub open_count: u32,
    pub unknown_count: u32,
    /// Aus Tarif und Tokens abgeleitet, nur für offene Versuche mit vollständiger Basis.
    pub estimated_usd: Option<String>,
    pub estimated_count: u32,
    /// Eingabe ohne Cache-Leseanteil.
    pub input: CloudTokens,
    pub output: CloudTokens,
    pub cache_read: CloudTokens,
    pub cache_write: CloudTokens,
    /// Versuche, die teurer als reserviert oder widersprüchlich belegt sind.
    pub issue_count: u32,
}

impl Default for CloudTotals {
    fn default() -> Self {
        Self {
            attempts: 0,
            billed_usd: "0".to_owned(),
            billed_diem: "0".to_owned(),
            billed_count: 0,
            billed_incomplete: false,
            held_usd: "0".to_owned(),
            open_count: 0,
            unknown_count: 0,
            estimated_usd: None,
            estimated_count: 0,
            input: CloudTokens::default(),
            output: CloudTokens::default(),
            cache_read: CloudTokens::default(),
            cache_write: CloudTokens::default(),
            issue_count: 0,
        }
    }
}

/// Anbietername und Modell zum Anfragezeitpunkt.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudModelUsage {
    pub provider_id: String,
    pub provider_name: String,
    pub model_id: String,
    pub totals: CloudTotals,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudStationUsage {
    pub station_id: String,
    pub totals: CloudTotals,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudReport {
    pub total: CloudTotals,
    pub models: Vec<CloudModelUsage>,
    pub stations: Vec<CloudStationUsage>,
    /// Grenzen und Restbeträge gelten für alle Cloud-Anfragen, nicht nur für diesen Ausschnitt.
    pub limits: CloudLimits,
}

struct Attempt {
    station_id: Option<String>,
    provider_id: String,
    provider_name: String,
    model_id: String,
    counted: Option<i64>,
    billed_usd: Option<String>,
    billed_diem: Option<String>,
    estimated_usd: Option<String>,
    usage: Usage,
    issue: bool,
}

/// `held` sammelt die angerechneten Beträge in Nanodollar, damit erst am Ende formatiert wird.
#[derive(Default)]
struct Sum {
    totals: CloudTotals,
    held: i128,
}

impl Sum {
    fn add(&mut self, attempt: &Attempt) {
        let totals = &mut self.totals;
        totals.attempts += 1;
        if let Some(usd) = &attempt.billed_usd {
            totals.billed_count += 1;
            match add_decimal(&totals.billed_usd, usd) {
                Some(sum) => totals.billed_usd = sum,
                None => totals.billed_incomplete = true,
            }
        } else {
            totals.open_count += 1;
            match attempt.counted {
                Some(counted) => self.held += i128::from(counted),
                None => totals.unknown_count += 1,
            }
        }
        if let Some(diem) = &attempt.billed_diem {
            match add_decimal(&totals.billed_diem, diem) {
                Some(sum) => totals.billed_diem = sum,
                None => totals.billed_incomplete = true,
            }
        }
        if let Some(estimate) = &attempt.estimated_usd {
            let previous = totals.estimated_usd.as_deref().unwrap_or("0");
            if let Some(sum) = add_decimal(previous, estimate) {
                totals.estimated_usd = Some(sum);
                totals.estimated_count += 1;
            }
        }
        let usage = &attempt.usage;
        // Der Cache-Leseanteil steckt im gemeldeten Eingabewert. Fehlt er, bleibt die Eingabe
        // ungekürzt und `cache_read.missing` kennzeichnet die Summe.
        totals.input.add(
            usage
                .input
                .map(|input| input.saturating_sub(usage.cache_read.unwrap_or(0))),
        );
        totals.output.add(usage.output);
        totals.cache_read.add(usage.cache_read);
        totals.cache_write.add(usage.cache_write);
        totals.issue_count += u32::from(attempt.issue);
    }

    fn finish(mut self) -> CloudTotals {
        self.totals.held_usd = format_usd(self.held);
        self.totals
    }
}

pub fn report(connection: &mut Connection, scope: &CloudScope) -> Result<CloudReport, BudgetError> {
    let transaction = connection.transaction()?;
    let attempts = attempts(&transaction, scope)?;
    let limits = cloud_costs::limits_snapshot(&transaction)?;

    let mut total = Sum::default();
    let mut models: Vec<((String, String, String), Sum)> = Vec::new();
    let mut stations: Vec<(String, Sum)> = Vec::new();
    for attempt in &attempts {
        total.add(attempt);
        let key = (
            attempt.provider_id.clone(),
            attempt.provider_name.clone(),
            attempt.model_id.clone(),
        );
        group(&mut models, key).add(attempt);
        if let Some(station_id) = &attempt.station_id {
            group(&mut stations, station_id.clone()).add(attempt);
        }
    }
    Ok(CloudReport {
        total: total.finish(),
        models: models
            .into_iter()
            .map(
                |((provider_id, provider_name, model_id), sum)| CloudModelUsage {
                    provider_id,
                    provider_name,
                    model_id,
                    totals: sum.finish(),
                },
            )
            .collect(),
        stations: stations
            .into_iter()
            .map(|(station_id, sum)| CloudStationUsage {
                station_id,
                totals: sum.finish(),
            })
            .collect(),
        limits,
    })
}

fn group<K: PartialEq>(groups: &mut Vec<(K, Sum)>, key: K) -> &mut Sum {
    let index = match groups.iter().position(|(existing, _)| *existing == key) {
        Some(index) => index,
        None => {
            groups.push((key, Sum::default()));
            groups.len() - 1
        }
    };
    &mut groups[index].1
}

fn attempts(connection: &Connection, scope: &CloudScope) -> Result<Vec<Attempt>, BudgetError> {
    let (clause, key) = match scope {
        CloudScope::Session { session_id } => ("session_id = ?1", Some(session_id.clone())),
        CloudScope::Implementation { implementation_id } => (
            "station_id IN (SELECT station.id FROM implementation_stations station
                JOIN implementation_phases phase ON phase.id = station.phase_id
                WHERE phase.implementation_id = ?1)",
            Some(implementation_id.clone()),
        ),
        CloudScope::All { range_days } => (
            "(?1 IS NULL OR started_at >= ?1)",
            range_days.and_then(|days| {
                Utc::now()
                    .checked_sub_signed(Duration::days(days.into()))
                    .map(|cutoff| cutoff.to_rfc3339())
            }),
        ),
    };
    let mut statement = connection.prepare(&format!(
        "SELECT station_id, provider_id, provider_name, model_id, {counted}, actual_usd_text,
            actual_diem, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens,
            overrun OR conflict, quote
         FROM cloud_requests WHERE status != 'released' AND {clause} ORDER BY started_at, id",
        counted = cloud_costs::COUNTED_USD
    ))?;
    let mut rows = statement.query(params![key])?;
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        let billed_usd: Option<String> = row.get(5)?;
        let usage = Usage {
            input: row.get(7)?,
            output: row.get(8)?,
            cache_read: row.get(9)?,
            cache_write: row.get(10)?,
        };
        let estimated_usd = if billed_usd.is_none() {
            serde_json::from_str::<Quote>(&row.get::<_, String>(12)?)
                .ok()
                .and_then(|quote| quote.estimate_usd(&usage))
        } else {
            None
        };
        result.push(Attempt {
            station_id: row.get(0)?,
            provider_id: row.get(1)?,
            provider_name: row.get(2)?,
            model_id: row.get(3)?,
            counted: row.get(4)?,
            billed_usd,
            billed_diem: row.get(6)?,
            estimated_usd,
            usage,
            issue: row.get(11)?,
        });
    }
    Ok(result)
}
