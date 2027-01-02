//! Autark kann die Werkzeugliste je Anfrage begrenzen. Der Katalog bleibt vollständig erreichbar;
//! gesucht wird nur in den für diesen Agenten erlaubten, bereits verbundenen MCP-Werkzeugen.
use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

pub const SEARCH_TOOL: &str = "McpToolSearch";
pub const VENICE_TOOL_LIMIT: usize = 150;
pub const TOOL_LIMIT_VARIABLE: &str = "VERWALTER_AUTARK_TOOL_LIMIT";

/// Nur für Venice ist eine Anbieterschranke bekannt. Eine ausdrücklich gesetzte eigene
/// Obergrenze schaltet die sparsame Suche auch unter der Schranke ein.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolPolicy {
    pub max_tools: Option<usize>,
    pub lazy: bool,
}

impl ToolPolicy {
    pub fn from_config(venice: bool, configured: Option<&str>) -> Result<Self, String> {
        let configured = configured
            .filter(|value| !value.trim().is_empty())
            .map(|value| {
                value
                    .trim()
                    .parse::<usize>()
                    .ok()
                    .filter(|limit| *limit > 0)
                    .ok_or_else(|| {
                        format!("{TOOL_LIMIT_VARIABLE} muss eine positive ganze Zahl sein.")
                    })
            })
            .transpose()?;
        let max_tools = if venice {
            Some(configured.map_or(VENICE_TOOL_LIMIT, |limit| limit.min(VENICE_TOOL_LIMIT)))
        } else {
            configured
        };
        Ok(Self {
            max_tools,
            lazy: configured.is_some(),
        })
    }

    pub fn check_count(self, actual: usize) -> Result<(), String> {
        if let Some(limit) = self.max_tools
            && actual > limit
        {
            return Err(format!(
                "Autark: {actual} Werkzeuge, höchstens {limit} erlaubt. Anfrage nicht versandt."
            ));
        }
        Ok(())
    }
}

const PAGE_SIZE: usize = 20;
const DESCRIPTION_CHARS: usize = 180;
const RECENT_LIMIT: usize = 24;

#[derive(Default)]
pub struct ToolWindow {
    active: bool,
    selected: Vec<String>,
    page_size: usize,
    selection_capacity: usize,
    searched_this_round: bool,
}

fn name(tool: &Value) -> Option<&str> {
    tool.pointer("/function/name").and_then(Value::as_str)
}

