//! Rechnet aus einem Transkript den `ConsumptionReceipt`: Kopfzahlen, Themenbaum, teuerste Blöcke,
//! Unteragenten.
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::STAGE_SESSION;
use super::attribute::{Attribution, RewriteRaw, attribute, carried, last_calls_of_epochs};
use super::classify::{
    SUB_AGENT_OWN_CALLS, SUB_SEARCH, THEME_AGENTS, THEME_OWN_RUNS, THEME_READ, THEME_REWRITE,
    THEME_RULES, THEME_SHOTS, THEME_UNASSIGNED, file_name,
};
use super::model::{
    Billing, CallPoint, ConsumptionReceipt, ModelShare, OwnRunSum, ReceiptBlock, ReceiptItem,
    RepeatedRead, Rewrite, SubagentReceipt, Theme, ThemeSub,
};
use super::summary::{CallCost, SummaryParts, parts_of};
use super::transcript::{Block, Call, Origin, Parsed, parse};
use super::weights::{
    WEIGHT_INPUT, WEIGHT_OUTPUT, WEIGHT_READ, WEIGHT_WRITE_1H, WEIGHT_WRITE_5M, fallback_factor,
};
use crate::db::{Database, own_runs};

const MAX_ITEMS_PER_SUB: usize = 40;
const TOP_BLOCKS: usize = 25;
const MAX_REPEATED: usize = 15;
const SKILL_FILE_LABEL: &str = "SKILL.md";
const PAUSE_REASON_KEY: &str = "nach Pause (Cache abgelaufen)";
const MODEL_PREFIX: &str = "claude-";
const SUBAGENT_DIRECTORY: &str = "subagents";
const SUBAGENT_FILE_PREFIX: &str = "agent-";
const TRANSCRIPT_SUFFIX: &str = ".jsonl";
const META_SUFFIX: &str = ".meta.json";

/// Kosten und Gewicht eines Verlaufs, unabhängig von der Verteilung auf Blöcke.
struct Head {
    total_units: f64,
    /// Modell und Einheiten, in der Reihenfolge des ersten Auftretens.
    model_units: Vec<(String, f64)>,
    usd: f64,
    /// Mindestens ein Modell ohne `cost-state`: der Betrag rechnet mit dem Ersatzfaktor.
    estimated: bool,
}

fn head_of(parsed: &Parsed) -> Head {
    let mut head = Head {
        total_units: 0.0,
        model_units: Vec::new(),
        usd: 0.0,
        estimated: false,
    };
    for call in &parsed.calls {
        let units = call.usage.weighted_units();
        head.total_units += units;
        match head
            .model_units
            .iter_mut()
            .find(|(model, _): &&mut (String, f64)| *model == call.model)
        {
            Some((_, sum)) => *sum += units,
            None => head.model_units.push((call.model.clone(), units)),
        }
        let measured = parsed
            .factors
            .get(&call.model)
            .copied()
            .filter(|factor: &f64| *factor != 0.0);
        head.estimated |= measured.is_none();
        head.usd += units * measured.unwrap_or_else(|| fallback_factor(&call.model));
    }
    head
}

pub fn build(path: &Path) -> io::Result<ConsumptionReceipt> {
    build_with_parts(path).map(|(receipt, _): (ConsumptionReceipt, SummaryParts)| receipt)
}

