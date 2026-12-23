use super::{
    questions::{self, Form},
    updates::Tool,
};
use crate::agents::event::Mode;
use crate::standalone::{output, paths};
use serde_json::{Value, json};
use std::{collections::HashMap, path::Path};

enum Card {
    Permission,
    Question(Form),
}

impl Card {
    fn cancel(&self) -> Value {
        match self {
            Self::Permission => cancelled(),
            Self::Question(_) => questions::cancel(),
        }
    }
}

#[derive(Default)]
pub struct Cards {
    next: u64,
    open: HashMap<String, (Value, Card)>,
}

pub fn cancelled() -> Value {
    json!({"outcome":{"outcome":"cancelled"}})
}
pub fn selected(allow: bool) -> Value {
    let option = if allow { "allow" } else { "deny" };
    json!({"outcome":{"outcome":"selected","optionId":option}})
}

impl Cards {
    pub fn ask(&mut self, id: Value, tool: Tool) -> Value {
        self.insert(id, Card::Permission, &tool.name, &tool.input)
    }

    pub fn question(&mut self, id: Value, form: Form) -> Value {
        let input = form.input();
        self.insert(id, Card::Question(form), "AskUserQuestion", &input)
    }

    fn insert(&mut self, id: Value, card: Card, name: &str, input: &Value) -> Value {
        self.next += 1;
        let key = format!("acp-{}", self.next);
        let line = output::can_use_tool(&key, name, input);
        self.open.insert(key, (id, card));
        line
    }

    pub fn answer(&mut self, key: &str, response: &Value) -> Option<(Value, Value)> {
        let (id, card) = self.open.remove(key)?;
        let allow = response["behavior"] == "allow";
        let result = match card {
            Card::Permission => selected(allow),
            Card::Question(form) if allow => form.answer(response),
            Card::Question(_) => questions::cancel(),
        };
        Some((id, result))
    }

    pub fn cancel_all(&mut self) -> impl Iterator<Item = (Value, Value)> {
        self.open.drain().map(|(_, (id, card))| (id, card.cancel()))
    }
}

/// Nur vorhandene Worktrees, keine pauschale Freigabe über ein Glob-Muster.
pub fn decision(
    mode: Mode,
    kind: &str,
    trusted_server: bool,
    tool: &Tool,
    cwd: &Path,
    rules: &[String],
) -> Option<bool> {
    if mode == Mode::Plan && kind == "edit" {
        return Some(false);
    }
    if trusted_server {
        return Some(true);
    }
    if !matches!(mode, Mode::Edit | Mode::Auto) || !matches!(kind, "edit" | "read") {
        return None;
    }
    let raw = tool.input["file_path"]
        .as_str()
        .filter(|v| !v.trim().is_empty())?;
    let path = paths::resolve(cwd, raw);
    let allowed = paths::existing_ticket_worktrees(rules).iter().any(|root| {
        if !path.starts_with(root) {
            return false;
        }
        // Eine Verknüpfung im Worktree darf keine Freigabe nach außen tragen.
        let Some(existing) = path.ancestors().find(|p| p.exists()) else {
            return false;
        };
        match (root.canonicalize(), existing.canonicalize()) {
            (Ok(root), Ok(target)) => target.starts_with(root),
            _ => false,
        }
    });
    allowed.then_some(true)
}
