//! Unterbefehl gemini. Nur agy selbst greift auf das Google-Konto zu.
mod options;
mod session;
mod tokens;
mod tools;

use crate::acp;
use crate::agents::gemini::find_agy;
use crate::standalone::{
    EXIT_START_FAILED,
    args::{self, AgentArgs, Start},
};
use crate::translator::{
    files,
    rpc::{Peer, RpcClient},
};
use serde_json::{Value, json};
use std::{
    env,
    path::{Path, PathBuf},
};

pub const SUBCOMMAND: &str = "gemini";
pub const EXE_VARIABLE: &str = "VERWALTER_GEMINI_EXE";
pub const MCP_ACCESS_VARIABLE: &str = "VERWALTER_GEMINI_MCP_ACCESS";
pub const MCP_OFF_VARIABLE: &str = "VERWALTER_GEMINI_MCP_OFF";
pub const PROBE_DIR: &str = "VERWALTER_GEMINI_PROBE_DIR";

pub fn session_file(id: &str) -> Option<PathBuf> {
    files::session_file(SUBCOMMAND, id)
}

pub fn run(raw: Vec<String>) -> i32 {
    let result = args::parse(&raw).and_then(|args| {
        let exe = env::var_os(EXE_VARIABLE)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(find_agy)
            .ok_or_else(|| crate::error::CommandError::GeminiNotFound.to_string())?;
        let peer = Peer {
            exe,
            args: vec!["acp".into()],
            name: "Gemini",
            sends_version: true,
            env: vec![("AGY_CLI_DISABLE_AUTO_UPDATE".into(), "1".into())],
        };
        session::run(args, &peer)
    });
    match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            EXIT_START_FAILED
        }
    }
}

fn open(rpc: &RpcClient, args: &AgentArgs, cwd: &Path) -> Result<(String, String, Value), String> {
    let (id, method) = match &args.start {
        Start::New(id) => (id, "session/new"),
        Start::Resume(id) => (id, "session/resume"),
        Start::None => return Err("--session-id oder --resume fehlt".into()),
    };
    let file = match env::var_os(PROBE_DIR) {
        Some(dir) => PathBuf::from(dir).join(format!("{id}.json")),
        None => session_file(id).ok_or("Benutzerordner unbekannt")?,
    };
    let mut params = json!({"cwd":cwd,"additionalDirectories":args.add_dirs,"mcpServers":[]});
    let previous = if matches!(args.start, Start::Resume(_)) {
        let saved = files::read_session_file(&file)?;
        let remote = saved["sessionId"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("Gemini-Sitzungsdatei ohne sessionId")?;
        params["sessionId"] = json!(remote);
        Some(remote.to_owned())
    } else {
        if file.exists() {
            return Err(format!(
                "Für die Session {id} gibt es schon einen Gemini-Verlauf"
            ));
        }
        None
    };
    let result = acp::call(rpc, method, params).map_err(|error| {
        if error.contains("Authentication required") {
            "Gemini ist nicht angemeldet — melde dich in den Einstellungen unter „Gemini-Konto“ an."
                .to_owned()
        } else {
            error
        }
    })?;
    // resume bestätigt den Verlauf auch ohne sessionId in der Antwort.
    let remote = previous
        .or_else(|| {
            result["sessionId"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        })
        .ok_or("Gemini antwortet ohne sessionId")?;
    if matches!(args.start, Start::New(_)) {
        files::write_session_file(&file, &json!({"sessionId":remote,"instructionsHash":null}))?;
    }
    Ok((id.clone(), remote, result))
}
