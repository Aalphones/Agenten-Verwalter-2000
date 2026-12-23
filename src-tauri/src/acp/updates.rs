//! Ein ACP-Aufruf kann mehrfach zwischen pending und in_progress wechseln.
//! Folgeereignisse enthalten nur die geänderten Felder.
use crate::standalone::output;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub struct Tool {
    pub name: String,
    pub input: Value,
}

pub trait Tools {
    fn translate(&self, call: &Value) -> Option<Tool>;
    fn result(&self, call: &Value) -> (String, bool);
    fn plan<'a>(&self, call: &'a Value) -> Option<&'a str>;
}

#[derive(Default)]
pub struct Updates {
    open: HashMap<String, Value>,
    finished: HashSet<String>,
    buffer: String,
    thinking: bool,
    pub last_text: String,
}

impl Updates {
    pub fn flush(&mut self, session: &str) -> Option<Value> {
        if self.buffer.is_empty() {
            return None;
        }
        let text = std::mem::take(&mut self.buffer);
        let block = if self.thinking {
            json!({"type":"thinking","thinking":text})
        } else {
            self.last_text = text;
            json!({"type":"text","text":self.last_text})
        };
        Some(output::assistant(session, vec![block], 0, 0))
    }

    pub fn receive(&mut self, session: &str, update: &Value, tools: &impl Tools) -> Vec<Value> {
        let mut lines = Vec::new();
        match update["sessionUpdate"].as_str() {
            Some(kind @ ("agent_message_chunk" | "agent_thought_chunk")) => {
                let thinking = kind == "agent_thought_chunk";
                if self.thinking != thinking {
                    lines.extend(self.flush(session));
                    self.thinking = thinking;
                }
                if let Some(text) = update["content"]["text"].as_str() {
                    self.buffer.push_str(text);
                }
            }
            Some("tool_call" | "tool_call_update") => {
                lines.extend(self.flush(session));
                self.tool(session, update, tools, &mut lines);
            }
            _ => {}
        }
        lines
    }

    pub fn complete_call(&self, update: &Value) -> Value {
        let mut call = update["toolCallId"]
            .as_str()
            .and_then(|id| self.open.get(id))
            .cloned()
            .unwrap_or_default();
        if let Some(fields) = update.as_object() {
            for (key, value) in fields {
                if !value.is_null() {
                    call[key] = value.clone();
                }
            }
        }
        call
    }

    fn tool(&mut self, session: &str, update: &Value, tools: &impl Tools, lines: &mut Vec<Value>) {
        let Some(id) = update["toolCallId"].as_str() else {
            return;
        };
        if self.finished.contains(id) {
            return;
        }
        let first = !self.open.contains_key(id);
        let call = self.complete_call(update);
        let done = matches!(call["status"].as_str(), Some("completed" | "failed"));
        let Some(tool) = tools.translate(&call) else {
            self.finished.insert(id.into());
            return;
        };
        let mut uses = Vec::new();
        if first {
            uses.push(json!({"type":"tool_use","id":id,"name":tool.name,"input":tool.input}));
        }
        if !done {
            if first {
                lines.push(output::assistant(session, uses, 0, 0));
            }
            self.open.insert(id.into(), call);
            return;
        }
        self.open.remove(id);
        self.finished.insert(id.into());
        let (text, error) = tools.result(&call);
        let mut ids = vec![id.to_owned()];
        if tool.name == "Edit" {
            for (i, diff) in call["content"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|d| d["type"] == "diff")
                .enumerate()
                .skip(1)
            {
                let extra = format!("{id}-{i}");
                uses.push(json!({"type":"tool_use","id":extra,"name":"Edit","input":{
                    "file_path":path(&diff["path"]),"old_string":diff["oldText"],"new_string":diff["newText"]}}));
                ids.push(extra);
            }
        }
        if !uses.is_empty() {
            lines.push(output::assistant(session, uses, 0, 0));
        }
        let results = ids
            .into_iter()
            .map(
                |id| json!({"type":"tool_result","tool_use_id":id,"content":text,"is_error":error}),
            )
            .collect();
        lines.push(output::tool_results(session, None, results, None));
        if !error && let Some(plan) = tools.plan(&call) {
            self.last_text = plan.to_owned();
            lines.push(output::assistant(
                session,
                vec![json!({"type":"text","text":plan})],
                0,
                0,
            ));
        }
    }
}

pub fn path(value: &Value) -> String {
    let raw = value.as_str().unwrap_or_default();
    let raw = match raw.as_bytes() {
        [b'/', b'a'..=b'z' | b'A'..=b'Z', b':', b'/', ..] => &raw[1..],
        _ => raw,
    };
    crate::filesystem::native_path(raw)
        .to_string_lossy()
        .into_owned()
}
