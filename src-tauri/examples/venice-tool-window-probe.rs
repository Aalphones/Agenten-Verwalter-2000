//! Netzfreie Probe für die tatsächlich in Autark verwendete Werkzeugauswahl.
#[path = "../src/standalone/mcp/window.rs"]
mod window;

use serde_json::{Value, json};
use window::{SEARCH_TOOL, ToolPolicy, ToolWindow, VENICE_TOOL_LIMIT};

fn tool(name: &str) -> Value {
    json!({"type":"function","function":{"name":name,"description":"synthetic catalog","parameters":{"type":"object","properties":{"payload":{"type":"string"}}}}})
}
fn names(tools: &[Value]) -> Vec<&str> {
    tools
        .iter()
        .filter_map(|tool| tool.pointer("/function/name").and_then(Value::as_str))
        .collect()
}
fn call(name: &str) -> Value {
    json!({"id":"call","type":"function","function":{"name":name,"arguments":"{}"}})
}
fn main() -> Result<(), String> {
    let builtin: Vec<Value> = (0..14).map(|i| tool(&format!("builtin_{i}"))).collect();
    let mcp: Vec<Value> = (0..240)
        .map(|i| tool(&format!("mcp__test__tool_{i:03}")))
        .collect();
    let policy = ToolPolicy::from_config(true, None)?;
    assert_eq!(policy.max_tools, Some(150));
    assert!(!policy.lazy);
    assert_eq!(
        ToolPolicy::from_config(true, Some("200"))?.max_tools,
        Some(150)
    );
    assert!(ToolPolicy::from_config(true, Some("200"))?.lazy);
    assert!(ToolPolicy::from_config(true, Some("0")).is_err());
    assert!(ToolPolicy::from_config(false, Some("invalid")).is_err());
    assert!(policy.check_count(151).is_err());
    assert!(policy.check_count(150).is_ok());
    let uncapped = ToolPolicy::from_config(false, None)?;
    assert!(uncapped.max_tools.is_none());
    assert!(!uncapped.lazy);
    assert!(uncapped.check_count(254).is_ok());
    let ordinary =
        ToolWindow::default().prepare(builtin.clone(), mcp.clone(), &[], uncapped, &[])?;
    assert_eq!(ordinary.len(), 254);
    assert_eq!(&ordinary[builtin.len()..], &mcp);
    let custom = ToolPolicy::from_config(false, Some("64"))?;
    assert_eq!(custom.max_tools, Some(64));
    assert!(custom.lazy);
    let mut custom_window = ToolWindow::default();
    let sparse = custom_window.prepare(builtin.clone(), mcp[..50].to_vec(), &[], custom, &[])?;
    assert_eq!(sparse.len(), builtin.len() + 1);
    assert!(names(&sparse).contains(&SEARCH_TOOL));
    custom_window.search(&mcp[..50], &json!({"load":["mcp__test__tool_049"]}))?;
    let custom_loaded =
        custom_window.prepare(builtin.clone(), mcp[..50].to_vec(), &[], custom, &[])?;
    assert!(custom_loaded.contains(&mcp[49]));
    assert!(custom_loaded.len() <= 64);
    assert!(custom.check_count(65).is_err());
    assert!(
        custom_window
            .prepare(
                builtin.clone(),
                mcp.clone(),
                &[],
                ToolPolicy::from_config(false, Some("14"))?,
                &[]
            )
            .is_err()
    );
    let required = vec!["mcp__test__tool_049".to_owned()];
    let direct = ToolWindow::default().prepare(
        builtin.clone(),
        mcp[..50].to_vec(),
        &[],
        custom,
        &required,
    )?;
    assert!(direct.contains(&mcp[49]));
    assert_eq!(direct.len(), builtin.len() + 2);
    let only_required = ToolWindow::default().prepare(
        builtin.clone(),
        vec![mcp[49].clone()],
        &[],
        ToolPolicy::from_config(false, Some("15"))?,
        &required,
    )?;
    assert_eq!(only_required.len(), 15);
    assert!(only_required.contains(&mcp[49]));
    assert!(!names(&only_required).contains(&SEARCH_TOOL));
    let mut window = ToolWindow::default();
    let first = window.prepare(builtin.clone(), mcp[..136].to_vec(), &[], policy, &[])?;
    assert_eq!(first.len(), VENICE_TOOL_LIMIT);
    assert!(!window.is_active());
    assert!(!names(&first).contains(&SEARCH_TOOL));
    let history = vec![
        json!({"role":"assistant","tool_calls":[call("mcp__test__tool_135")]}),
        json!({"role":"tool","tool_call_id":"call","content":"original result"}),
    ];
    let before = history.clone();
    let second = window.prepare(builtin.clone(), mcp.clone(), &history, policy, &[])?;
    assert!(window.is_active());
    assert!(second.len() <= VENICE_TOOL_LIMIT);
    assert!(names(&second).contains(&"mcp__test__tool_135"));
    assert!(names(&second).contains(&SEARCH_TOOL));
    assert_eq!(&second[..builtin.len()], &builtin);
    assert_eq!(history, before);
    let found: Value = serde_json::from_str(&window.search(&mcp, &json!({"query":"tool_23"}))?)
        .map_err(|e| e.to_string())?;
    assert_eq!(found["matching_tools"], 10);
    let third = window.prepare(builtin.clone(), mcp.clone(), &history, policy, &[])?;
    for tool in &mcp[230..240] {
        assert!(third.contains(tool));
    }
    let page: Value =
        serde_json::from_str(&window.search(&mcp, &json!({"query":"", "offset":220}))?)
            .map_err(|e| e.to_string())?;
    assert_eq!(page["matching_tools"], 240);
    assert!(page["next_offset"].is_null());
    assert_eq!(page["tools"].as_array().map(Vec::len), Some(20));
    assert!(
        window
            .search(&mcp, &json!({"load":["mcp__test__denied"]}))
            .is_err()
    );
    window.search(&mcp, &json!({"load":["mcp__test__tool_239"]}))?;
    let full_history = vec![
        json!({"role":"assistant","tool_calls":(0..136).map(|i| call(&format!("mcp__test__tool_{i:03}"))).chain([call(SEARCH_TOOL)]).collect::<Vec<_>>()}),
    ];
    window.search(&mcp, &json!({"load":["mcp__test__tool_200"]}))?;
    let fourth = window.prepare(builtin.clone(), mcp.clone(), &full_history, policy, &[])?;
    assert!(fourth.contains(&mcp[200]));
    assert!(fourth.len() <= VENICE_TOOL_LIMIT);
    assert!(fourth.contains(&mcp[239]));
    assert!(names(&fourth).contains(&SEARCH_TOOL));
    assert_eq!(&fourth[..builtin.len()], &builtin);
    // Disconnected/denied entries disappear on the next search and request, not the history.
    let disconnected =
        window.prepare(builtin.clone(), mcp[..239].to_vec(), &history, policy, &[])?;
    assert!(!disconnected.contains(&mcp[239]));
    assert!(
        window
            .search(&mcp[..239], &json!({"load":["mcp__test__tool_239"]}))
            .is_err()
    );
    let too_many = (0..150).map(|i| tool(&format!("builtin_{i}"))).collect();
    assert!(
        window
            .prepare(too_many, mcp.clone(), &[], policy, &[])
            .is_err()
    );
    let mut duplicate = mcp.clone();
    duplicate.push(mcp[0].clone());
    assert!(
        window
            .prepare(builtin, duplicate, &[], policy, &[])
            .is_err()
    );
    println!(
        "PASS: provider defaults, forced sparse opt-in below cap, count guard; late MCP connection 150→254, bounded search/page/exact load, preserved builtins/history/schema, disconnect/denial/collision and overflow guard"
    );
    Ok(())
}
