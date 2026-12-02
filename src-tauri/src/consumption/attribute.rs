//! Verteilt die Gewichts-Einheiten jedes Aufrufs auf die Blöcke im Fenster. Die Summe aller Blöcke
//! plus Neu-Schreiben plus nicht zugeordneter Ausgabe bleibt exakt die Summe der Aufrufe.
use super::classify::SUB_THINK;
use super::transcript::{Block, Call, Origin};
use super::weights::{
    CHARS_PER_TOKEN, PAUSE_MINUTES, REWRITE_MIN_TOKENS, WEIGHT_INPUT, WEIGHT_OUTPUT, WEIGHT_READ,
    WEIGHT_WRITE_1H, WEIGHT_WRITE_5M,
};

/// Ein Aufruf, der mehr in den Cache schreibt, als der Zuwachs erklärt.
#[derive(Debug, Clone)]
pub struct RewriteRaw {
    pub at_call: usize,
    pub tokens: f64,
    pub units: f64,
    pub reason: String,
}

#[derive(Debug, Default)]
pub struct Attribution {
    pub rewrites: Vec<RewriteRaw>,
    /// Ausgabe von Aufrufen, die keinen Block erzeugt haben.
    pub orphan_units: f64,
}

pub fn attribute(calls: &[Call], blocks: &mut [Block]) -> Attribution {
    let mut by_call: Vec<Vec<usize>> = vec![Vec::new(); calls.len()];
    for (position, block) in blocks.iter().enumerate() {
        if let Some(slot) = by_call.get_mut(block.at_call) {
            slot.push(position);
        }
    }
    let mut attribution = Attribution::default();
    let mut live: Vec<usize> = Vec::new();
    let mut previous_context = 0.0;
    let mut previous_epoch = 0;
    for call in calls {
        if call.epoch != previous_epoch {
            live.retain(|position: &usize| blocks[*position].is_base);
            previous_epoch = call.epoch;
            previous_context = live
                .iter()
                .map(|position: &usize| blocks[*position].tokens)
                .sum();
        }
        let new_blocks = &by_call[call.index];
        assign_tokens(
            blocks,
            new_blocks,
            (call.context - previous_context).max(0.0),
        );
        let old_blocks = live.clone();
        live.extend(new_blocks);
        if let Some(rewrite) = assign_writes(calls, blocks, call, new_blocks) {
            attribution.rewrites.push(rewrite);
        }
        // Lesen: wer beim vorigen Aufruf schon im Fenster stand, trägt es; beim ersten Aufruf alle.
        let pool = if old_blocks.is_empty() || call.index == 0 {
            &live
        } else {
            &old_blocks
        };
        spread_reads(blocks, pool, call.usage.read * WEIGHT_READ);
        previous_context = call.context;
    }
    attribution.orphan_units = assign_outputs(calls, blocks);
    attribution
}

/// Tokens der neuen Blöcke aus dem Zuwachs, verteilt nach Zeichen; Bilder bekommen den Rest.
fn assign_tokens(blocks: &mut [Block], new_blocks: &[usize], added: f64) {
    let (images, texts): (Vec<usize>, Vec<usize>) = new_blocks
        .iter()
        .partition(|position: &&usize| blocks[**position].is_image);
    let text_chars: f64 = texts
        .iter()
        .map(|position: &usize| blocks[*position].chars as f64)
        .sum();
    let text_tokens = if images.is_empty() {
        added
    } else {
        added.min(text_chars / CHARS_PER_TOKEN)
    };
    for position in &texts {
        let block = &mut blocks[*position];
        block.tokens = if text_chars > 0.0 {
            text_tokens * block.chars as f64 / text_chars
        } else if images.is_empty() {
            added / texts.len() as f64
        } else {
            0.0
        };
    }
    for position in &images {
        blocks[*position].tokens = (added - text_tokens) / images.len() as f64;
    }
}

/// Verteilt, was der Aufruf neu geschrieben hat, auf die neuen Blöcke. Schreibt er mehr, als sie
/// erklären, ist der Rest ein Neu-Schreiben und gehört keinem Block.
fn assign_writes(
    calls: &[Call],
    blocks: &mut [Block],
    call: &Call,
    new_blocks: &[usize],
) -> Option<RewriteRaw> {
    let usage = &call.usage;
    let written = usage.written();
    let unit_per_token = if written > 0.0 {
        (usage.write_1h * WEIGHT_WRITE_1H
            + usage.write_5m * WEIGHT_WRITE_5M
            + usage.input * WEIGHT_INPUT)
            / written
    } else {
        WEIGHT_WRITE_1H
    };
    let new_tokens: f64 = new_blocks
        .iter()
        .map(|position: &usize| blocks[*position].tokens)
        .sum();
    let surplus = if call.index > 0 {
        written - new_tokens
    } else {
        0.0
    };
    let (rewrite, explained) = if surplus > REWRITE_MIN_TOKENS {
        (
            Some(rewrite_of(calls, call, surplus, unit_per_token)),
            new_tokens,
        )
    } else {
        (None, written)
    };
    for position in new_blocks {
        let share = if new_tokens > 0.0 {
            blocks[*position].tokens / new_tokens
        } else {
            1.0 / new_blocks.len().max(1) as f64
        };
        blocks[*position].write_units += explained * share * unit_per_token;
    }
    rewrite
}

