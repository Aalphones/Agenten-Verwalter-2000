//! Verbrauchsdateien für den Vorhaben-Retro-Lauf.
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io;
use std::path::Path;

use super::cache::ConsumptionCache;
use super::compare;
use super::model::{ConsumptionReceipt, MarkEffect, OwnRunSum};
use super::render;
use crate::db::{Database, consumption as rows, own_runs};
use crate::error::CommandError;

const OVERVIEW_FILE: &str = "verbrauch.md";
const SESSION_FILE_PREFIX: &str = "verbrauch-";
const SESSION_FILE_EXTENSION: &str = ".md";
const MARK_RANGE_DAYS: u32 = 30;
const STATIONS_STAGE: &str = "stations";
const SKILLS_THEME: &str = "Anweisungen & Skills";
const SKILL_SUB_PREFIX: &str = "Skill ";
const CURRENCY_METRIC: &str = "usd";
const START_METRIC: &str = "start";

pub struct RetroConsumptionTarget {
    pub label: String,
    pub session_id: String,
    pub name: String,
    pub model: String,
}

struct RetroConsumptionEntry {
    target: RetroConsumptionTarget,
    receipt: Option<ConsumptionReceipt>,
    error: Option<String>,
}

#[derive(Default)]
struct SkillAggregate {
    sessions: HashSet<String>,
    loads: u32,
    tokens: u64,
    usd: f64,
}

#[derive(Default)]
struct ReadAggregate {
    sessions: HashSet<String>,
    name: String,
    count: u32,
    tokens: u64,
    usd: f64,
}

pub fn write_files(
    database: &Database,
    project_id: &str,
    targets: Vec<RetroConsumptionTarget>,
    folder: &Path,
    cache: &ConsumptionCache,
) -> Result<(), CommandError> {
    let mut entries: Vec<RetroConsumptionEntry> = Vec::with_capacity(targets.len());
    for target in targets {
        match crate::consumption::receipt_for_session_cached(database, &target.session_id, cache) {
            Ok(receipt) => {
                let path = folder.join(format!(
                    "{SESSION_FILE_PREFIX}{}{SESSION_FILE_EXTENSION}",
                    target.label
                ));
                fs::write(
                    path,
                    render::render_markdown(&receipt, render::Detail::Full),
                )
                .map_err(write_error)?;
                entries.push(RetroConsumptionEntry {
                    target,
                    receipt: Some(receipt),
                    error: None,
                });
            }
            Err(error) => entries.push(RetroConsumptionEntry {
                target,
                receipt: None,
                error: Some(error),
            }),
        }
    }

    let since_14 = crate::commands::consumption::now_millis() - 14.0 * 86_400_000.0;
    let (summaries, marks, runs, quota_samples) = database.with(|connection| {
        let summaries = rows::load_summaries(connection)?;
        let marks = rows::list_marks(connection)?;
        let runs = own_runs::sums_for_project(connection, project_id)?;
        let quota_samples = crate::db::quota::samples_since(connection, since_14)?;
        Ok((summaries, marks, runs, quota_samples))
    })?;
    let now = crate::commands::consumption::now_millis();
    let filter = super::model::CompareFilter {
        range_days: Some(MARK_RANGE_DAYS),
        stage: STATIONS_STAGE.to_owned(),
        model_family: None,
    };
    let comparison = compare::compare(&summaries, &marks, &filter, now);
    let quota = super::quota::render_quota(
        &super::quota::quota_windows(&quota_samples, &summaries),
        14,
        4000,
    );
    let inventory = super::rules::rule_inventory(&summaries, &[], 30, now);
    fs::write(
        folder.join(OVERVIEW_FILE),
        render_retro_overview(&entries, &comparison.marks, &runs, &quota, &inventory),
    )
    .map_err(write_error)?;
    Ok(())
}

fn write_error(error: io::Error) -> CommandError {
    CommandError::Internal(format!("Retro nicht geschrieben: {error}"))
}

