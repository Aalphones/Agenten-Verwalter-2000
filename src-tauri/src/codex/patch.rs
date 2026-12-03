use std::path::Path;

use serde_json::{Value, json};

use crate::standalone::paths::resolve;

pub struct Change {
    pub tool: &'static str,
    pub input: Value,
}

/// Validate the entire patch before dispatching its first file.
pub fn changes(text: &str, cwd: &Path) -> Option<Vec<Change>> {
    let mut lines = text.lines().peekable();
    if lines.next()? != "*** Begin Patch" || !cwd.is_absolute() {
        return None;
    }
    let mut result = Vec::new();
    loop {
        let header = lines.next()?;
        if header == "*** End Patch" {
            return (lines.next().is_none() && !result.is_empty()).then_some(result);
        }
        let (kind, path) = header.strip_prefix("*** ")?.split_once(": ")?;
        if path.trim().is_empty() {
            return None;
        }
        let path = resolve(cwd, path);
        let target = lines
            .peek()
            .and_then(|line| line.strip_prefix("*** Move to: "));
        if target.is_some() {
            lines.next();
        }
        if target.is_some_and(|name| name.trim().is_empty() || kind != "Update File") {
            return None;
        }
        let mut old = String::new();
        let mut new = String::new();
        while let Some(line) = lines.next_if(|line| !line.starts_with("*** ")) {
            if kind == "Update File" && (line == "@@" || line.starts_with("@@ ")) {
                continue;
            }
            if let Some(value) = line.strip_prefix('+') {
                if kind == "Delete File" {
                    return None;
                }
                new.push_str(value);
                new.push('\n');
            } else if kind == "Update File" {
                if let Some(value) = line.strip_prefix(' ') {
                    new.push_str(value);
                    new.push('\n');
                    old.push_str(value);
                } else {
                    old.push_str(line.strip_prefix('-')?);
                }
                old.push('\n');
            } else {
                return None;
            }
        }
        if kind == "Update File" {
            lines.next_if_eq(&"*** End of File");
        }
        let (tool, input) = match kind {
            "Add File" => ("Write", json!({"file_path":path, "content":new})),
            "Update File" | "Delete File" => (
                "Edit",
                json!({"file_path":path, "old_string":old, "new_string":new}),
            ),
            _ => return None,
        };
        result.push(Change { tool, input });
        if let Some(target) = target {
            result.push(Change {
                tool: "Write",
                input: json!({"file_path":resolve(cwd,target), "content":new}),
            });
        }
    }
}
