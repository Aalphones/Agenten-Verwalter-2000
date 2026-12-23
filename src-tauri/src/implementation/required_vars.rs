//! Pflicht-Werte der Stations-Skripte (`required_vars` im Manifest, ADR 101): welche `vars` jede
//! Phase tragen muss und was eine angehängte Phase wie `3b` von Phase `3` erbt.
use std::collections::{BTreeMap, BTreeSet};

use super::changes::is_begun;
use super::model::{ImplementationView, PhaseInput, PhaseView, vars_of};

type Vars = BTreeMap<String, String>;

/// Die Werte, die die Phase nach dem Speichern selbst trägt. `view` ist die Umsetzung vor der
/// Änderung, `None` beim Anlegen.
pub fn stored_vars(
    view: Option<&ImplementationView>,
    inputs: &[PhaseInput],
    input: &PhaseInput,
    required: &BTreeSet<String>,
) -> Vars {
    let mut vars = own_vars(view, input);
    let Some(view) = view else {
        return vars;
    };
    let key = input.key.trim();
    if begun_phase(view, key).is_some() {
        return vars;
    }
    let Some(parent) = parent_phase(view, key) else {
        return vars;
    };
    let parent_vars: Vars = inputs
        .iter()
        .find(|other: &&PhaseInput| other.key.trim() == parent.key)
        .map_or_else(
            || parent.vars.clone(),
            |other: &PhaseInput| own_vars(Some(view), other),
        );
    for name in missing(&view.vars, &vars, required) {
        if let Some(value) = parent_vars.get(&name) {
            vars.insert(name, value.clone());
        }
    }
    vars
}

/// Weist die Eingabe ab, wenn einer Phase nach dem Zusammenführen ein Pflicht-Wert fehlt.
pub fn check(
    view: Option<&ImplementationView>,
    implementation_vars: &Vars,
    inputs: &[PhaseInput],
    required: &BTreeSet<String>,
) -> Result<(), String> {
    let lines: Vec<String> = inputs
        .iter()
        .filter_map(|input: &PhaseInput| {
            let vars = stored_vars(view, inputs, input, required);
            let names: Vec<String> = missing(implementation_vars, &vars, required)
                .iter()
                .map(|name: &String| format!("{{vars.{name}}}"))
                .collect();
            (!names.is_empty())
                .then(|| format!("- Phase {}: {}", input.key.trim(), names.join(", ")))
        })
        .collect();
    if lines.is_empty() {
        return Ok(());
    }
    let remedy = if view.is_some() {
        "Werte über vars der Phase mitgeben; eine begonnene Phase dabei mit ihren noch offenen \
         Stationen nennen."
    } else {
        "Werte über vars der Umsetzung oder der Phase mitgeben."
    };
    Err(format!(
        "Nicht gespeichert: Das Manifest des Projekts (.verwalter/stationen.json, required_vars) \
         verlangt diese Werte für jede Phase. Es fehlen:\n{}\n{remedy}",
        lines.join("\n")
    ))
}

/// Eine begonnene Phase behält ihre Werte und bekommt die genannten darüber; jede andere wird samt
/// ihren Werten durch die Eingabe ersetzt.
fn own_vars(view: Option<&ImplementationView>, input: &PhaseInput) -> Vars {
    let mut vars: Vars = view
        .and_then(|view: &ImplementationView| begun_phase(view, input.key.trim()))
        .map(|phase: &PhaseView| phase.vars.clone())
        .unwrap_or_default();
    vars.extend(vars_of(input.vars.as_ref()));
    vars
}

fn begun_phase<'a>(view: &'a ImplementationView, key: &str) -> Option<&'a PhaseView> {
    view.phases
        .iter()
        .find(|phase: &&PhaseView| phase.key == key && is_begun(phase))
}

/// Phase `3` zum Schlüssel `3b`: Ziffern, dahinter nur Buchstaben.
fn parent_phase<'a>(view: &'a ImplementationView, key: &str) -> Option<&'a PhaseView> {
    let letters_start = key.find(|character: char| !character.is_ascii_digit())?;
    let (digits, letters) = key.split_at(letters_start);
    if digits.is_empty()
        || !letters
            .chars()
            .all(|character: char| character.is_alphabetic())
    {
        return None;
    }
    view.phases
        .iter()
        .find(|phase: &&PhaseView| phase.key == digits)
}

/// Die Pflicht-Werte, die weder die Phase noch die Umsetzung nicht-leer setzt; die Phase gewinnt.
fn missing(
    implementation_vars: &Vars,
    phase_vars: &Vars,
    required: &BTreeSet<String>,
) -> Vec<String> {
    required
        .iter()
        .filter(|name: &&String| {
            phase_vars
                .get(*name)
                .or_else(|| implementation_vars.get(*name))
                .is_none_or(|value: &String| value.trim().is_empty())
        })
        .cloned()
        .collect()
}
