//! Gibt einen Beleg als Markdown aus: kurz für den Chat, voll für den Bericht. Deutsche Zahlenformate.
use super::model::{
    CompareView, ConsumptionReceipt, ImplementationConsumption, ReceiptBlock, Theme, ThemeSub,
};

const SHORT_LIMIT_CHARS: usize = 4000;
const SHORT_SUBS_PER_THEME: usize = 2;
const SHORT_BLOCKS: usize = 10;
const FULL_ITEMS_PER_SUB: usize = 10;
const FULL_BLOCKS: usize = 25;
const COMPARE_METRICS: [&str; 2] = ["usd", "start"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    Short,
    Full,
}

/// `35,13 $`
pub fn format_usd(value: f64) -> String {
    format!("{} $", format!("{value:.2}").replace('.', ","))
}

/// `68k` ab 1000 Tokens, sonst die Zahl.
pub fn format_tokens(value: u32) -> String {
    if value >= 1000 {
        format!("{}k", (f64::from(value) / 1000.0).round() as u64)
    } else {
        value.to_string()
    }
}

/// `5,4 %` aus einem Anteil von 0 bis 1.
pub fn format_percent(share: f64) -> String {
    format!("{} %", format!("{:.1}", share * 100.0).replace('.', ","))
}

pub fn share_of(part: f64, whole: f64) -> f64 {
    if whole > 0.0 { part / whole } else { 0.0 }
}

/// Eine Zeile je Beleg für Probe und Kopf.
pub fn head_line(receipt: &ConsumptionReceipt) -> String {
    let short_id: String = receipt.session_id.chars().take(8).collect();
    format!(
        "{short_id} Aufrufe {} · {} · Start {} · Spitze {} · Grundlast {} · Zusf. {} · Neu-Schreiben {} · Unteragenten {}",
        receipt.calls,
        format_usd(receipt.usd),
        format_tokens(receipt.start_context),
        format_tokens(receipt.peak_context),
        format_tokens(receipt.base_tokens),
        receipt.compactions.len(),
        receipt.rewrites.len(),
        receipt.subagents.len(),
    )
}

/// Eine Zeile je Thema: Anteil an den Gesamtkosten und die größten Untergruppen.
pub fn theme_line(theme: &Theme, total_usd: f64, max_subs: usize) -> String {
    let subs: Vec<String> = theme
        .subs
        .iter()
        .take(max_subs)
        .map(|sub: &ThemeSub| {
            format!(
                "{} {}",
                sub.name,
                format_percent(share_of(sub.usd, total_usd))
            )
        })
        .collect();
    let tail = if subs.is_empty() {
        String::new()
    } else {
        format!(" ({})", subs.join(", "))
    };
    format!(
        "{} {} · {}{tail}",
        theme.name,
        format_percent(share_of(theme.usd, total_usd)),
        format_usd(theme.usd)
    )
}

pub fn render_markdown(receipt: &ConsumptionReceipt, detail: Detail) -> String {
    let full = render_with(receipt, detail, SHORT_BLOCKS);
    if detail == Detail::Short && full.chars().count() > SHORT_LIMIT_CHARS {
        for blocks in (0..SHORT_BLOCKS).rev() {
            let text = render_with(receipt, detail, blocks);
            if text.chars().count() <= SHORT_LIMIT_CHARS || blocks == 0 {
                return text;
            }
        }
    }
    full
}