fn rewrite_of(calls: &[Call], call: &Call, tokens: f64, unit_per_token: f64) -> RewriteRaw {
    let pause = call.gap_minutes.unwrap_or(0.0).round();
    let first_of_epoch = calls[call.index - 1].epoch != call.epoch;
    let reason = if first_of_epoch {
        "nach Zusammenfassung".to_string()
    } else if pause >= PAUSE_MINUTES {
        format!("nach {pause} min Pause (Cache abgelaufen)")
    } else {
        "Cache-Anfang verändert".to_string()
    };
    RewriteRaw {
        at_call: call.index,
        tokens,
        units: tokens * unit_per_token,
        reason,
    }
}

fn spread_reads(blocks: &mut [Block], pool: &[usize], read_units: f64) {
    let pool_tokens: f64 = pool
        .iter()
        .map(|position: &usize| blocks[*position].tokens)
        .sum();
    for position in pool {
        let block = &mut blocks[*position];
        block.read_units += read_units
            * if pool_tokens > 0.0 {
                block.tokens / pool_tokens
            } else {
                1.0 / pool.len() as f64
            };
    }
}

/// Ausgabe auf die Blöcke, die der Aufruf erzeugt hat (nach Zeichen; Denken nach `thinking_tokens`).
/// Gibt die Einheiten zurück, die keinem Block gehören.
fn assign_outputs(calls: &[Call], blocks: &mut [Block]) -> f64 {
    let mut by_call: Vec<Vec<usize>> = vec![Vec::new(); calls.len()];
    for (position, block) in blocks.iter().enumerate() {
        if let Origin::Output(index) = block.origin
            && let Some(slot) = by_call.get_mut(index)
        {
            slot.push(position);
        }
    }
    let mut orphan = 0.0;
    for call in calls {
        let positions = &by_call[call.index];
        let output_units = call.usage.output * WEIGHT_OUTPUT;
        if positions.is_empty() {
            orphan += output_units;
            continue;
        }
        let (thinking, rest): (Vec<usize>, Vec<usize>) = positions
            .iter()
            .partition(|position: &&usize| blocks[**position].sub == SUB_THINK);
        let thinking_units = if thinking.is_empty() {
            0.0
        } else {
            call.usage.thinking.min(call.usage.output) * WEIGHT_OUTPUT
        };
        for position in &thinking {
            blocks[*position].output_units += thinking_units / thinking.len() as f64;
        }
        let rest_chars: f64 = rest
            .iter()
            .map(|position: &usize| blocks[*position].chars as f64)
            .sum();
        for position in &rest {
            let share = if rest_chars > 0.0 {
                blocks[*position].chars as f64 / rest_chars
            } else {
                1.0 / rest.len() as f64
            };
            blocks[*position].output_units += (output_units - thinking_units) * share;
        }
        if rest.is_empty() {
            for position in &thinking {
                blocks[*position].output_units +=
                    (output_units - thinking_units) / thinking.len() as f64;
            }
        }
    }
    orphan
}

/// Wie viele Aufrufe ein Block im Fenster mitgeschleppt wird: bis zur nächsten Zusammenfassung,
/// die Grundlast bis zum Ende.
pub fn carried(block: &Block, calls: &[Call], last_call_of_epoch: &[usize]) -> usize {
    if block.is_base {
        return calls.len().saturating_sub(1).saturating_sub(block.at_call);
    }
    last_call_of_epoch
        .get(block.epoch)
        .copied()
        .unwrap_or(block.at_call)
        .saturating_sub(block.at_call)
}

/// Index des letzten Aufrufs je Epoche (Zeitraum zwischen zwei Zusammenfassungen).
pub fn last_calls_of_epochs(calls: &[Call]) -> Vec<usize> {
    let epochs = calls.last().map_or(0, |call: &Call| call.epoch + 1);
    let mut last = vec![0; epochs];
    for call in calls {
        last[call.epoch] = call.index;
    }
    last
}
