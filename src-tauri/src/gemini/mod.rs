//! Alles, was nur `agy` betrifft: der Unterbefehl `gemini` und die Abfragen außerhalb einer
//! Session. Nur `agy` selbst greift auf das Google-Konto zu.
pub mod cli;
pub mod hook_adapter;
mod hook_file;
pub mod instructions;
pub mod limits;
mod mcp;
pub mod models;
mod options;
mod session;
mod tokens;
mod tools;
pub mod usage;

use crate::acp;
use crate::agents::gemini::find_agy;
use crate::standalone::{
    EXIT_START_FAILED,
    args::{self, AgentArgs, Start},
    home_dir,
};
use crate::translator::{
    files,
    mcp::McpStatus,
    rpc::{Peer, RpcClient},
};
use serde_json::{Map, Value, json};
use std::{
    env,
    path::{Path, PathBuf},
};

pub const SUBCOMMAND: &str = "gemini";
pub const EXE_VARIABLE: &str = "VERWALTER_GEMINI_EXE";
pub const MCP_ACCESS_VARIABLE: &str = "VERWALTER_GEMINI_MCP_ACCESS";
pub const MCP_OFF_VARIABLE: &str = "VERWALTER_GEMINI_MCP_OFF";
pub const PROBE_DIR: &str = "VERWALTER_GEMINI_PROBE_DIR";
/// Unterordner des Probe-Ordners, der für die Probe als Benutzerordner gilt.
const PROBE_HOME: &str = "home";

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
            env: vec![(cli::AUTO_UPDATE_OFF_VARIABLE.into(), "1".into())],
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

/// Was eine geöffnete Session mitbringt.
struct Opened {
    /// Die Session des Verwalters.
    id: String,
    /// Die Session von `agy`.
    remote: String,
    /// Antwort auf `session/new` bzw. `session/resume`.
    config: Value,
    /// Ein neu mitgeschicktes Anweisungspaket, das sich die Sitzungsdatei noch merken muss.
    sent_package: Option<SentPackage>,
}

/// Gemerkt wird das Paket erst nach einem beantworteten Turn: hat `agy` es bis dahin nicht
/// gespeichert, schickt das nächste Fortsetzen es noch einmal.
struct SentPackage {
    file: PathBuf,
    hash: String,
}

impl SentPackage {
    fn remember(&self, remote: &str) -> Result<(), String> {
        write_session(&self.file, remote, Some(&self.hash))
    }
}

fn write_session(file: &Path, remote: &str, hash: Option<&str>) -> Result<(), String> {
    files::write_session_file(file, &json!({"sessionId":remote,"instructionsHash":hash}))
}

/// Woher Anweisungen, Skills und MCP-Server kommen. Die Probe bringt einen eigenen Ordner mit,
/// damit nichts Persönliches an Google geht.
fn home_folder() -> PathBuf {
    match env::var_os(PROBE_DIR) {
        Some(dir) => PathBuf::from(dir).join(PROBE_HOME),
        None => home_dir().unwrap_or_default(),
    }
}

fn open(
    rpc: &RpcClient,
    args: &AgentArgs,
    cwd: &Path,
    home: &Path,
    servers: &McpStatus,
) -> Result<Opened, String> {
    let (id, method) = match &args.start {
        Start::New(id) => (id, "session/new"),
        Start::Resume(id) => (id, "session/resume"),
        Start::None => return Err("--session-id oder --resume fehlt".into()),
    };
    let file = match env::var_os(PROBE_DIR) {
        Some(dir) => PathBuf::from(dir).join(format!("{id}.json")),
        None => session_file(id).ok_or("Benutzerordner unbekannt")?,
    };
    let mut params = json!({
        "cwd": cwd,
        "additionalDirectories": args.add_dirs,
        "mcpServers": mcp::servers(servers)
    });
    let mut known_hash: Option<String> = None;
    let previous = if matches!(args.start, Start::Resume(_)) {
        let saved = files::read_session_file(&file)?;
        let remote = saved["sessionId"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("Gemini-Sitzungsdatei ohne sessionId")?;
        params["sessionId"] = json!(remote);
        known_hash = saved["instructionsHash"].as_str().map(str::to_owned);
        Some(remote.to_owned())
    } else {
        if file.exists() {
            return Err(format!(
                "Für die Session {id} gibt es schon einen Gemini-Verlauf"
            ));
        }
        None
    };
    let package = instructions::package(args, cwd, home);
    let hash = instructions::hash(&package);
    let is_new_package = known_hash.as_deref() != Some(hash.as_str());
    let mut extension = Map::new();
    if is_new_package {
        let append = if previous.is_some() {
            instructions::replacement(&package)
        } else {
            package
        };
        extension.insert("systemPrompt".into(), json!({ "append": append }));
    }
    let eager = mcp::eager_servers(servers);
    if !eager.is_empty() {
        extension.insert("eagerMcpServers".into(), json!(eager));
    }
    params["_meta"] = json!({ "antigravity": extension });
    if env::var_os(PROBE_DIR).is_some() {
        trace_open(method, &params);
    }
    let result = acp::call(rpc, method, params).map_err(|error| {
        if error.contains("Authentication required") {
            "Gemini ist nicht angemeldet — melde dich in den Einstellungen unter „Gemini-Konto“ an."
                .to_owned()
        } else {
            mcp::redacted(servers, &error)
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
        write_session(&file, &remote, None)?;
    }
    Ok(Opened {
        id: id.clone(),
        remote,
        config: result,
        sent_package: is_new_package.then_some(SentPackage { file, hash }),
    })
}

/// Mitschnitt der Probe: was an Zusatz und Servern hinausgeht, ohne deren Zugangsdaten.
fn trace_open(method: &str, params: &Value) {
    let extension = &params["_meta"]["antigravity"];
    let append = extension["systemPrompt"]["append"].as_str();
    let servers: Vec<&str> = params["mcpServers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|server: &Value| server["name"].as_str())
        .collect();
    let summary = append.map_or_else(
        || "keiner".to_owned(),
        |text: &str| {
            format!(
                "{} Zeichen, beginnt mit „{}“",
                text.chars().count(),
                text.lines().next().unwrap_or_default()
            )
        },
    );
    eprintln!(
        "Mitschnitt: {method} · Zusatz: {summary} · MCP: {servers:?} · eager: {}",
        extension["eagerMcpServers"]
    );
}
