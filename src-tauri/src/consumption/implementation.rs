//! Beleg einer Umsetzung: die Belege ihrer Stationen nebeneinander und zusammengezählt
//! ([ADR 080](../../../docs/decisions/080-verbrauchsbeleg.md)).
use std::collections::HashMap;

use super::model::{
    ConsumptionReceipt, ImplementationConsumption, ModelShare, OwnRunSum, StageSum,
    StationConsumption, Theme, ThemeSub,
};
use super::receipt::own_runs_theme;
use super::summary::model_family;
use super::{receipt_for_session, transcript_of};
use crate::db::implementations::{self, PhaseRow, StationRow};
use crate::db::{Database, consumption as rows, own_runs};

const STATE_DONE: &str = "done";
const STATE_NOT_STARTED: &str = "not_started";
const STATE_NO_TRANSCRIPT: &str = "no_transcript";
const STATE_NOT_CLAUDE: &str = "not_claude";
const MODE_CLAUDE: &str = "claude";
const OPUS_FAMILY: &str = "opus";
const USD_METRIC: &str = "usd";

/// Rechnet den Beleg jeder Station der Umsetzung. Stationen ohne Session, mit anderer Betriebsart
/// oder ohne Verlauf stehen mit Nullen und ihrem Zustand in der Liste.
pub fn implementation_receipt(
    database: &Database,
    implementation_id: &str,
) -> Result<ImplementationConsumption, String> {
    let stored = database
        .with(|connection| implementations::load(connection, implementation_id))
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("Umsetzung {implementation_id} nicht gefunden"))?;
    let mut stations: Vec<StationConsumption> = Vec::new();
    let mut receipts: Vec<ConsumptionReceipt> = Vec::new();
    let mut ordered: Vec<(&PhaseRow, &StationRow)> = Vec::new();
    for phase in &stored.phases {
        for station in stored
            .stations
            .iter()
            .filter(|station: &&StationRow| station.phase_id == phase.id)
        {
            ordered.push((phase, station));
        }
    }
    ordered.sort_by_key(|(phase, station): &(&PhaseRow, &StationRow)| {
        (phase.position, station.position)
    });
    for (phase, station) in ordered {
        let (line, receipt) = station_line(database, phase, station);
        stations.push(line);
        receipts.extend(receipt);
    }

    let loose = database
        .with(|connection| {
            own_runs::sums_for_implementation_without_session(connection, implementation_id)
        })
        .map_err(|error| error.to_string())?;

    let mut usd: f64 = receipts
        .iter()
        .map(|receipt: &ConsumptionReceipt| receipt.usd)
        .sum();
    let mut themes: Vec<Theme> = Vec::new();
    for receipt in &receipts {
        for theme in &receipt.themes {
            merge_theme(&mut themes, theme);
        }
    }
    if !loose.is_empty() {
        let theme = own_runs_theme(&loose);
        usd += theme.usd;
        merge_theme(&mut themes, &theme);
    }
    themes.sort_by(|a: &Theme, b: &Theme| b.usd.total_cmp(&a.usd));
    for theme in &mut themes {
        theme
            .subs
            .sort_by(|a: &ThemeSub, b: &ThemeSub| b.usd.total_cmp(&a.usd));
    }

    let mut runs: Vec<OwnRunSum> = Vec::new();
    for run in receipts
        .iter()
        .flat_map(|receipt: &ConsumptionReceipt| receipt.own_runs.iter())
        .chain(loose.iter())
    {
        merge_run(&mut runs, run);
    }

    let opus_usd: f64 = receipts
        .iter()
        .map(|receipt: &ConsumptionReceipt| receipt.usd * opus_share_of(&receipt.models))
        .sum();
    Ok(ImplementationConsumption {
        implementation_id: implementation_id.to_owned(),
        usd,
        calls: receipts
            .iter()
            .map(|receipt: &ConsumptionReceipt| receipt.calls)
            .sum(),
        opus_share: if usd > 0.0 { opus_usd / usd } else { 0.0 },
        stages: stage_sums(&stations),
        stations,
        themes,
        own_runs: runs,
    })
}

fn opus_share_of(models: &[ModelShare]) -> f64 {
    models
        .iter()
        .filter(|share: &&ModelShare| model_family(&share.model) == OPUS_FAMILY)
        .map(|share: &ModelShare| share.share)
        .sum()
}