/// Der Beleg und die Rohwerte für die Kennzahlen-Zeile (Skill-Ladungen, Grundlast-Teile).
pub fn build_with_parts(path: &Path) -> io::Result<(ConsumptionReceipt, SummaryParts)> {
    let mut parsed = parse(path)?;
    let head = head_of(&parsed);
    let attribution = attribute(&parsed.calls, &mut parsed.blocks);
    let parts = parts_of(&parsed);
    let subagents = read_subagents(path);
    let subagent_usd: f64 = subagents
        .iter()
        .map(|sub: &SubagentRun| sub.receipt.usd)
        .sum();
    let dollars_per_unit = if head.total_units > 0.0 {
        head.usd / head.total_units
    } else {
        0.0
    };
    let money = Money {
        per_unit: dollars_per_unit,
    };
    let last_calls = last_calls_of_epochs(&parsed.calls);
    let carried_of = |block: &Block| to_u32(carried(block, &parsed.calls, &last_calls) as f64);
    let mut parts = parts;
    for call in &parsed.calls {
        let factor = parsed
            .factors
            .get(&call.model)
            .copied()
            .filter(|v| *v != 0.0)
            .unwrap_or_else(|| fallback_factor(&call.model));
        let at = (call.at / 600_000.0).floor() * 600_000.0;
        let call_usd = call.usage.weighted_units() * factor;
        *parts.usd_buckets.entry(format!("{at:.0}")).or_default() += call_usd;
        parts.call_costs.push(CallCost {
            at: call.at,
            usd: call_usd,
        });
    }
    for block in &parsed.blocks {
        let skill = block
            .sub
            .strip_prefix("Skill ")
            .map(|name| format!("Skill:{name}"));
        let raw_path = if block.detail.contains('/') || block.detail.contains('\\') {
            &block.detail
        } else {
            &block.label
        };
        let text = raw_path.replace('\\', "/");
        let lower = text.to_lowercase();
        let searchable = format!("/{lower}");
        let key = skill.or_else(|| {
            if block.is_base && block.sub == "Anweisungen" {
                return Some(format!("Grundlast:{}", block.label));
            }
            let is_rule = searchable.contains("/.claude/skills/")
                || searchable.contains("/knowledge/topics/")
                || searchable.contains("/docs/conventions/")
                || ["agents.md", "claude.md", "state.md"]
                    .iter()
                    .any(|name| lower.ends_with(name));
            is_rule.then(|| lower.trim().to_owned())
        });
        if let Some(key) = key {
            let entry = parts.rule_files.entry(key).or_default();
            entry.0 = entry.0.saturating_add(1);
            entry.1 = entry.1.max(to_u32(block.chars as f64));
            entry.2 += money.usd(block.units() + f64::from(carried_of(block)) * 1.25);
        }
    }
    let themes = build_themes(
        &parsed.blocks,
        &attribution,
        &subagents,
        &money,
        &carried_of,
    );
    let calls = &parsed.calls;
    let receipt = ConsumptionReceipt {
        session_id: path
            .file_stem()
            .map(|stem: &std::ffi::OsStr| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
        calls: to_u32(calls.len() as f64),
        usd: head.usd + subagent_usd,
        usd_estimated: head.estimated || subagents.iter().any(|sub: &SubagentRun| sub.estimated),
        models: model_shares(&head),
        start_context: calls.first().map_or(0, |call: &Call| to_u32(call.context)),
        peak_context: to_u32(
            calls
                .iter()
                .map(|call: &Call| call.context)
                .fold(0.0, f64::max),
        ),
        base_tokens: to_u32(
            parsed
                .blocks
                .iter()
                .filter(|block: &&Block| block.is_base)
                .map(|block: &Block| block.tokens)
                .sum(),
        ),
        billing: billing_of(calls, &money),
        thinking_share: thinking_share(calls),
        compactions: parsed.compactions.clone(),
        rewrites: attribution
            .rewrites
            .iter()
            .map(|rewrite: &RewriteRaw| Rewrite {
                at_call: to_u32(rewrite.at_call as f64),
                tokens: to_u32(rewrite.tokens),
                usd: money.usd(rewrite.units),
                reason: rewrite.reason.clone(),
            })
            .collect(),
        curve: calls
            .iter()
            .map(|call: &Call| CallPoint {
                index: to_u32(call.index as f64),
                context: to_u32(call.context),
                usd: money.usd(call.usage.weighted_units()),
                model: call
                    .model
                    .strip_prefix(MODEL_PREFIX)
                    .unwrap_or(&call.model)
                    .to_string(),
            })
            .collect(),
        themes,
        top: top_blocks(&parsed.blocks, &money, &carried_of),
        repeated: repeated_reads(&parsed.blocks, &money),
        subagents: subagents
            .into_iter()
            .map(|sub: SubagentRun| sub.receipt)
            .collect(),
        own_runs: Vec::new(),
        comparison: Vec::new(),
        stage: STAGE_SESSION.to_string(),
        first_call_at: parsed.first_at.unwrap_or(0.0),
        computed_at: now_millis(),
        transcript_bytes: fs::metadata(path)?.len(),
    };
    Ok((receipt, parts))
}

pub fn receipt_from_transcript_with_own_runs(
    database: &Database,
    path: &Path,
    session_id: &str,
) -> Result<ConsumptionReceipt, String> {
    let mut receipt = build(path).map_err(|error| error.to_string())?;
    add_own_runs_of_session(database, &mut receipt, session_id)?;
    Ok(receipt)
}

/// Hängt die Läufe des Verwalters zu dieser Session an den Beleg.
pub fn add_own_runs_of_session(
    database: &Database,
    receipt: &mut ConsumptionReceipt,
    session_id: &str,
) -> Result<(), String> {
    let runs = database
        .with(|connection| own_runs::sums_for_session(connection, session_id))
        .map_err(|error| error.to_string())?;
    add_own_runs(receipt, runs);
    Ok(())
}

fn add_own_runs(receipt: &mut ConsumptionReceipt, runs: Vec<OwnRunSum>) {
    if runs.is_empty() {
        return;
    }
    let theme = own_runs_theme(&runs);
    receipt.usd += theme.usd;
    receipt.own_runs = runs;
    receipt.themes.push(theme);
}

/// Das Thema „Läufe des Verwalters“ mit einer Untergruppe je Zweck.
pub fn own_runs_theme(runs: &[OwnRunSum]) -> Theme {
    let mut subs: Vec<ThemeSub> = Vec::new();
    for run in runs {
        let run = run.clone();
        let name = own_run_purpose_name(&run.purpose).to_owned();
        let sub_index = match subs.iter().position(|sub: &ThemeSub| sub.name == name) {
            Some(index) => index,
            None => {
                subs.push(ThemeSub {
                    name,
                    usd: 0.0,
                    tokens: 0,
                    calls: 0,
                    items: Vec::new(),
                    more: 0,
                });
                subs.len() - 1
            }
        };
        let sub = &mut subs[sub_index];
        sub.usd += run.usd.unwrap_or_default();
        sub.tokens = sub.tokens.saturating_add(run.tokens);
        sub.calls = sub.calls.saturating_add(run.runs);
        sub.items.push(ReceiptItem {
            label: run.model,
            detail: format!("{} Läufe", run.runs),
            calls: run.runs,
            tokens: run.tokens,
            at_call: 0,
            carried: 0,
            usd: run.usd.unwrap_or_default(),
        });
    }
    let tokens = subs
        .iter()
        .map(|sub: &ThemeSub| sub.tokens)
        .fold(0_u32, u32::saturating_add);
    let usd: f64 = subs.iter().map(|sub: &ThemeSub| sub.usd).sum();
    Theme {
        name: THEME_OWN_RUNS.to_owned(),
        usd,
        tokens,
        subs,
    }
}

fn own_run_purpose_name(purpose: &str) -> &str {
    match purpose {
        "report_tidy" => "Review-Bericht ordnen",
        "report_summary" => "Bericht-Fazit",
        "tldr_session" => "TL;DR Session",
        "tldr_project" => "TL;DR Vorhaben",
        "title" => "Titel",
        "commit_message" => "Commit-Vorschlag",
        "mini_retro" => "Mini-Retro",
        "tool_retro" => "Werkzeug-Retro",
        "side_question" => "Nebenfrage",
        _ => purpose,
    }
}

/// Rechnet Gewichts-Einheiten in Dollar um: der Betrag des Hauptverlaufs verteilt sich nach Einheiten.
struct Money {
    per_unit: f64,
}

impl Money {
    fn usd(&self, units: f64) -> f64 {
        units * self.per_unit
    }
}

fn model_shares(head: &Head) -> Vec<ModelShare> {
    let mut shares: Vec<ModelShare> = head
        .model_units
        .iter()
        .map(|(model, units): &(String, f64)| ModelShare {
            model: model.clone(),
            share: if head.total_units > 0.0 {
                units / head.total_units
            } else {
                0.0
            },
        })
        .collect();
    shares.sort_by(|left: &ModelShare, right: &ModelShare| right.share.total_cmp(&left.share));
    shares
}

fn billing_of(calls: &[Call], money: &Money) -> Billing {
    let sum = |weigh: &dyn Fn(&Call) -> f64| calls.iter().map(weigh).sum::<f64>();
    Billing {
        read: money.usd(sum(&|call: &Call| call.usage.read * WEIGHT_READ)),
        write: money.usd(sum(&|call: &Call| {
            call.usage.write_1h * WEIGHT_WRITE_1H + call.usage.write_5m * WEIGHT_WRITE_5M
        })),
        input: money.usd(sum(&|call: &Call| call.usage.input * WEIGHT_INPUT)),
        output: money.usd(sum(&|call: &Call| call.usage.output * WEIGHT_OUTPUT)),
    }
}

fn thinking_share(calls: &[Call]) -> f64 {
    let thinking: f64 = calls.iter().map(|call: &Call| call.usage.thinking).sum();
    let output: f64 = calls.iter().map(|call: &Call| call.usage.output).sum();
    thinking / output.max(1.0)
}

struct ItemSum {
    label: String,
    detail: String,
    calls: u32,
    tokens: f64,
    units: f64,
    at_call: usize,
    carried: u32,
}

struct SubGroup<'a> {
    name: &'a str,
    blocks: Vec<&'a Block>,
}