fn description(tool: &Value) -> &str {
    tool.pointer("/function/description")
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn search_definition() -> Value {
    json!({
        "type": "function",
        "function": {
            "name": SEARCH_TOOL,
            "description": "Find allowed connected MCP tools by name, server or description. Autark uses an on-demand tool window; the complete catalog is not in this request. A search page activates its exact tools in the next request. Use an empty query to browse or load exact tool names directly. Call the original tools normally after activation; this tool does not execute them. Previous tool results are retained.",
            "parameters": {"type": "object", "properties": {
                "query": {"type": "string", "description": "Words to search, or empty to list all"},
                "offset": {"type": "integer", "minimum": 0, "description": "Next offset from a previous page"},
                "load": {"type": "array", "maxItems": PAGE_SIZE, "items": {"type": "string"}, "description": "Exact full MCP tool names to activate instead of searching"}
            }}
        }
    })
}

impl ToolWindow {
    /// Die Grenze gilt für eingebaute und MCP-Werkzeuge zusammen. Eigene Werkzeuge bleiben
    /// unverändert; die Auswahl und zuletzt tatsächlich aufgerufene Werkzeuge erhalten Vorrang.
    /// Ein bereits gesendeter Aufruf und sein Ergebnis bleiben im Verlauf, auch nach Seitenwechsel.
    pub fn prepare(
        &mut self,
        mut builtins: Vec<Value>,
        mcp: Vec<Value>,
        messages: &[Value],
        policy: ToolPolicy,
        essential: &[String],
    ) -> Result<Vec<Value>, String> {
        let Some(limit) = policy.max_tools else {
            builtins.extend(mcp);
            return Ok(builtins);
        };
        let count = builtins.len() + mcp.len();
        // Wenn nur Pflichtwerkzeuge (oder gar keine MCP-Werkzeuge) verbunden sind, spart
        // eine Suchfunktion nichts. Nach einer späteren Verbindung wird erneut entschieden.
        if count <= limit
            && mcp.iter().all(|tool| {
                name(tool)
                    .is_some_and(|tool_name| essential.iter().any(|required| required == tool_name))
            })
        {
            self.active = false;
            builtins.extend(mcp);
            return Ok(builtins);
        }
        self.active |= count > limit || (policy.lazy && !mcp.is_empty());
        if !self.active {
            builtins.extend(mcp);
            return Ok(builtins);
        }
        if builtins.len() > limit {
            return Err(format!(
                "Autark-Werkzeuggrenze: Schon {} eingebaute Werkzeuge überschreiten die Grenze {limit}.",
                builtins.len()
            ));
        }
        if builtins.len() >= limit.saturating_sub(1) {
            return Err(format!(
                "Autark-Werkzeuggrenze: höchstens {limit} Werkzeuge je Anfrage. Schon {} eingebaute Werkzeuge lassen keinen Platz für die MCP-Suche und ihre Auswahl.",
                builtins.len()
            ));
        }
        let mut by_name: HashMap<&str, &Value> = HashMap::new();
        for tool in &mcp {
            if let Some(tool_name) = name(tool)
                && by_name.insert(tool_name, tool).is_some()
            {
                return Err("Doppelte MCP-Werkzeugnamen: Die MCP-Auswahl wäre nicht eindeutig. Bitte die MCP-Konfiguration prüfen.".to_owned());
            }
        }
        let required: Vec<&Value> = essential
            .iter()
            .filter_map(|tool_name| by_name.get(tool_name.as_str()).copied())
            .collect();
        if builtins.len() + required.len() >= limit.saturating_sub(1) {
            return Err(format!(
                "Autark-Werkzeuggrenze: {} eingebaute und {} notwendige MCP-Werkzeuge lassen keinen Platz für Suche und Auswahl (Grenze {limit}).",
                builtins.len(),
                required.len()
            ));
        }
        for tool in required {
            builtins.push(tool.clone());
        }
        self.selection_capacity = limit - builtins.len() - 1;
        self.page_size = PAGE_SIZE.min(self.selection_capacity);
        self.searched_this_round = false;
        let mut seen: HashSet<String> = builtins
            .iter()
            .filter_map(name)
            .map(str::to_owned)
            .collect();
        builtins.push(search_definition());
        seen.insert(SEARCH_TOOL.to_owned());
        let assistant = messages
            .iter()
            .rev()
            .filter(|message| message.get("role").and_then(Value::as_str) == Some("assistant"));
        let recent = assistant
            .flat_map(|message| {
                message
                    .get("tool_calls")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
            })
            .filter_map(|call| call.pointer("/function/name").and_then(Value::as_str));
        let last_calls: Vec<&str> = messages
            .iter()
            .rev()
            .find(|msg| msg.get("role").and_then(Value::as_str) == Some("assistant"))
            .and_then(|msg| msg.get("tool_calls").and_then(Value::as_array))
            .into_iter()
            .flatten()
            .filter_map(|call| call.pointer("/function/name").and_then(Value::as_str))
            .collect();
        let mut add = |tool_name: &str| {
            if builtins.len() < limit
                && seen.insert(tool_name.to_owned())
                && let Some(tool) = by_name.get(tool_name)
            {
                builtins.push((*tool).clone());
            }
        };
        // Nach einer Suche garantiert ihre ausgewählte Seite die erste Priorität; andernfalls
        // bleiben die gerade benutzten Werkzeuge zuerst. Alle Aufrufe der letzten Runde sind
        // bereits ausgeführt und ihre Ergebnisse unverändert im Verlauf gespeichert.
        if last_calls.contains(&SEARCH_TOOL) {
            for tool_name in &self.selected {
                add(tool_name);
            }
        }
        for tool_name in last_calls {
            add(tool_name);
        }
        for tool_name in &self.selected {
            add(tool_name);
        }
        let mut recent_names = HashSet::new();
        for tool_name in recent
            .filter(|tool_name| by_name.contains_key(tool_name) && recent_names.insert(*tool_name))
            .take(RECENT_LIMIT)
        {
            add(tool_name);
        }
        Ok(builtins)
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Nur Namen und kurze Beschreibungen zurückgeben; die vollständigen Parameterschemata
    /// kommen als echte Funktionsdefinitionen in der nächsten Modellanfrage, nicht im Verlauf.
    pub fn search(&mut self, mcp: &[Value], input: &Value) -> Result<String, String> {
        let mut sorted: Vec<&Value> = mcp.iter().filter(|tool| name(tool).is_some()).collect();
        sorted.sort_by(|left, right| name(left).cmp(&name(right)));
        if sorted.windows(2).any(|pair| name(pair[0]) == name(pair[1])) {
            return Err("Duplicate MCP tool names; selection would be ambiguous.".to_owned());
        }
        let (page, total, next_offset) = if let Some(load) = input.get("load") {
            let load = load
                .as_array()
                .ok_or_else(|| "load must be an array of exact MCP tool names".to_owned())?;
            if load.is_empty() || load.len() > self.page_size {
                return Err(format!(
                    "load needs 1–{} exact MCP tool names",
                    self.page_size
                ));
            }
            let mut selected = Vec::new();
            for item in load {
                let requested = item
                    .as_str()
                    .ok_or_else(|| "load contains a non-string name".to_owned())?;
                let tool = sorted
                    .iter()
                    .copied()
                    .find(|tool| name(tool) == Some(requested))
                    .ok_or_else(|| format!("MCP tool unavailable or not allowed: {requested}"))?;
                if !selected.contains(&tool) {
                    selected.push(tool);
                }
            }
            let total = selected.len();
            (selected, total, None)
        } else {
            let query = input
                .get("query")
                .map_or(Some(""), Value::as_str)
                .ok_or_else(|| "query must be a string".to_owned())?
                .to_lowercase();
            let offset = input
                .get("offset")
                .map_or(Some(0), Value::as_u64)
                .and_then(|offset| usize::try_from(offset).ok())
                .ok_or_else(|| "offset must be a non-negative integer".to_owned())?;
            let matches: Vec<&Value> = sorted
                .into_iter()
                .filter(|tool| {
                    let haystack =
                        format!("{} {}", name(tool).unwrap_or_default(), description(tool))
                            .to_lowercase();
                    query.split_whitespace().all(|word| haystack.contains(word))
                })
                .collect();
            let total = matches.len();
            let page: Vec<&Value> = matches
                .into_iter()
                .skip(offset)
                .take(self.page_size)
                .collect();
            let end = offset.saturating_add(page.len());
            (page, total, (end < total).then_some(end))
        };
        let page_names = page.iter().filter_map(|tool| name(tool)).map(str::to_owned);
        let mut selected = if self.searched_this_round {
            self.selected.clone()
        } else {
            Vec::new()
        };
        for tool_name in page_names {
            if !selected.contains(&tool_name) {
                selected.push(tool_name);
            }
        }
        if selected.len() > self.selection_capacity {
            return Err("Too many tool names selected in this round. The previous selections are unchanged; use a narrower search after the next model request.".to_owned());
        }
        self.selected = selected;
        self.searched_this_round = true;
        let entries: Vec<Value> = page.iter().map(|tool| json!({"name": name(tool), "description": description(tool).chars().take(DESCRIPTION_CHARS).collect::<String>()})).collect();
        Ok(json!({"matching_tools": total, "next_offset": next_offset, "tools": entries, "note": "These names are selected for the next request, subject to the provider limit and newly disconnected servers. Call the original named tools, or use McpToolSearch again to switch pages. No MCP call has been executed."}).to_string())
    }
}
