//! Eine Buchung je Übertragungsversuch. Nur mark_sent gibt den Versand frei.

use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use super::model_providers::{self, ProviderRow};
use crate::providers::budget::{BudgetError, Quote, canonical, format_usd, parse_usd};

/// Angerechneter Betrag eines Versuchs ohne USD-Abrechnung. Eine versendete Anfrage zählt mit dem
/// höchsten Beleg desselben Anbieters, Modells und Tarifs, höchstens mit ihrer Reservierung.
/// `NULL` ohne Reservierung. Nur in Abfragen ohne Alias auf `cloud_requests` verwenden.
pub(crate) const COUNTED_USD: &str = "CASE WHEN status = 'open' THEN MIN(reserved_usd, COALESCE((
        SELECT MAX(receipt.actual_usd) FROM cloud_requests receipt
        WHERE receipt.provider_id = cloud_requests.provider_id
            AND receipt.model_id = cloud_requests.model_id
            AND receipt.price_key = cloud_requests.price_key
            AND receipt.status = 'settled' AND receipt.actual_usd > 0
            AND receipt.actual_usd_overflow = 0
    ), reserved_usd)) ELSE reserved_usd END";

struct Limits {
    timezone: Tz,
    day: Option<i64>,
    month: Option<i64>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudLimits {
    timezone: Option<String>,
    day: CloudPeriod,
    month: CloudPeriod,
    open_usd: String,
    open_count: u32,
    unknown_open: bool,
    price_issue: bool,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
struct CloudPeriod {
    limit_usd: Option<String>,
    remaining_usd: Option<String>,
    block: Option<BudgetError>,
    billed_usd: String,
    /// Offene und reservierte Versuche mit ihrem angerechneten Betrag.
    open_usd: String,
    open_count: u32,
}

#[derive(Default)]
struct Totals {
    billed: i128,
    open: i128,
    open_count: u32,
    unknown: bool,
}

impl Totals {
    fn check(&self, limit: i64, extra: i64, exhausted: BudgetError) -> Result<(), BudgetError> {
        if limit == 0 || self.billed + self.open + i128::from(extra) > i128::from(limit) {
            return Err(exhausted);
        }
        if self.unknown {
            return Err(BudgetError::UnknownOpenCosts);
        }
        Ok(())
    }

    fn period(&self, limit: Option<i64>, exhausted: BudgetError) -> CloudPeriod {
        CloudPeriod {
            limit_usd: limit.map(|value| format_usd(value.into())),
            remaining_usd: limit
                .filter(|_| !self.unknown)
                .map(|value| format_usd((i128::from(value) - self.billed - self.open).max(0))),
            block: limit.and_then(|limit| {
                let result = self.check(limit, 0, exhausted);
                result
                    .err()
                    .or_else(|| (i128::from(limit) == self.billed + self.open).then_some(exhausted))
            }),
            billed_usd: format_usd(self.billed),
            open_usd: format_usd(self.open),
            open_count: self.open_count,
        }
    }
}

pub struct CloudTarget<'a> {
    pub session_id: &'a str,
    pub station_id: Option<&'a str>,
}

#[derive(Default, PartialEq, Eq)]
pub struct Usage {
    pub input: Option<u32>,
    pub output: Option<u32>,
    pub cache_read: Option<u32>,
    pub cache_write: Option<u32>,
}

#[derive(Default)]
pub struct Cost<'a> {
    /// Nur ein eindeutig abgerechneter USD-Anteil. Explizite Null ist ein Beleg.
    pub usd: Option<&'a str>,
    pub diem: Option<&'a str>,
    pub estimated_usd: Option<&'a str>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Settlement {
    Open,
    Settled,
    Overrun,
    AlreadySettled,
    Conflict,
}

pub enum Release {
    Unsent,
    /// Nur mit einem Beleg, dass der gesamte Versuch kostenfrei war.
    ConfirmedFree,
}

pub(crate) fn limits_enabled(connection: &Connection) -> Result<bool, BudgetError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM cloud_limits WHERE day_limit IS NOT NULL OR month_limit IS NOT NULL)",
        [],
        |row| row.get(0),
    )?)
}