pub fn render_implementation(view: &ImplementationConsumption) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "## Verbrauch der Umsetzung {}\n\n",
        view.implementation_id
    ));
    out.push_str(&format!(
        "- Kosten: {} · Aufrufe: {} · Opus-Anteil: {}\n\n",
        format_usd(view.usd),
        view.calls,
        format_percent(view.opus_share)
    ));
    out.push_str("### Stationen\n\n");
    for station in &view.stations {
        let number = station
            .session_number
            .map_or_else(|| "ohne Session".to_owned(), |value| format!("#{value}"));
        let model = station.model.as_deref().unwrap_or("—");
        let theme = station.top_theme.as_deref().unwrap_or("—");
        let relative = station.vs_stage.map_or_else(
            || "kein Vergleich".to_owned(),
            |value| {
                format!(
                    "{} der Stufe{}",
                    format_percent(value),
                    if station.vs_stage_high {
                        " · hoch"
                    } else {
                        ""
                    }
                )
            },
        );
        out.push_str(&format!(
            "- {number} · {} / {} · {} · {} · {} Aufrufe · Start {} · Spitze {} · Thema {} · ggü. Stufe {relative}\n",
            station.phase_key,
            station.phase_title,
            station.stage,
            station.state,
            station.calls,
            format_tokens(station.start_context),
            format_tokens(station.peak_context),
            theme,
        ));
        out.push_str(&format!(
            "  Kosten {} · Zusammenfassungen {} · Neu-Schreiben {} · Modell {model}\n",
            format_usd(station.usd),
            station.compactions,
            station.rewrites
        ));
    }
    out.push_str("\n### Themen\n\n");
    for theme in &view.themes {
        out.push_str(&format!("- {}\n", theme_line(theme, view.usd, 3)));
    }
    if !view.stages.is_empty() {
        out.push_str("\n### Stufen\n\n");
        for stage in &view.stages {
            out.push_str(&format!(
                "- {}: {} Stationen · {} Aufrufe · {}\n",
                stage.stage,
                stage.stations,
                stage.calls,
                format_usd(stage.usd),
            ));
        }
    }
    if !view.own_runs.is_empty() {
        out.push_str("\n### Läufe des Verwalters\n\n");
        for run in &view.own_runs {
            out.push_str(&format!(
                "- {} ({}): {} Läufe · {} Tokens · {}\n",
                run.purpose,
                run.model,
                run.runs,
                format_tokens(run.tokens),
                run.usd.map_or_else(|| "ohne Betrag".to_owned(), format_usd),
            ));
        }
    }
    out
}

pub fn render_compare(view: &CompareView, max_chars: usize) -> String {
    let mut out = String::new();
    out.push_str("## Verbrauchsvergleich\n\n");
    out.push_str(&format!(
        "- Sessions: {} im Filter · {} insgesamt\n- Kosten gesamt: {} · Median je Session: {} · Median je Aufruf: {}\n- Median Startkontext: {} · Opus-Anteil: {}\n\n",
        view.sessions,
        view.total_sessions,
        format_usd(view.kpis.usd_sum),
        format_usd(view.kpis.median_usd),
        format_usd(view.kpis.median_usd_per_call),
        format_tokens(view.kpis.median_start.round().max(0.0) as u32),
        format_percent(view.kpis.opus_share),
    ));
    out.push_str("### Wochenverlauf (letzte vier Wochenpunkte je Kennzahl)\n\n");
    for series in &view.series {
        let points = series.points.iter().rev().take(4).collect::<Vec<_>>();
        if points.is_empty() {
            continue;
        }
        let values = points
            .iter()
            .rev()
            .map(|point| {
                format!(
                    "{}: Median {} ({} Werte)",
                    point.week_start,
                    format_metric(&series.metric, point.median),
                    point.n,
                )
            })
            .collect::<Vec<_>>();
        out.push_str(&format!("- {}: {}\n", series.metric, values.join(" · ")));
    }
    out.push_str("\n### Marken der Auswahl\n\n");
    for mark in view.marks.iter().rev().take(10).rev() {
        out.push_str(&format!("- {} · {} ({})", mark.date, mark.label, mark.kind));
        for effect in mark
            .effects
            .iter()
            .filter(|effect| COMPARE_METRICS.contains(&effect.metric.as_str()))
        {
            let change = effect.delta.map_or_else(
                || "zu wenig Werte".to_owned(),
                |delta| format!("{} Veränderung", format_percent(delta)),
            );
            out.push_str(&format!(
                " · {}: {} davor, {} danach, {change}",
                effect.metric, effect.before_n, effect.after_n,
            ));
        }
        out.push('\n');
    }
    out.push_str("\n### Skill-Größen\n\n");
    for skill in view.skills.iter().take(12) {
        out.push_str(&format!(
            "- {}: {} Ladungen · jetzt {} Tokens · vorher {}{}\n",
            skill.name,
            skill.loads_since,
            skill
                .now_tokens
                .map_or_else(|| "—".to_owned(), format_tokens),
            skill
                .before_tokens
                .map_or_else(|| "—".to_owned(), format_tokens),
            skill
                .changed
                .as_deref()
                .map_or_else(String::new, |date| format!(" · Marke {date}")),
        ));
    }
    if view.backfill.running {
        out.push_str(&format!(
            "\nNachrechnen: {} von {} Sessions.\n",
            view.backfill.done, view.backfill.total
        ));
    }
    truncate_chars(out, max_chars)
}

