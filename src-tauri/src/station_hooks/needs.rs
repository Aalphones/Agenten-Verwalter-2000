//! Welche `{vars.…}` die Schritte einer Stufe brauchen — damit eine Phase ohne passenden Wert schon
//! beim Anlegen auffällt und nicht erst, wenn ihre Schritte stumm übersprungen werden.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::HookPoint;
use super::manifest::{self, Manifest, Step};
use super::placeholders::{self, Placeholder, Segment};

/// Die gültigen Manifeste der Repositories; fehlende und ungültige zählen nicht.
pub fn manifests_of(repos: &[PathBuf]) -> Vec<Manifest> {
    repos
        .iter()
        .filter_map(|repo: &PathBuf| manifest::load(repo).ok().flatten())
        .collect()
}

/// Die Pflicht-Werte aller Manifeste zusammen.
pub fn required_vars(manifests: &[Manifest]) -> BTreeSet<String> {
    manifests
        .iter()
        .flat_map(|manifest: &Manifest| manifest.required_vars.iter().cloned())
        .collect()
}

/// Schlüssel, die ein Schritt der Stufe als `{vars.<key>}` nennt und die in `vars` fehlen oder leer
/// sind — über Start, Gate und Abschluss.
pub fn missing_vars(
    manifests: &[Manifest],
    stage: &str,
    vars: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    manifests
        .iter()
        .flat_map(|manifest: &Manifest| {
            [HookPoint::Start, HookPoint::Gate, HookPoint::Abschluss]
                .into_iter()
                .flat_map(move |point: HookPoint| manifest.steps(point).iter())
        })
        .filter(|step: &&Step| step.applies_to(stage))
        .flat_map(|step: &Step| step.templates())
        .filter_map(|text: &str| placeholders::parse(text).ok())
        .flatten()
        .filter_map(|segment: Segment| match segment {
            Segment::Placeholder(Placeholder::Var(key)) => Some(key),
            _ => None,
        })
        .filter(|key: &String| {
            vars.get(key)
                .is_none_or(|value: &String| value.trim().is_empty())
        })
        .collect()
}