struct ThemeGroup<'a> {
    name: &'a str,
    subs: Vec<SubGroup<'a>>,
}

fn group_blocks(blocks: &[Block]) -> Vec<ThemeGroup<'_>> {
    let mut themes: Vec<ThemeGroup> = Vec::new();
    for block in blocks {
        let theme_index = match themes
            .iter()
            .position(|theme: &ThemeGroup| theme.name == block.theme)
        {
            Some(index) => index,
            None => {
                themes.push(ThemeGroup {
                    name: &block.theme,
                    subs: Vec::new(),
                });
                themes.len() - 1
            }
        };
        let subs = &mut themes[theme_index].subs;
        match subs
            .iter_mut()
            .find(|sub: &&mut SubGroup| sub.name == block.sub)
        {
            Some(sub) => sub.blocks.push(block),
            None => subs.push(SubGroup {
                name: &block.sub,
                blocks: vec![block],
            }),
        }
    }
    themes
}

fn build_themes(
    blocks: &[Block],
    attribution: &Attribution,
    subagents: &[SubagentRun],
    money: &Money,
    carried_of: &dyn Fn(&Block) -> u32,
) -> Vec<Theme> {
    let mut themes: Vec<Theme> = group_blocks(blocks)
        .into_iter()
        .map(|group: ThemeGroup| theme_of(&group, money, carried_of))
        .collect();
    if !attribution.rewrites.is_empty() {
        themes.push(rewrite_theme(&attribution.rewrites, money));
    }
    if !subagents.is_empty() {
        add_subagents(&mut themes, subagents);
    }
    if attribution.orphan_units > 0.0 {
        themes.push(Theme {
            name: THEME_UNASSIGNED.to_string(),
            usd: money.usd(attribution.orphan_units),
            tokens: 0,
            subs: Vec::new(),
        });
    }
    themes.sort_by(|left: &Theme, right: &Theme| right.usd.total_cmp(&left.usd));
    themes
}