fn load_limits(connection: &Connection) -> Result<Option<Limits>, BudgetError> {
    let row = connection
        .query_row(
            "SELECT timezone, day_limit, month_limit FROM cloud_limits WHERE singleton = 1",
            [],
            |row| Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    row.map(|(timezone, day, month)| {
        Ok(Limits {
            timezone: timezone.parse().map_err(|_| BudgetError::Timezone)?,
            day,
            month,
        })
    })
    .transpose()
}

fn ensure_limits(connection: &Connection) -> Result<Limits, BudgetError> {
    if let Some(limits) = load_limits(connection)? {
        return Ok(limits);
    }
    let timezone = iana_time_zone::get_timezone().map_err(|_| BudgetError::Timezone)?;
    let timezone: Tz = timezone.parse().map_err(|_| BudgetError::Timezone)?;
    connection.execute(
        "INSERT INTO cloud_limits (singleton, timezone) VALUES (1, ?1)",
        [timezone.name()],
    )?;
    Ok(Limits {
        timezone,
        day: None,
        month: None,
    })
}

pub fn get(connection: &mut Connection) -> Result<CloudLimits, BudgetError> {
    let transaction = connection.transaction()?;
    limits_snapshot(&transaction)
}

pub(crate) fn limits_snapshot(connection: &Connection) -> Result<CloudLimits, BudgetError> {
    let limits = load_limits(connection)?;
    snapshot(connection, limits.as_ref())
}

pub fn set(
    connection: &mut Connection,
    day_usd: Option<&str>,
    month_usd: Option<&str>,
) -> Result<CloudLimits, BudgetError> {
    let day = parse_limit(day_usd)?;
    let month = parse_limit(month_usd)?;
    let transaction = immediate(connection)?;
    let mut limits = ensure_limits(&transaction)?;
    transaction.execute(
        "UPDATE cloud_limits SET day_limit = ?1, month_limit = ?2 WHERE singleton = 1",
        params![day, month],
    )?;
    limits.day = day;
    limits.month = month;
    let result = snapshot(&transaction, Some(&limits))?;
    transaction.commit()?;
    Ok(result)
}

fn parse_limit(value: Option<&str>) -> Result<Option<i64>, BudgetError> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| parse_usd(text, false).ok_or(BudgetError::InvalidLimit))
        .transpose()
}

/// Lokale Kalendertag- und Monatsschlüssel aus einem UTC-Zeitpunkt. Kein fester UTC-Offset:
/// derselbe Zeitzonenname liefert auch nach einer Sommerzeitumstellung korrekte Schlüssel.
pub fn period_keys(timezone: Tz, now: DateTime<Utc>) -> (String, String) {
    let local = now.with_timezone(&timezone);
    (
        local.format("%Y-%m-%d").to_string(),
        local.format("%Y-%m").to_string(),
    )
}

fn snapshot(connection: &Connection, limits: Option<&Limits>) -> Result<CloudLimits, BudgetError> {
    let (timezone, day, month) = if let Some(limits) = limits {
        let (day_key, month_key) = period_keys(limits.timezone, Utc::now());
        (
            Some(limits.timezone.name().to_owned()),
            totals(connection, Period::Day(&day_key), None)?
                .period(limits.day, BudgetError::DayLimit),
            totals(connection, Period::Month(&month_key), None)?
                .period(limits.month, BudgetError::MonthLimit),
        )
    } else {
        (
            None,
            Totals::default().period(None, BudgetError::DayLimit),
            Totals::default().period(None, BudgetError::MonthLimit),
        )
    };
    let open = totals(connection, Period::AllOpen, None)?;
    let price_issue = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM cloud_requests WHERE overrun = 1 OR conflict = 1)",
        [],
        |row| row.get(0),
    )?;
    Ok(CloudLimits {
        timezone,
        day,
        month,
        open_usd: format_usd(open.open),
        open_count: open.open_count,
        unknown_open: open.unknown,
        price_issue,
    })
}

enum Period<'a> {
    Day(&'a str),
    Month(&'a str),
    AllOpen,
}

fn totals(
    connection: &Connection,
    period: Period,
    except: Option<&str>,
) -> Result<Totals, BudgetError> {
    let (period_clause, key) = match period {
        Period::Day(key) => ("day_key = ?1 AND status != 'released'", Some(key)),
        Period::Month(key) => ("month_key = ?1 AND status != 'released'", Some(key)),
        Period::AllOpen => ("?1 IS NULL AND status IN ('reserved', 'open')", None),
    };
    let mut statement = connection.prepare_cached(&format!(
        "SELECT actual_usd, {COUNTED_USD}, actual_usd_overflow FROM cloud_requests
         WHERE {period_clause} AND (?2 IS NULL OR id != ?2)"
    ))?;
    let mut rows = statement.query(params![key, except])?;
    let mut result = Totals::default();
    while let Some(row) = rows.next()? {
        match (row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?) {
            // Ein Betrag außerhalb des Speicherbereichs überschreitet jede mögliche Grenze.
            (Some(billed), _) => {
                result.billed += i128::from(billed) + i128::from(row.get::<_, bool>(2)?)
            }
            (None, counted) => {
                result.open_count = result.open_count.saturating_add(1);
                if let Some(counted) = counted {
                    result.open += i128::from(counted);
                } else {
                    result.unknown = true;
                }
            }
        }
    }
    Ok(result)
}

fn immediate(connection: &mut Connection) -> Result<Transaction<'_>, BudgetError> {
    Ok(connection.transaction_with_behavior(TransactionBehavior::Immediate)?)
}