fn format_metric(metric: &str, value: f64) -> String {
    match metric {
        "usd" | "usd_per_call" => format_usd(value),
        "start" | "peak" => format_tokens(value.round().max(0.0) as u32),
        "calls" => format!("{}", value.round() as u32),
        _ => format_percent(value),
    }
}

fn truncate_chars(mut text: String, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text;
    }
    let keep = max_chars.saturating_sub(1);
    text = text.chars().take(keep).collect();
    text.push('…');
    text
}

fn render_with(receipt: &ConsumptionReceipt, detail: Detail, short_blocks: usize) -> String {
    let mut out = String::new();
    push_head(&mut out, receipt);
    push_billing(&mut out, receipt);
    push_themes(&mut out, receipt, detail);
    let (blocks, count) = match detail {
        Detail::Short => (receipt.top.iter().take(short_blocks), short_blocks),
        Detail::Full => (receipt.top.iter().take(FULL_BLOCKS), FULL_BLOCKS),
    };
    if count > 0 {
        push_blocks(&mut out, blocks.collect());
    }
    if detail == Detail::Full {
        push_full_sections(&mut out, receipt);
    }
    out
}

fn push_head(out: &mut String, receipt: &ConsumptionReceipt) {
    out.push_str(&format!("## Verbrauchsbeleg {}\n\n", receipt.session_id));
    out.push_str(&format!(
        "- Kosten (API-Gegenwert): {}{}\n",
        format_usd(receipt.usd),
        if receipt.usd_estimated {
            " (geschätzt)"
        } else {
            ""
        }
    ));
    out.push_str(&format!("- Aufrufe: {}\n", receipt.calls));
    out.push_str(&format!(
        "- Kontext: Start {}, Spitze {}, Grundlast {}\n",
        format_tokens(receipt.start_context),
        format_tokens(receipt.peak_context),
        format_tokens(receipt.base_tokens)
    ));
    out.push_str(&format!(
        "- Zusammenfassungen: {}, Neu-Schreiben: {}, Unteragenten: {}\n",
        receipt.compactions.len(),
        receipt.rewrites.len(),
        receipt.subagents.len()
    ));
    let models: Vec<String> = receipt
        .models
        .iter()
        .map(|share| format!("{} {}", share.model, format_percent(share.share)))
        .collect();
    if !models.is_empty() {
        out.push_str(&format!("- Modelle: {}\n", models.join(", ")));
    }
    out.push('\n');
}

fn push_billing(out: &mut String, receipt: &ConsumptionReceipt) {
    let billing = &receipt.billing;
    out.push_str("### Abrechnung\n\n");
    out.push_str(&format!(
        "Lesen {} · Schreiben {} · Eingabe {} · Ausgabe {} · davon Denken {} der Ausgabe\n\n",
        format_usd(billing.read),
        format_usd(billing.write),
        format_usd(billing.input),
        format_usd(billing.output),
        format_percent(receipt.thinking_share),
    ));
}

fn push_themes(out: &mut String, receipt: &ConsumptionReceipt, detail: Detail) {
    out.push_str("### Themen\n\n");
    for theme in &receipt.themes {
        match detail {
            Detail::Short => {
                out.push_str(&format!(
                    "- {}\n",
                    theme_line(theme, receipt.usd, SHORT_SUBS_PER_THEME)
                ));
            }
            Detail::Full => push_theme_full(out, theme, receipt.usd),
        }
    }
    out.push('\n');
}

fn push_theme_full(out: &mut String, theme: &Theme, total_usd: f64) {
    out.push_str(&format!(
        "- **{}** {} · {} · {} Tokens\n",
        theme.name,
        format_percent(share_of(theme.usd, total_usd)),
        format_usd(theme.usd),
        format_tokens(theme.tokens)
    ));
    for sub in &theme.subs {
        out.push_str(&format!(
            "  - {} {} · {}\n",
            sub.name,
            format_percent(share_of(sub.usd, total_usd)),
            format_usd(sub.usd)
        ));
        for item in sub.items.iter().take(FULL_ITEMS_PER_SUB) {
            let detail = if item.detail.is_empty() {
                String::new()
            } else {
                format!(" ({})", item.detail)
            };
            out.push_str(&format!(
                "    - {}{detail}: {} · {} Tokens · ab Aufruf {} · {} Aufrufe mitgeschleppt\n",
                item.label,
                format_usd(item.usd),
                format_tokens(item.tokens),
                item.at_call,
                item.carried
            ));
        }
        let hidden = sub.items.len().saturating_sub(FULL_ITEMS_PER_SUB) as u32 + sub.more;
        if hidden > 0 {
            out.push_str(&format!("    - … {hidden} weitere\n"));
        }
    }
}