fn theme_of(group: &ThemeGroup, money: &Money, carried_of: &dyn Fn(&Block) -> u32) -> Theme {
    let mut subs: Vec<ThemeSub> = group
        .subs
        .iter()
        .map(|sub: &SubGroup| sub_of(sub, money, carried_of))
        .collect();
    subs.sort_by(|left: &ThemeSub, right: &ThemeSub| right.usd.total_cmp(&left.usd));
    Theme {
        name: group.name.to_string(),
        usd: subs.iter().map(|sub: &ThemeSub| sub.usd).sum(),
        tokens: subs.iter().map(|sub: &ThemeSub| sub.tokens).sum(),
        subs,
    }
}

fn sub_of(sub: &SubGroup, money: &Money, carried_of: &dyn Fn(&Block) -> u32) -> ThemeSub {
    let mut sums: Vec<ItemSum> = Vec::new();
    let mut index_of: HashMap<(&str, &str), usize> = HashMap::new();
    for block in &sub.blocks {
        let key = (block.label.as_str(), block.detail.as_str());
        let index = *index_of.entry(key).or_insert_with(|| {
            sums.push(ItemSum {
                label: block.label.clone(),
                detail: block.detail.clone(),
                calls: 0,
                tokens: 0.0,
                units: 0.0,
                at_call: block.at_call,
                carried: carried_of(block),
            });
            sums.len() - 1
        });
        let sum = &mut sums[index];
        // Ein Werkzeug-Ergebnis zählt nicht als eigener Aufruf.
        if block.origin != Origin::Result {
            sum.calls += 1;
        }
        sum.tokens += block.tokens;
        sum.units += block.units();
    }
    sums.sort_by(|left: &ItemSum, right: &ItemSum| right.units.total_cmp(&left.units));
    let items: Vec<ReceiptItem> = sums
        .iter()
        .map(|sum: &ItemSum| ReceiptItem {
            label: sum.label.clone(),
            detail: sum.detail.clone(),
            calls: sum.calls,
            tokens: to_u32(sum.tokens),
            at_call: to_u32(sum.at_call as f64),
            carried: sum.carried,
            usd: money.usd(sum.units),
        })
        .collect();
    ThemeSub {
        name: sub.name.to_string(),
        usd: items.iter().map(|item: &ReceiptItem| item.usd).sum(),
        tokens: items.iter().map(|item: &ReceiptItem| item.tokens).sum(),
        calls: items.iter().map(|item: &ReceiptItem| item.calls).sum(),
        more: to_u32(items.len().saturating_sub(MAX_ITEMS_PER_SUB) as f64),
        items: items.into_iter().take(MAX_ITEMS_PER_SUB).collect(),
    }
}