fn active_provider(connection: &Connection, quote: &Quote) -> Result<ProviderRow, BudgetError> {
    model_providers::active(connection, &quote.provider_id)?
        .filter(|provider| provider.revision == quote.revision)
        .ok_or(BudgetError::ProviderChanged)
}

fn check(
    connection: &Connection,
    limits: &Limits,
    keys: &(String, String),
    quote: &Quote,
    except: Option<&str>,
) -> Result<(), BudgetError> {
    if limits.day.is_none() && limits.month.is_none() {
        return Ok(());
    }
    if limits.day == Some(0) {
        return Err(BudgetError::DayLimit);
    }
    if limits.month == Some(0) {
        return Err(BudgetError::MonthLimit);
    }
    // Eine Altlast ohne Obergrenze sperrt auch bei nachträglich eingeschalteten Grenzen.
    let extra = quote.upper_bound().unwrap_or_default();
    if let Some(limit) = limits.day {
        totals(connection, Period::Day(&keys.0), except)?.check(
            limit,
            extra,
            BudgetError::DayLimit,
        )?;
    }
    if let Some(limit) = limits.month {
        totals(connection, Period::Month(&keys.1), except)?.check(
            limit,
            extra,
            BudgetError::MonthLimit,
        )?;
    }
    quote.check_catalog(connection)?;
    let price_issue = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM cloud_requests
         WHERE provider_id = ?1 AND model_id = ?2 AND price_key = ?3 AND (overrun = 1 OR conflict = 1))",
        params![quote.provider_id, quote.model_id, quote.price_key()?],
        |row| row.get(0),
    )?;
    if price_issue {
        return Err(BudgetError::PriceIssue);
    }
    Ok(())
}

pub fn reserve(
    connection: &mut Connection,
    attempt_id: Uuid,
    target: CloudTarget<'_>,
    quote: &Quote,
) -> Result<(), BudgetError> {
    let transaction = immediate(connection)?;
    let now = Utc::now();
    let limits = ensure_limits(&transaction)?;
    let provider = active_provider(&transaction, quote)?;
    let keys = period_keys(limits.timezone, now);
    check(&transaction, &limits, &keys, quote, None)?;
    let quote_text = serde_json::to_string(quote).map_err(|_| BudgetError::Database)?;
    let inserted = transaction.execute(
        "INSERT INTO cloud_requests (
            id, started_at, day_key, month_key, session_id, station_id,
            provider_id, provider_name, provider_revision, model_id, quote, price_key, reserved_usd, status
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'reserved')
         ON CONFLICT(id) DO NOTHING",
        params![
            attempt_id.to_string(), now.to_rfc3339(), keys.0, keys.1, target.session_id,
            target.station_id, provider.id, provider.name, provider.revision, quote.model_id,
            quote_text, quote.price_key()?, quote.upper_bound()
        ],
    )?;
    if inserted == 0 {
        return Err(BudgetError::AttemptState);
    }
    transaction.commit()?;
    Ok(())
}

