//! `Skill`: durchsucht Skill-Metadaten oder lädt einen exakt benannten Skill.
use serde_json::Value;

use super::{ToolContext, optional_string, required_string};
use crate::skills;
use crate::standalone::invocation;

pub fn run(input: &Value, context: &ToolContext) -> Result<String, String> {
    let catalog =
        skills::portable::autark_catalog(&context.home, &context.cwd, &context.skill_roots);
    if let Some(query) = input.get("query") {
        let query = query.as_str().ok_or("query muss Text sein")?;
        if input.get("skill").is_some() {
            return Err("Skill entweder suchen (query) oder laden (skill), nicht beides".into());
        }
        let offset = input.get("offset").map_or(Ok(0usize), |value| {
            value
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .ok_or("offset muss eine nichtnegative Ganzzahl sein")
        })?;
        let needle = query.trim().to_lowercase();
        let hits: Vec<_> = catalog
            .iter()
            .filter(|(info, _)| {
                needle.is_empty()
                    || info.name.to_lowercase().contains(&needle)
                    || info.description.to_lowercase().contains(&needle)
            })
            .collect();
        const PAGE: usize = 25;
        let mut lines = vec![format!(
            "Skill-Suche: {} Treffer (ab Offset {offset}). Nur Metadaten.",
            hits.len()
        )];
        lines.extend(
            hits.iter()
                .skip(offset)
                .take(PAGE)
                .map(|(info, _)| format!("- {}: {}", info.name, info.description)),
        );
        let next = offset.saturating_add(PAGE);
        if next < hits.len() {
            lines.push(format!(
                "Weitere Treffer: Skill erneut mit derselben query und offset={next} aufrufen."
            ));
        }
        return Ok(lines.join("\n"));
    }
    let requested = required_string(input, "skill")?;
    let name = requested.trim().trim_start_matches('/');
    let args = optional_string(input, "args").unwrap_or_default();
    let Some((info, file)) = catalog
        .iter()
        .find(|(info, _)| info.name.eq_ignore_ascii_case(name))
    else {
        return Err(format!(
            "Skill nicht gefunden: {name}. Mit Skill({{\"query\":\"Suchbegriff\"}}) Metadaten durchsuchen; query=\"\" listet alle Skills seitenweise."
        ));
    };
    invocation::render(info.kind, file, args)
}