fn rewrite_theme(rewrites: &[RewriteRaw], money: &Money) -> Theme {
    let mut by_reason: Vec<(String, Vec<&RewriteRaw>)> = Vec::new();
    for rewrite in rewrites {
        let key = if rewrite.reason.contains("Pause") {
            PAUSE_REASON_KEY.to_string()
        } else {
            rewrite.reason.clone()
        };
        match by_reason
            .iter_mut()
            .find(|(existing, _): &&mut (String, Vec<&RewriteRaw>)| *existing == key)
        {
            Some((_, group)) => group.push(rewrite),
            None => by_reason.push((key, vec![rewrite])),
        }
    }
    let subs: Vec<ThemeSub> = by_reason
        .iter()
        .map(|(name, group): &(String, Vec<&RewriteRaw>)| ThemeSub {
            name: name.clone(),
            usd: money.usd(
                group
                    .iter()
                    .map(|rewrite: &&RewriteRaw| rewrite.units)
                    .sum(),
            ),
            tokens: to_u32(
                group
                    .iter()
                    .map(|rewrite: &&RewriteRaw| rewrite.tokens)
                    .sum(),
            ),
            calls: to_u32(group.len() as f64),
            items: group
                .iter()
                .map(|rewrite: &&RewriteRaw| ReceiptItem {
                    label: format!("Aufruf #{} {}", rewrite.at_call, rewrite.reason),
                    detail: String::new(),
                    calls: 1,
                    tokens: to_u32(rewrite.tokens),
                    at_call: to_u32(rewrite.at_call as f64),
                    carried: 0,
                    usd: money.usd(rewrite.units),
                })
                .collect(),
            more: 0,
        })
        .collect();
    Theme {
        name: THEME_REWRITE.to_string(),
        usd: money.usd(
            rewrites
                .iter()
                .map(|rewrite: &RewriteRaw| rewrite.units)
                .sum(),
        ),
        tokens: subs.iter().map(|sub: &ThemeSub| sub.tokens).sum(),
        subs,
    }
}

