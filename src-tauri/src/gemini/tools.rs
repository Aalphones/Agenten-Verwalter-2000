use super::mcp::ACCESS_SERVER;
use crate::acp::updates::{Tool, Tools, path};
use crate::translator::mcp::McpStatus;
use serde_json::{Value, json};

/// Die Änderungen eines `edit_file`: eine in `Target`/`Replacement` oder mehrere in `Edits`, das
/// `agy` als JSON-Text schickt. `None`, wenn `Edits` nicht lesbar oder leer ist.
pub(super) fn replacements(args: &Value) -> Option<Vec<Value>> {
    let edits = &args["Edits"];
    if edits.is_null() {
        return Some(vec![args.clone()]);
    }
    let list: Vec<Value> = match edits.as_str() {
        Some(text) => serde_json::from_str(text).ok()?,
        None => edits.as_array()?.clone(),
    };
    (!list.is_empty()).then_some(list)
}

#[derive(Default)]
pub struct GeminiTools {
    servers: Vec<String>,
    has_access: bool,
}

impl GeminiTools {
    pub fn from_mcp(mcp: &McpStatus) -> Self {
        Self {
            servers: mcp
                .enabled_servers()
                .map(|server| server.name.clone())
                .collect(),
            has_access: mcp.is_access_server(ACCESS_SERVER),
        }
    }

    /// Der MCP-Server, dessen Werkzeug der Aufruf nutzt.
    pub fn server_of<'a>(&'a self, call: &'a Value) -> Option<&'a str> {
        self.mcp(call).map(|(server, _)| server)
    }

    fn mcp<'a>(&'a self, call: &'a Value) -> Option<(&'a str, &'a str)> {
        let name = call["name"].as_str()?;
        if name == "call_mcp_tool" {
            let input = &call["rawInput"];
            return Some((input["ServerName"].as_str()?, input["ToolName"].as_str()?));
        }
        let rest = name.strip_prefix("mcp_")?;
        self.servers
            .iter()
            .filter_map(|server| {
                let tool = rest.strip_prefix(server.as_str())?.strip_prefix('_')?;
                Some((server.as_str(), tool))
            })
            .max_by_key(|(server, _)| server.len())
    }

    pub fn is_verwalter(&self, call: &Value) -> bool {
        self.has_access
            && self
                .server_of(call)
                .is_some_and(|server| server == ACCESS_SERVER)
    }
}

impl Tools for GeminiTools {
    fn translate(&self, call: &Value) -> Option<Tool> {
        let input = &call["rawInput"];
        let name = call["name"]
            .as_str()
            .unwrap_or_else(|| match call["kind"].as_str() {
                Some("execute") => "run_command",
                Some("edit") if input.get("Content").is_some() => "write_file",
                Some("edit") => "edit_file",
                Some("read") => "read_file",
                _ => "Unbekanntes Werkzeug",
            });
        if let Some((server, tool)) = self.mcp(call) {
            let mut args = if name == "call_mcp_tool" {
                input["Arguments"].clone()
            } else {
                input.clone()
            };
            if name != "call_mcp_tool"
                && let Some(fields) = args.as_object_mut()
            {
                fields.remove("toolSummary");
            }
            return Some(Tool {
                name: format!("mcp__{server}__{tool}"),
                input: args,
            });
        }
        let description = input["toolSummary"]
            .as_str()
            .or_else(|| call["title"].as_str())
            .unwrap_or_default();
        let file = path(&input["Path"]);
        let (name, input) = match name {
            "ask_question" => return None,
            "run_command" => (
                "Bash",
                json!({"command":input["CommandLine"],"description":description}),
            ),
            "write_file" => (
                "Write",
                json!({"file_path":file,"content":input["Content"]}),
            ),
            "edit_file" if input["Edits"].is_null() => (
                "Edit",
                json!({"file_path":file,"old_string":input["Target"],"new_string":input["Replacement"]}),
            ),
            "edit_file" => {
                let edits: Vec<Value> = replacements(input)
                    .unwrap_or_default()
                    .iter()
                    .map(|edit: &Value| json!({"old_string":edit["Target"],"new_string":edit["Replacement"]}))
                    .collect();
                ("MultiEdit", json!({"file_path":file,"edits":edits}))
            }
            "read_file" => ("Read", json!({"file_path":file})),
            "invoke_subagent" => (
                "Agent",
                json!({"description":input["Role"],"prompt":input["Prompt"],"subagent_type":input["TypeName"]}),
            ),
            other => (other, input.clone()),
        };
        Some(Tool {
            name: name.into(),
            input,
        })
    }

    fn result(&self, call: &Value) -> (String, bool) {
        let failed = call["status"] == "failed";
        let raw = &call["rawOutput"];
        let content = call["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|block| {
                block["content"]["text"]
                    .as_str()
                    .or_else(|| block["text"].as_str())
            })
            .collect::<Vec<_>>()
            .join("\n");
        let text = raw["output"]
            .as_str()
            .or_else(|| raw.as_str())
            .unwrap_or(&content);
        if call["name"] == "run_command" {
            // Bei leerer Ausgabe fehlt die zweite Überschrift.
            let body = text
                .strip_prefix("Command exited with code ")
                .and_then(|rest| rest.split_once(".\n\n"))
                .map_or(text, |(_, body)| body);
            let text = body.strip_prefix("Command output:\n").unwrap_or(body);
            if let Some(code) = raw["exit_code"].as_i64()
                && code != 0
            {
                return (format!("Exit code {code}\n{text}"), true);
            }
            return (text.into(), failed);
        }
        (text.into(), failed)
    }

    fn plan<'a>(&self, call: &'a Value) -> Option<&'a str> {
        let input = &call["rawInput"];
        if call["name"] == "write_file" && !input["ArtifactMetadata"].is_null() {
            input["Content"].as_str()
        } else {
            None
        }
    }
}
