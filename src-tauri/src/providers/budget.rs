//! Kostenobergrenze zwischen Katalogabruf und Versand. Geld bleibt Dezimaltext oder Nanodollar.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{
    ProviderError, ProviderService,
    catalog::{CatalogModel, ProviderCatalog},
};
use crate::db::cloud_costs::Usage;
use crate::db::{Database, cloud_costs, model_catalogs};

const NANODOLLARS: u128 = 1_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS, thiserror::Error)]
#[serde(rename_all = "camelCase")]
pub enum BudgetError {
    #[error("Die Cloud-Kosten konnten nicht gespeichert oder gelesen werden.")]
    Database,
    #[error("Die Systemzeitzone für die Kostengrenzen konnte nicht bestimmt werden.")]
    Timezone,
    #[error("Gib einen USD-Betrag mit höchstens neun Nachkommastellen ein.")]
    InvalidLimit,
    #[error("Der Anbieter wurde geändert oder gelöscht.")]
    ProviderChanged,
    #[error("Der Modellkatalog ist nicht aktuell. Lade ihn erneut.")]
    StaleCatalog,
    #[error("Das Modell ist beim Anbieter offline.")]
    Offline,
    #[error("Für diesen Aufruf lässt sich keine sichere Kostenobergrenze bestimmen.")]
    UnknownCeiling,
    #[error("Die Tagesgrenze reicht für diesen Aufruf nicht aus.")]
    DayLimit,
    #[error("Die Monatsgrenze reicht für diesen Aufruf nicht aus.")]
    MonthLimit,
    #[error("Mindestens eine Anfrage im aktiven Zeitraum hat keine bekannte Kostenobergrenze.")]
    UnknownOpenCosts,
    #[error("Eine Abrechnung zu diesem Tarif ist widersprüchlich oder höher als reserviert.")]
    PriceIssue,
    #[error("Diese Anfrage wurde bereits erfasst oder hat keinen passenden Buchungsstatus.")]
    AttemptState,
    #[error("Der Abrechnungsbetrag kann nicht sicher verbucht werden.")]
    InvalidReceipt,
}

impl From<rusqlite::Error> for BudgetError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Database
    }
}

/// Vom Transport belegte Grenzen. Nur setzen, wenn der Request das Ausgabelimit auch für
/// Reasoning erzwingt und alle übrigen Kosten begrenzt sind. Das Eingabefenster enthält
/// den gesamten Request einschließlich Systemtext und Werkzeugen.
#[derive(Clone, Copy)]
pub struct RequestBounds {
    pub max_output: u32,
    pub extra_nanodollars: u64,
}

#[derive(Deserialize, Serialize)]
pub struct Quote {
    pub(crate) provider_id: String,
    pub(crate) revision: u32,
    pub(crate) model_id: String,
    fetched_at: Option<String>,
    catalog_refreshed: bool,
    bound: Option<Bound>,
}

#[derive(Deserialize, Serialize)]
struct Bound {
    input_tokens: u32,
    output_tokens: u32,
    rates: Rates,
    extra_nanodollars: u64,
    nanodollars: i64,
    catalog_entry: String,
}

#[derive(Deserialize, Serialize)]
struct Rates {
    input: String,
    output: String,
    cache_read: String,
    cache_write: String,
}

impl Quote {
    /// Diesen Wert muss der Transport im Request erzwingen.
    pub fn output_limit(&self) -> Option<u32> {
        self.bound.as_ref().map(|bound| bound.output_tokens)
    }

    pub fn upper_bound(&self) -> Option<i64> {
        self.bound.as_ref().map(|bound| bound.nanodollars)
    }

    /// Abgeleiteter Betrag aus Tarif und gemeldeten Tokens. `None`, sobald für einen Posten die
    /// Menge oder der Tarif fehlt. Er belastet kein Limit.
    pub(crate) fn estimate_usd(&self, usage: &Usage) -> Option<String> {
        let bound = self.bound.as_ref()?;
        let model: CatalogModel = serde_json::from_str(&bound.catalog_entry).ok()?;
        let input = usage.input?;
        let output = usage.output?;
        // Ob Schreibanteile im Eingabewert stecken, ist je Anbieter offen.
        if usage.cache_write.is_some_and(|tokens| tokens > 0) {
            return None;
        }
        let has_read_rate = model.cache_read_usd_per_million.is_some();
        let cache_read = match usage.cache_read {
            Some(tokens) if tokens == 0 || has_read_rate => tokens,
            None if !has_read_rate => 0,
            _ => return None,
        };
        let per_million = Decimal::parse(&bound.rates.input)?
            .multiply(input.checked_sub(cache_read)?.into())?
            .add(Decimal::parse(&bound.rates.cache_read)?.multiply(cache_read.into())?)?
            .add(Decimal::parse(&bound.rates.output)?.multiply(output.into())?)?;
        let nanodollars = per_million
            .multiply(1000)?
            .round_up()?
            .checked_add(bound.extra_nanodollars.into())?;
        Some(format_usd(i128::try_from(nanodollars).ok()?))
    }