/// Die eigenen Aufrufe der Unteragenten stehen als Untergruppe im Thema „Unteragenten“.
fn add_subagents(themes: &mut Vec<Theme>, subagents: &[SubagentRun]) {
    let position = match themes
        .iter()
        .position(|theme: &Theme| theme.name == THEME_AGENTS)
    {
        Some(position) => position,
        None => {
            themes.push(Theme {
                name: THEME_AGENTS.to_string(),
                usd: 0.0,
                tokens: 0,
                subs: Vec::new(),
            });
            themes.len() - 1
        }
    };
    let items: Vec<ReceiptItem> = subagents
        .iter()
        .map(|sub: &SubagentRun| ReceiptItem {
            label: if sub.receipt.description.is_empty() {
                sub.receipt.agent_type.clone()
            } else {
                sub.receipt.description.clone()
            },
            detail: format!("{} · {}", sub.receipt.agent_type, sub.receipt.model),
            calls: 1,
            tokens: sub.receipt.peak_context,
            at_call: 0,
            carried: 0,
            usd: sub.receipt.usd,
        })
        .collect();
    let theme = &mut themes[position];
    theme.subs.push(ThemeSub {
        name: SUB_AGENT_OWN_CALLS.to_string(),
        usd: items.iter().map(|item: &ReceiptItem| item.usd).sum(),
        tokens: 0,
        calls: subagents
            .iter()
            .map(|sub: &SubagentRun| sub.receipt.calls)
            .sum(),
        items,
        more: 0,
    });
    theme.usd = theme.subs.iter().map(|sub: &ThemeSub| sub.usd).sum();
    theme
        .subs
        .sort_by(|left: &ThemeSub, right: &ThemeSub| right.usd.total_cmp(&left.usd));
}

fn top_blocks(
    blocks: &[Block],
    money: &Money,
    carried_of: &dyn Fn(&Block) -> u32,
) -> Vec<ReceiptBlock> {
    let mut ranked: Vec<&Block> = blocks.iter().collect();
    ranked.sort_by(|left: &&Block, right: &&Block| right.units().total_cmp(&left.units()));
    ranked
        .into_iter()
        .take(TOP_BLOCKS)
        .map(|block: &Block| ReceiptBlock {
            theme: block.theme.clone(),
            sub: block.sub.clone(),
            label: block.label.clone(),
            detail: block.detail.clone(),
            tokens: to_u32(block.tokens),
            at_call: to_u32(block.at_call as f64),
            carried: carried_of(block),
            usd: money.usd(block.units()),
        })
        .collect()
}

/// Dieselbe Datei mehrfach gelesen: nur die Ergebnisse zählen, weil sie die Tokens tragen.
fn repeated_reads(blocks: &[Block], money: &Money) -> Vec<RepeatedRead> {
    struct ReadSum {
        count: u32,
        tokens: f64,
        units: f64,
    }
    let mut sums: Vec<(&str, ReadSum)> = Vec::new();
    for block in blocks {
        let is_read_theme = [THEME_READ, THEME_RULES, THEME_SHOTS].contains(&block.theme.as_str());
        if block.detail.is_empty()
            || block.origin != Origin::Result
            || !is_read_theme
            || block.label == SKILL_FILE_LABEL
            || block.sub == SUB_SEARCH
        {
            continue;
        }
        let position = match sums
            .iter()
            .position(|(path, _): &(&str, ReadSum)| *path == block.detail)
        {
            Some(position) => position,
            None => {
                sums.push((
                    &block.detail,
                    ReadSum {
                        count: 0,
                        tokens: 0.0,
                        units: 0.0,
                    },
                ));
                sums.len() - 1
            }
        };
        let sum = &mut sums[position].1;
        sum.count += 1;
        sum.tokens += block.tokens;
        sum.units += block.units();
    }
    let mut repeated: Vec<RepeatedRead> = sums
        .into_iter()
        .filter(|(_, sum): &(&str, ReadSum)| sum.count >= 2)
        .map(|(path, sum): (&str, ReadSum)| RepeatedRead {
            path: path.to_string(),
            name: file_name(path),
            count: sum.count,
            tokens: to_u32(sum.tokens),
            usd: money.usd(sum.units),
        })
        .collect();
    repeated.sort_by(|left: &RepeatedRead, right: &RepeatedRead| right.usd.total_cmp(&left.usd));
    repeated.truncate(MAX_REPEATED);
    repeated
}