/// Direkt vor jeder einzelnen Übertragung aufrufen und nur nach erfolgreichem Commit senden.
pub fn mark_sent(connection: &mut Connection, attempt_id: Uuid) -> Result<(), BudgetError> {
    let id = attempt_id.to_string();
    let transaction = immediate(connection)?;
    let now = Utc::now();
    let quote_text: String = transaction
        .query_row(
            "SELECT quote FROM cloud_requests WHERE id = ?1 AND status = 'reserved'",
            [&id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(BudgetError::AttemptState)?;
    let quote: Quote = serde_json::from_str(&quote_text).map_err(|_| BudgetError::Database)?;
    let limits = load_limits(&transaction)?.ok_or(BudgetError::Database)?;
    active_provider(&transaction, &quote)?;
    let keys = period_keys(limits.timezone, now);
    check(&transaction, &limits, &keys, &quote, Some(&id))?;
    transaction.execute(
        "UPDATE cloud_requests SET started_at = ?2, sent_at = ?2, day_key = ?3, month_key = ?4,
            status = 'open' WHERE id = ?1",
        params![id, now.to_rfc3339(), keys.0, keys.1],
    )?;
    transaction.commit()?;
    Ok(())
}

pub fn settle(
    connection: &mut Connection,
    attempt_id: Uuid,
    usage: &Usage,
    cost: &Cost<'_>,
) -> Result<Settlement, BudgetError> {
    let id = attempt_id.to_string();
    if [cost.usd, cost.diem, cost.estimated_usd]
        .into_iter()
        .flatten()
        .any(|text| canonical(text).is_none())
    {
        return Err(BudgetError::InvalidReceipt);
    }
    let rounded = cost.usd.and_then(|usd| parse_usd(usd, true));
    let overflow = cost.usd.is_some() && rounded.is_none();
    let actual = rounded.or_else(|| overflow.then_some(i64::MAX));
    let transaction = immediate(connection)?;
    let previous = transaction
        .query_row(
            "SELECT status, reserved_usd, actual_usd_text, actual_diem,
                input_tokens, output_tokens, cache_read_tokens, cache_write_tokens
         FROM cloud_requests WHERE id = ?1 AND sent_at IS NOT NULL",
            [&id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    Usage {
                        input: row.get(4)?,
                        output: row.get(5)?,
                        cache_read: row.get(6)?,
                        cache_write: row.get(7)?,
                    },
                ))
            },
        )
        .optional()?
        .ok_or(BudgetError::AttemptState)?;
    let (status, ceiling, old_usd, old_diem, old_usage) = previous;
    let disagreement = changed_amount(old_usd.as_deref(), cost.usd)
        || changed_amount(old_diem.as_deref(), cost.diem)
        || changed(old_usage.input, usage.input)
        || changed(old_usage.output, usage.output)
        || changed(old_usage.cache_read, usage.cache_read)
        || changed(old_usage.cache_write, usage.cache_write);
    let result = match status.as_str() {
        "settled" if !disagreement => Settlement::AlreadySettled,
        "released"
            if actual.is_none_or(|value| value == 0)
                && cost.diem.is_none_or(|text| canonical(text) == Some("0")) =>
        {
            Settlement::AlreadySettled
        }
        "settled" => {
            flag_conflict(&transaction, &id)?;
            Settlement::Conflict
        }
        "open" | "released" => {
            let disagreement = disagreement || status == "released";
            let overrun = actual
                .zip(ceiling)
                .is_some_and(|(actual, ceiling)| overflow || actual > ceiling);
            let result = if disagreement {
                flag_conflict(&transaction, &id)?;
                Settlement::Conflict
            } else if overrun {
                Settlement::Overrun
            } else if actual.is_some() {
                Settlement::Settled
            } else {
                Settlement::Open
            };
            // Ein eindeutiger USD-Beleg schließt auch bei widersprüchlichen Teilangaben ab.
            if !disagreement || actual.is_some() || status == "released" {
                transaction.execute(
                    "UPDATE cloud_requests SET
                        status = CASE WHEN ?2 IS NULL THEN 'open' ELSE 'settled' END,
                        actual_usd = ?2, actual_usd_text = ?3, overrun = ?4,
                        actual_diem = COALESCE(?5, actual_diem),
                        estimated_usd = COALESCE(?6, estimated_usd),
                        input_tokens = COALESCE(?7, input_tokens), output_tokens = COALESCE(?8, output_tokens),
                        cache_read_tokens = COALESCE(?9, cache_read_tokens),
                        cache_write_tokens = COALESCE(?10, cache_write_tokens),
                        actual_usd_overflow = ?11
                     WHERE id = ?1",
                    params![id, actual, cost.usd, overrun, cost.diem, cost.estimated_usd,
                        usage.input, usage.output, usage.cache_read, usage.cache_write, overflow],
                )?;
            }
            result
        }
        _ => return Err(BudgetError::AttemptState),
    };
    transaction.commit()?;
    Ok(result)
}

fn changed_amount(previous: Option<&str>, next: Option<&str>) -> bool {
    changed(previous.and_then(canonical), next.and_then(canonical))
}

fn changed<T: PartialEq>(previous: Option<T>, next: Option<T>) -> bool {
    previous
        .zip(next)
        .is_some_and(|(previous, next)| previous != next)
}

fn flag_conflict(connection: &Connection, id: &str) -> Result<(), BudgetError> {
    connection.execute("UPDATE cloud_requests SET conflict = 1 WHERE id = ?1", [id])?;
    Ok(())
}

pub fn release(
    connection: &mut Connection,
    attempt_id: Uuid,
    proof: Release,
) -> Result<(), BudgetError> {
    let transaction = immediate(connection)?;
    let id = attempt_id.to_string();
    let verified = matches!(proof, Release::ConfirmedFree);
    let updated = transaction.execute(
        "UPDATE cloud_requests SET status = 'released' WHERE id = ?1 AND
         ((status IN ('reserved', 'released') AND sent_at IS NULL) OR
          (?2 AND status IN ('open', 'released') AND conflict = 0 AND
             COALESCE(actual_diem, '0') NOT GLOB '*[1-9]*'))",
        params![id, verified],
    )?;
    if updated != 1 {
        return Err(BudgetError::AttemptState);
    }
    transaction.commit()?;
    Ok(())
}