    pub(crate) fn price_key(&self) -> Result<Option<String>, BudgetError> {
        self.bound
            .as_ref()
            .map(|bound| serde_json::to_string(&bound.rates).map_err(|_| BudgetError::Database))
            .transpose()
    }

    pub(crate) fn check_catalog(&self, connection: &Connection) -> Result<(), BudgetError> {
        if !self.catalog_refreshed
            || !self
                .fetched_at
                .as_deref()
                .is_some_and(super::catalog::catalog_is_recent)
        {
            return Err(BudgetError::StaleCatalog);
        }
        let bound = self.bound.as_ref().ok_or(BudgetError::UnknownCeiling)?;
        let entry = model_catalogs::current_entry(
            connection,
            &self.provider_id,
            self.revision,
            &self.model_id,
        )?;
        if entry.as_deref() != Some(&bound.catalog_entry) {
            return Err(BudgetError::StaleCatalog);
        }
        Ok(())
    }
}

impl ProviderService {
    /// Aktualisiert bei aktiven Limits vor der Reservierung. Die Buchung prüft danach
    /// Limits und Tarif erneut unter der Schreibsperre.
    pub fn quote(
        &self,
        database: &Database,
        provider_id: &str,
        model_id: &str,
        request: Option<RequestBounds>,
    ) -> Result<Quote, BudgetError> {
        let refresh = limits_enabled(database)?;
        let catalog = self
            .models(database, provider_id, refresh)
            .map_err(catalog_error)?;
        Ok(quote(provider_id, model_id, &catalog, refresh, request)?.0)
    }

    pub(crate) fn chat_quote(
        &self,
        database: &Database,
        provider_id: &str,
        revision: u32,
        model_id: &str,
        request: Option<RequestBounds>,
    ) -> Result<(Quote, Option<CatalogModel>), BudgetError> {
        let refresh = limits_enabled(database)?;
        let catalog = self
            .models_at_revision(database, provider_id, revision, refresh, true)
            .map_err(catalog_error)?;
        let (quote, model) = quote(provider_id, model_id, &catalog, refresh, request)?;
        Ok((quote, model.cloned()))
    }
}

fn limits_enabled(database: &Database) -> Result<bool, BudgetError> {
    database
        .with(|connection| Ok(cloud_costs::limits_enabled(connection)))
        .map_err(|_| BudgetError::Database)?
}

fn catalog_error(error: ProviderError) -> BudgetError {
    match error {
        ProviderError::Conflict => BudgetError::ProviderChanged,
        _ => BudgetError::Database,
    }
}

fn quote<'a>(
    provider_id: &str,
    model_id: &str,
    catalog: &'a ProviderCatalog,
    refreshed: bool,
    request: Option<RequestBounds>,
) -> Result<(Quote, Option<&'a CatalogModel>), BudgetError> {
    let matching_revision = catalog.catalog_revision == Some(catalog.revision);
    let model = matching_revision
        .then(|| catalog.models.iter().find(|model| model.id == model_id))
        .flatten();
    if model.is_some_and(|model| model.offline) {
        return Err(BudgetError::Offline);
    }
    let current = matching_revision && catalog.error.is_none() && catalog.fetched_at.is_some();
    let bound = if current {
        model
            .zip(request)
            .and_then(|(model, request)| bound(model, request))
    } else {
        None
    };
    Ok((
        Quote {
            provider_id: provider_id.to_owned(),
            revision: catalog.revision,
            model_id: model_id.to_owned(),
            fetched_at: catalog.fetched_at.clone(),
            catalog_refreshed: refreshed && current,
            bound,
        },
        model,
    ))
}