struct SubagentRun {
    receipt: SubagentReceipt,
    estimated: bool,
}

/// Die Verläufe der Unteragenten liegen in `<Session-ID>/subagents/agent-<id>.jsonl` neben dem Hauptverlauf.
fn read_subagents(transcript: &Path) -> Vec<SubagentRun> {
    let mut runs: Vec<SubagentRun> = Vec::new();
    for file in subagent_files(transcript) {
        let Ok(parsed) = parse(&file) else {
            continue;
        };
        if parsed.calls.is_empty() {
            continue;
        }
        let head = head_of(&parsed);
        let model = head
            .model_units
            .iter()
            .fold(
                None,
                |best: Option<&(String, f64)>, entry: &(String, f64)| match best {
                    Some(current) if current.1 >= entry.1 => Some(current),
                    _ => Some(entry),
                },
            )
            .map(|(model, _): &(String, f64)| model.clone())
            .unwrap_or_default();
        let meta = read_meta(&file);
        let meta_text = |key: &str| {
            meta.get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string()
        };
        runs.push(SubagentRun {
            receipt: SubagentReceipt {
                agent_type: if meta_text("agentType").is_empty() {
                    "?".to_string()
                } else {
                    meta_text("agentType")
                },
                description: meta_text("description"),
                model,
                calls: to_u32(parsed.calls.len() as f64),
                peak_context: to_u32(
                    parsed
                        .calls
                        .iter()
                        .map(|call: &Call| call.context)
                        .fold(0.0, f64::max),
                ),
                usd: head.usd,
            },
            estimated: head.estimated,
        });
    }
    runs
}

fn subagent_files(transcript: &Path) -> Vec<PathBuf> {
    let Some(stem) = transcript
        .file_name()
        .and_then(|name: &std::ffi::OsStr| name.to_str())
    else {
        return Vec::new();
    };
    let folder = transcript
        .with_file_name(stem.strip_suffix(TRANSCRIPT_SUFFIX).unwrap_or(stem))
        .join(SUBAGENT_DIRECTORY);
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry: fs::DirEntry| entry.path())
        .filter(|path: &PathBuf| {
            path.file_name()
                .and_then(|name: &std::ffi::OsStr| name.to_str())
                .is_some_and(|name: &str| {
                    name.starts_with(SUBAGENT_FILE_PREFIX) && name.ends_with(TRANSCRIPT_SUFFIX)
                })
        })
        .collect();
    files.sort();
    files
}

fn read_meta(subagent_file: &Path) -> serde_json::Value {
    let text = subagent_file.to_string_lossy();
    let meta_path = format!(
        "{}{META_SUFFIX}",
        text.strip_suffix(TRANSCRIPT_SUFFIX).unwrap_or(&text)
    );
    fs::read_to_string(meta_path)
        .ok()
        .and_then(|content: String| serde_json::from_str(&content).ok())
        .unwrap_or(serde_json::Value::Null)
}

fn to_u32(value: f64) -> u32 {
    value.round().clamp(0.0, f64::from(u32::MAX)) as u32
}

fn now_millis() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed: std::time::Duration| {
            elapsed.as_millis() as f64
        })
}