fn render_retro_overview(
    entries: &[RetroConsumptionEntry],
    marks: &[MarkEffect],
    runs: &[OwnRunSum],
    quota: &str,
    inventory: &super::model::RuleInventory,
) -> String {
    let mut out = String::new();
    out.push_str("# Verbrauch des Vorhabens\n\n");
    out.push_str("| N | Session | Stufe | Modell | Aufrufe | Betrag | Start | Spitze | Größtes Thema | ggü. Stufe |\n");
    out.push_str("|---:|---|---|---|---:|---:|---:|---:|---|---|\n");

    let mut themes: BTreeMap<String, f64> = BTreeMap::new();
    let mut skills: BTreeMap<String, SkillAggregate> = BTreeMap::new();
    let mut reads: BTreeMap<String, ReadAggregate> = BTreeMap::new();
    let mut total_usd = 0.0;
    for entry in entries {
        let Some(receipt) = &entry.receipt else {
            continue;
        };
        total_usd += receipt.usd;
        for theme in &receipt.themes {
            *themes.entry(theme.name.clone()).or_default() += theme.usd;
            if theme.name == SKILLS_THEME {
                for sub in &theme.subs {
                    let Some(name) = sub.name.strip_prefix(SKILL_SUB_PREFIX) else {
                        continue;
                    };
                    let aggregate = skills.entry(name.to_owned()).or_default();
                    aggregate.sessions.insert(entry.target.session_id.clone());
                    aggregate.loads = aggregate.loads.saturating_add(sub.calls);
                    aggregate.tokens += u64::from(sub.tokens);
                    aggregate.usd += sub.usd;
                }
            }
        }
        for read in &receipt.repeated {
            let aggregate = reads.entry(read.path.clone()).or_default();
            aggregate.sessions.insert(entry.target.session_id.clone());
            aggregate.name.clone_from(&read.name);
            aggregate.count = aggregate.count.saturating_add(read.count);
            aggregate.tokens += u64::from(read.tokens);
            aggregate.usd += read.usd;
        }
    }

    for entry in entries {
        if let Some(receipt) = &entry.receipt {
            let most_expensive = receipt
                .themes
                .iter()
                .max_by(|left, right| left.usd.total_cmp(&right.usd));
            let comparison = receipt
                .comparison
                .iter()
                .find(|line| line.metric == CURRENCY_METRIC)
                .map_or("—", |line| {
                    if line.high {
                        "über dem Üblichen"
                    } else {
                        "im üblichen Bereich"
                    }
                });
            let model = receipt
                .models
                .first()
                .map_or(entry.target.model.as_str(), |share| share.model.as_str());
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                entry.target.label,
                table_cell(&entry.target.name),
                table_cell(&receipt.stage),
                table_cell(model),
                receipt.calls,
                render::format_usd(receipt.usd),
                render::format_tokens(receipt.start_context),
                render::format_tokens(receipt.peak_context),
                most_expensive.map_or("—", |theme| theme.name.as_str()),
                comparison,
            ));
        } else {
            out.push_str(&format!(
                "| {} | {} | — | {} | — | — | — | — | — | — |\n",
                entry.target.label,
                table_cell(&entry.target.name),
                table_cell(&entry.target.model),
            ));
        }
    }

    out.push_str("\n## Themen über alle Sessions\n\n");
    for (name, usd) in sorted_totals(themes) {
        out.push_str(&format!(
            "- {}: {} · {}\n",
            name,
            render::format_percent(render::share_of(usd, total_usd)),
            render::format_usd(usd),
        ));
    }
    out.push_str("\n## Skills über alle Sessions\n\n");
    for (name, aggregate) in skills {
        let tokens_per_load = if aggregate.loads > 0 {
            aggregate.tokens / u64::from(aggregate.loads)
        } else {
            0
        };
        out.push_str(&format!(
            "- {name}: {} Sessions · {} Ladungen · {} Tokens je Ladung · {} samt Mitschleppen\n",
            aggregate.sessions.len(),
            aggregate.loads,
            render::format_tokens(u32::try_from(tokens_per_load).unwrap_or(u32::MAX)),
            render::format_usd(aggregate.usd),
        ));
    }
    out.push_str("\n## In mindestens zwei Sessions gelesen\n\n");
    for (path, aggregate) in reads {
        if aggregate.sessions.len() < 2 {
            continue;
        }
        out.push_str(&format!(
            "- {} ({path}): {} Sessions · {} Lesevorgänge · {} Tokens · {}\n",
            aggregate.name,
            aggregate.sessions.len(),
            aggregate.count,
            render::format_tokens(u32::try_from(aggregate.tokens).unwrap_or(u32::MAX)),
            render::format_usd(aggregate.usd),
        ));
    }
    out.push_str("\n## Läufe des Verwalters\n\n");
    for run in runs {
        out.push_str(&format!(
            "- {} ({}): {} Läufe · {} Tokens · {}\n",
            run.purpose,
            run.model,
            run.runs,
            render::format_tokens(run.tokens),
            run.usd
                .map_or_else(|| "ohne Betrag".to_owned(), render::format_usd),
        ));
    }
    out.push_str("\n## Marken der letzten 30 Tage\n\n");
    for mark in marks {
        out.push_str(&format!("- {} · {} ({})", mark.date, mark.label, mark.kind));
        for effect in mark
            .effects
            .iter()
            .filter(|effect| effect.metric == CURRENCY_METRIC || effect.metric == START_METRIC)
        {
            let change = effect.delta.map_or_else(
                || "zu wenig Werte".to_owned(),
                |delta| format!("{} Veränderung", render::format_percent(delta)),
            );
            out.push_str(&format!(
                " · {}: {} davor, {} danach, {change}",
                effect.metric, effect.before_n, effect.after_n,
            ));
        }
        out.push('\n');
    }
    out.push('\n');
    out.push_str(quota);
    out.push_str("\n## Regeldateien\n\n| Datei | Ladungen | Tokens/Ladung | Kosten mit Mitschleppen | Anteil |\n|---|---:|---:|---:|---:|\n");
    for item in inventory.costs.iter().take(10) {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            table_cell(&item.key),
            item.loads,
            item.tokens_per_load,
            render::format_usd(item.usd),
            render::format_percent(item.share)
        ));
    }
    let errors: Vec<&RetroConsumptionEntry> = entries
        .iter()
        .filter(|entry| entry.error.is_some())
        .collect();
    if !errors.is_empty() {
        out.push_str("\n## Nicht berechnet\n\n");
        for entry in errors {
            let error = entry.error.as_deref().unwrap_or_default();
            out.push_str(&format!(
                "- #{} {}: {}\n",
                entry.target.label,
                table_cell(&entry.target.name),
                one_line(error),
            ));
        }
    }
    out.push_str("\n## Methode\n\n");
    out.push_str("Die Beträge sind API-Gegenwerte aus den Session-Transkripten. Themen, Skills und wiederholt gelesene Dateien werden über die berechneten Sessions summiert; fehlende oder nicht lesbare Verläufe stehen oben als Fehler. Der Vergleich der Marken nutzt alle Stationen und misst Medianwerte der sieben Tage davor und danach; weniger als drei Sessions je Seite gelten als zu wenig.\n");
    out
}

fn sorted_totals(totals: BTreeMap<String, f64>) -> Vec<(String, f64)> {
    let mut values: Vec<(String, f64)> = totals.into_iter().collect();
    values.sort_by(|left, right| right.1.total_cmp(&left.1));
    values
}

fn table_cell(value: &str) -> String {
    value.replace('|', "\\|").replace(['\r', '\n'], " ")
}

fn one_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