fn bound(model: &CatalogModel, request: RequestBounds) -> Option<Bound> {
    if model.ambiguous_budget_terms {
        return None;
    }
    let input_tokens = model.context_tokens?;
    let output_tokens = request.max_output.min(model.max_output?).min(input_tokens);
    if output_tokens == 0 {
        return None;
    }
    let rates = Rates {
        input: canonical(model.input_usd_per_million.as_deref()?)?.to_owned(),
        output: canonical(model.output_usd_per_million.as_deref()?)?.to_owned(),
        cache_read: canonical(model.cache_read_usd_per_million.as_deref().unwrap_or("0"))?
            .to_owned(),
        cache_write: canonical(model.cache_write_usd_per_million.as_deref().unwrap_or("0"))?
            .to_owned(),
    };
    // Cache-Tarife können zusätzlich anfallen. Für jeden einzelnen Posten wird das
    // ganze Eingabefenster angesetzt. Mehrdeutige Tarife werden vorher ausgeschlossen.
    let input = Decimal::parse(&rates.input)?
        .add(Decimal::parse(&rates.cache_read)?)?
        .add(Decimal::parse(&rates.cache_write)?)?;
    let usd_per_million = input
        .multiply(input_tokens.into())?
        .add(Decimal::parse(&rates.output)?.multiply(output_tokens.into())?)?;
    let nanodollars = usd_per_million
        .multiply(1000)?
        .round_up()?
        .checked_add(request.extra_nanodollars.into())?;
    Some(Bound {
        input_tokens,
        output_tokens,
        rates,
        extra_nanodollars: request.extra_nanodollars,
        nanodollars: i64::try_from(nanodollars).ok()?,
        catalog_entry: serde_json::to_string(model).ok()?,
    })
}

/// Prüft Preis- und Belegtext und entfernt rein darstellungsbedingte Nachkommastellen.
pub(crate) fn canonical(text: &str) -> Option<&str> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if !whole.bytes().all(|byte| byte.is_ascii_digit())
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
        || (fraction.is_empty() && (whole.is_empty() || text.ends_with('.')))
    {
        return None;
    }
    let value = if fraction.is_empty() {
        whole
    } else {
        text.trim_end_matches('0').trim_end_matches('.')
    };
    // SQLite-Belege behalten den Originaltext. Nur Vergleiche verwenden diese Form.
    let value = value.trim_start_matches('0');
    Some(if value.is_empty() { "0" } else { value })
}

pub(crate) fn parse_usd(text: &str, round_up: bool) -> Option<i64> {
    let text = canonical(text)?;
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let whole = if whole.is_empty() {
        0
    } else {
        whole.parse::<u128>().ok()?
    };
    let (fraction, remainder) = fraction.split_at(fraction.len().min(9));
    if !round_up && !remainder.is_empty() {
        return None;
    }
    let nanos = if fraction.is_empty() {
        0
    } else {
        fraction.parse::<u128>().ok()? * 10_u128.pow(9 - fraction.len() as u32)
    };
    let nanodollars = whole
        .checked_mul(NANODOLLARS)?
        .checked_add(nanos)?
        .checked_add(u128::from(!remainder.is_empty()))?;
    i64::try_from(nanodollars).ok()
}

pub(crate) fn format_usd(nanodollars: i128) -> String {
    let whole = nanodollars / NANODOLLARS as i128;
    let fraction = nanodollars % NANODOLLARS as i128;
    let decimal = format!("{whole}.{fraction:09}");
    decimal
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

/// Exakte Summe zweier Belegtexte. `None` bei ungültigem Text oder Überlauf.
pub(crate) fn add_decimal(total: &str, value: &str) -> Option<String> {
    let sum = Decimal::parse(total)?.add(Decimal::parse(value)?)?;
    let factor = 10_u128.checked_pow(sum.scale)?;
    let whole = sum.value / factor;
    let fraction = format!("{:0width$}", sum.value % factor, width = sum.scale as usize);
    let fraction = fraction.trim_end_matches('0');
    if sum.scale == 0 || fraction.is_empty() {
        Some(whole.to_string())
    } else {
        Some(format!("{whole}.{fraction}"))
    }
}

struct Decimal {
    value: u128,
    scale: u32,
}

impl Decimal {
    fn parse(text: &str) -> Option<Self> {
        let text = canonical(text)?;
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let scale = u32::try_from(fraction.len()).ok()?;
        let factor = 10_u128.checked_pow(scale)?;
        let whole = if whole.is_empty() {
            0
        } else {
            whole.parse::<u128>().ok()?
        };
        let fraction = if fraction.is_empty() {
            0
        } else {
            fraction.parse::<u128>().ok()?
        };
        let value = whole.checked_mul(factor)?.checked_add(fraction)?;
        Some(Self { value, scale })
    }

    fn multiply(self, factor: u128) -> Option<Self> {
        Some(Self {
            value: self.value.checked_mul(factor)?,
            scale: self.scale,
        })
    }

    fn add(self, other: Self) -> Option<Self> {
        let scale = self.scale.max(other.scale);
        let left = self
            .value
            .checked_mul(10_u128.checked_pow(scale - self.scale)?)?;
        let right = other
            .value
            .checked_mul(10_u128.checked_pow(scale - other.scale)?)?;
        Some(Self {
            value: left.checked_add(right)?,
            scale,
        })
    }

    fn round_up(&self) -> Option<u128> {
        Some(self.value.div_ceil(10_u128.checked_pow(self.scale)?))
    }
}