/// Die Zeile einer Station und, wenn ihr Verlauf lesbar war, ihr Beleg.
fn station_line(
    database: &Database,
    phase: &PhaseRow,
    station: &StationRow,
) -> (StationConsumption, Option<ConsumptionReceipt>) {
    let mut line = StationConsumption {
        station_id: station.id.clone(),
        phase_key: phase.key.clone(),
        phase_title: phase.title.clone(),
        stage: station.stage.clone(),
        session_id: station.session_id.clone(),
        session_number: None,
        state: STATE_NOT_STARTED.to_owned(),
        model: None,
        calls: 0,
        usd: 0.0,
        start_context: 0,
        peak_context: 0,
        compactions: 0,
        rewrites: 0,
        top_theme: None,
        top_theme_share: 0.0,
        vs_stage: None,
        vs_stage_median_usd: None,
        vs_stage_n: None,
        vs_stage_high: false,
    };
    let Some(session_id) = station.session_id.as_deref() else {
        return (line, None);
    };
    let found = database
        .with(|connection| rows::mode_and_number(connection, session_id))
        .ok()
        .flatten();
    if let Some((mode, number)) = found {
        line.session_number = Some(number);
        if mode != MODE_CLAUDE {
            line.state = STATE_NOT_CLAUDE.to_owned();
            return (line, None);
        }
    }
    let receipt =
        transcript_of(session_id).and_then(|_| receipt_for_session(database, session_id).ok());
    let Some(receipt) = receipt else {
        line.state = STATE_NO_TRANSCRIPT.to_owned();
        return (line, None);
    };
    line.state = STATE_DONE.to_owned();
    line.model = receipt.models.first().map(|share: &ModelShare| {
        share
            .model
            .strip_prefix("claude-")
            .unwrap_or(&share.model)
            .to_owned()
    });
    line.calls = receipt.calls;
    line.usd = receipt.usd;
    line.start_context = receipt.start_context;
    line.peak_context = receipt.peak_context;
    line.compactions = u32::try_from(receipt.compactions.len()).unwrap_or(u32::MAX);
    line.rewrites = u32::try_from(receipt.rewrites.len()).unwrap_or(u32::MAX);
    if let Some(top) = receipt
        .themes
        .iter()
        .max_by(|a: &&Theme, b: &&Theme| a.usd.total_cmp(&b.usd))
    {
        line.top_theme = Some(top.name.clone());
        line.top_theme_share = if receipt.usd > 0.0 {
            top.usd / receipt.usd
        } else {
            0.0
        };
    }
    if let Some(compared) = receipt
        .comparison
        .iter()
        .find(|compared| compared.metric == USD_METRIC)
        && compared.median > 0.0
    {
        line.vs_stage = Some(receipt.usd / compared.median - 1.0);
        line.vs_stage_median_usd = Some(compared.median);
        line.vs_stage_n = Some(compared.n);
        line.vs_stage_high = compared.high;
    }
    (line, Some(receipt))
}

fn merge_theme(target: &mut Vec<Theme>, theme: &Theme) {
    let index = match target
        .iter()
        .position(|existing: &Theme| existing.name == theme.name)
    {
        Some(index) => index,
        None => {
            target.push(Theme {
                name: theme.name.clone(),
                usd: 0.0,
                tokens: 0,
                subs: Vec::new(),
            });
            target.len() - 1
        }
    };
    let merged = &mut target[index];
    merged.usd += theme.usd;
    merged.tokens = merged.tokens.saturating_add(theme.tokens);
    for sub in &theme.subs {
        let position = match merged
            .subs
            .iter()
            .position(|existing: &ThemeSub| existing.name == sub.name)
        {
            Some(position) => position,
            None => {
                merged.subs.push(ThemeSub {
                    name: sub.name.clone(),
                    usd: 0.0,
                    tokens: 0,
                    calls: 0,
                    items: Vec::new(),
                    more: 0,
                });
                merged.subs.len() - 1
            }
        };
        let target_sub = &mut merged.subs[position];
        target_sub.usd += sub.usd;
        target_sub.tokens = target_sub.tokens.saturating_add(sub.tokens);
        target_sub.calls = target_sub.calls.saturating_add(sub.calls);
    }
}

/// Läufe zusammenführen nach (Zweck, Modell); ohne Betrag bleibt der Betrag leer, solange keiner
/// der Läufe einen hat.
fn merge_run(target: &mut Vec<OwnRunSum>, run: &OwnRunSum) {
    match target.iter_mut().find(|existing: &&mut OwnRunSum| {
        existing.purpose == run.purpose && existing.model == run.model
    }) {
        Some(existing) => {
            existing.runs = existing.runs.saturating_add(run.runs);
            existing.tokens = existing.tokens.saturating_add(run.tokens);
            existing.usd = match (existing.usd, run.usd) {
                (None, None) => None,
                (a, b) => Some(a.unwrap_or(0.0) + b.unwrap_or(0.0)),
            };
        }
        None => target.push(run.clone()),
    }
}

fn stage_sums(stations: &[StationConsumption]) -> Vec<StageSum> {
    let mut sums: Vec<StageSum> = Vec::new();
    let mut index_of: HashMap<&str, usize> = HashMap::new();
    for station in stations
        .iter()
        .filter(|station: &&StationConsumption| station.state == STATE_DONE)
    {
        let index = *index_of.entry(&station.stage).or_insert_with(|| {
            sums.push(StageSum {
                stage: station.stage.clone(),
                stations: 0,
                calls: 0,
                usd: 0.0,
            });
            sums.len() - 1
        });
        let sum = &mut sums[index];
        sum.stations += 1;
        sum.calls = sum.calls.saturating_add(station.calls);
        sum.usd += station.usd;
    }
    sums
}