fn push_blocks(out: &mut String, blocks: Vec<&ReceiptBlock>) {
    out.push_str("### Teuerste Blöcke\n\n");
    for block in blocks {
        let detail = if block.detail.is_empty() {
            String::new()
        } else {
            format!(" ({})", block.detail)
        };
        out.push_str(&format!(
            "- {} / {} / {}{detail}: {} · {} Tokens · ab Aufruf {} · {} Aufrufe mitgeschleppt\n",
            block.theme,
            block.sub,
            block.label,
            format_usd(block.usd),
            format_tokens(block.tokens),
            block.at_call,
            block.carried
        ));
    }
    out.push('\n');
}

fn push_full_sections(out: &mut String, receipt: &ConsumptionReceipt) {
    if !receipt.repeated.is_empty() {
        out.push_str("### Mehrfach gelesen\n\n");
        for read in &receipt.repeated {
            out.push_str(&format!(
                "- {} ({}): {}-mal · {} Tokens · {}\n",
                read.name,
                read.path,
                read.count,
                format_tokens(read.tokens),
                format_usd(read.usd)
            ));
        }
        out.push('\n');
    }
    if !receipt.subagents.is_empty() {
        out.push_str("### Unteragenten\n\n");
        for sub in &receipt.subagents {
            out.push_str(&format!(
                "- {} ({}, {}): {} Aufrufe · Spitze {} · {}\n",
                if sub.description.is_empty() {
                    &sub.agent_type
                } else {
                    &sub.description
                },
                sub.agent_type,
                sub.model,
                sub.calls,
                format_tokens(sub.peak_context),
                format_usd(sub.usd)
            ));
        }
        out.push('\n');
    }
    if !receipt.rewrites.is_empty() {
        out.push_str("### Neu-Schreiben\n\n");
        for rewrite in &receipt.rewrites {
            out.push_str(&format!(
                "- Aufruf {}: {} Tokens · {} · {}\n",
                rewrite.at_call,
                format_tokens(rewrite.tokens),
                format_usd(rewrite.usd),
                rewrite.reason
            ));
        }
        out.push('\n');
    }
    if !receipt.compactions.is_empty() {
        out.push_str("### Zusammenfassungen\n\n");
        for compaction in &receipt.compactions {
            let before = compaction
                .pre_tokens
                .map_or_else(|| "?".to_string(), format_tokens);
            let trigger = compaction.trigger.as_deref().unwrap_or("?");
            out.push_str(&format!(
                "- bei Aufruf {}: vorher {before} Tokens ({trigger})\n",
                compaction.at_call
            ));
        }
        out.push('\n');
    }
    if !receipt.own_runs.is_empty() {
        out.push_str("### Läufe des Verwalters\n\n");
        for run in &receipt.own_runs {
            let usd = run
                .usd
                .map_or_else(|| "ohne Betrag".to_string(), format_usd);
            out.push_str(&format!(
                "- {} ({}): {} Läufe · {} Tokens · {usd}\n",
                run.purpose,
                run.model,
                run.runs,
                format_tokens(run.tokens)
            ));
        }
        out.push('\n');
    }
    if !receipt.comparison.is_empty() {
        out.push_str("### Vergleich\n\n");
        for line in &receipt.comparison {
            out.push_str(&format!(
                "- {}: Median {} · oberes Viertel ab {} · {} Vergleichswerte{}\n",
                line.metric,
                line.median,
                line.p75,
                line.n,
                if line.high { " · hoch" } else { "" }
            ));
        }
        out.push('\n');
    }
    out.push_str("### Methode\n\n");
    out.push_str(
        "Der Betrag ist der API-Gegenwert aus den Aufrufen des Transkripts; er verteilt sich nach Gewichten je Token-Art (Eingabe 1, Cache-Schreiben 2 bzw. 1,25, Lesen 0,1, Ausgabe 5) auf die Blöcke, die im Fenster standen. \
         Tokens je Block sind geschätzt aus dem Zuwachs zwischen zwei Aufrufen.\n",
    );
}
