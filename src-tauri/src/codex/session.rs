//! Hauptschleife des Übersetzers: Zeilen vom Verwalter, Nachrichten von Codex, je ein Turn.
//!
//! Alles läuft auf einem Thread: Codex arbeitet den Turn selbst ab und meldet ihn über
//! Benachrichtigungen, die Hauptschleife übersetzt sie nur. Nachrichten, die während eines Turns
//! eintreffen, warten in der Schlange und werden danach je als eigener Turn verarbeitet.
use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::approvals::{self, Answer, Approvals};
use super::hook_registration::{self, HookRegistration};
use super::limits::{self, LimitWindows};
use super::mcp::{self, McpStatus};
use super::models;
use super::rpc::{Incoming, RpcClient};
use super::tokens::{self, TokenCount};
use super::{input, instructions, items, policy, thread_file};
use crate::agents::event::{Effort, Mode};
use crate::agents::models::AgentModel;
use crate::standalone::args::{self, AgentArgs, Start};
use crate::standalone::output::{self, Output};
use crate::standalone::session::skill_root;
use crate::standalone::{EXIT_START_FAILED, SCRATCHPAD_VARIABLE, fallback_scratchpad, home_dir};

const CALL_TIMEOUT: Duration = Duration::from_secs(60);
const BYTE_ORDER_MARK: char = '\u{feff}';
/// Steht statt eines Fehlersatzes, wenn Codex einen Turn ohne Begründung scheitern lässt.
const UNKNOWN_FAILURE: &str = "Codex hat den Turn ohne Fehlermeldung abgebrochen.";
const CODEX_CLOSED: &str = "Codex wurde beendet.";
const EMPTY_MESSAGE: &str = "Die Nachricht enthält nichts, das Codex bekommen könnte.";

const AGENT_MESSAGE: &str = "agentMessage";
const FILE_CHANGE: &str = "fileChange";
const CONTEXT_COMPACTION: &str = "contextCompaction";
const NO_REVIEW_FOLDER: &str = "/codex-review braucht mindestens ein Repository in der Session.";
/// Antwort auf Steueranfragen des MCP-Dialogs, die Codex nicht anbietet.
const NOT_IN_CODEX: &str = "In Codex nicht verfügbar.";
/// Benachrichtigungen, die der Verwalter nicht braucht: Stück-für-Stück-Ausgaben (er zeigt fertige
/// Blöcke) und Statusmeldungen.
const SILENT_NOTIFICATIONS: [&str; 8] = [
    "hook/started",
    "item/autoApprovalReview/started",
    "item/autoApprovalReview/completed",
    "guardianWarning",
    "thread/status/changed",
    "turn/diff/updated",
    "item/mcpToolCall/progress",
    "item/fileChange/patchUpdated",
];
/// So enden die Stück-für-Stück-Benachrichtigungen (`item/reasoning/textDelta`,
/// `item/agentMessage/delta`).
const DELTA_SUFFIXES: [&str; 2] = ["Delta", "/delta"];

enum Input {
    Line(String),
    Codex(Incoming),
    StdinClosed,
}

/// Was ein Turn ist: eine gewöhnliche Nachricht oder einer der Befehle des Übersetzers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TurnKind {
    Message,
    Compact,
    Review,
}

/// Ein laufender Turn. Nach `interrupt` ist er für den Verwalter schon beendet (`is_aborted`), bis
/// Codex ihn mit `turn/completed` abschließt — erst dann beginnt der nächste.
struct ActiveTurn {
    /// Leer, bis `turn/started` die ID nennt: `thread/compact/start` antwortet ohne.
    id: String,
    last_text: String,
    /// Fehlersatz aus einer `error`-Benachrichtigung, falls `turn/completed` selbst keinen trägt.
    error: Option<String>,
    is_aborted: bool,
    kind: TurnKind,
    /// Tokenstand beim Start eines Zusammenfassens, für `pre_tokens` der Trennzeile.
    compact_before: Option<u64>,
}

impl ActiveTurn {
    fn new(id: String, kind: TurnKind) -> ActiveTurn {
        ActiveTurn {
            id,
            last_text: String::new(),
            error: None,
            is_aborted: false,
            kind,
            compact_before: None,
        }
    }
}

struct ChildTrail {
    parent: String,
    seen: HashSet<(String, String)>,
}

struct Session {
    children: HashMap<String, ChildTrail>,
    output: Output,
    rpc: RpcClient,
    session_id: String,
    thread_id: String,
    /// Modell, das Codex für den Thread meldet — steht in jeder `result`-Zeile.
    model: String,
    /// Mit `set_model` gewählt; gilt ab dem nächsten `turn/start`.
    requested_model: Option<String>,
    /// Mit `--effort` oder `set_effort` gewählt; gilt ab dem nächsten `turn/start`.
    requested_effort: Option<Effort>,
    /// Die Modelle, die Codex anbietet; leer, wenn `model/list` scheiterte.
    models: Vec<AgentModel>,
    /// Letzte Token-Zählung des Threads; `None`, bis Codex die erste meldet.
    tokens: Option<TokenCount>,
    /// Kontingent-Fenster des Kontos, für die Reset-Zeit eines Limit-Stopps.
    limit_windows: LimitWindows,
    mode: Mode,
    cwd: PathBuf,
    add_dirs: Vec<PathBuf>,
    /// Benutzerordner und Repositories, in denen `/name` Skills und Befehle sucht.
    home: PathBuf,
    skill_roots: Vec<(String, PathBuf)>,
    scratchpad: PathBuf,
    /// Muster der Ticket-Worktrees aus `--allowedTools`; sie bestimmen mit, wohin Codex schreiben darf.
    allowed_rules: Vec<String>,
    queue: VecDeque<Value>,
    turn: Option<ActiveTurn>,
    approvals: Approvals,
    mcp: McpStatus,
    /// Werkzeugnamen je Server aus `mcpServerStatus/list`; `None`: neu abfragen.
    mcp_tool_names: Option<HashMap<String, Vec<String>>>,
    /// Hinweis, dass Hooks nicht greifen; erscheint mit dem ersten Turn einmal im Chat.
    hook_warning: Option<String>,
    /// Dateien eines `fileChange`-Elements nach Element-ID, bis sein Turn endet: die Freigabe-Anfrage
    /// nennt sie nicht selbst.
    changed_files: HashMap<String, Vec<String>>,
    /// Zählt die `TodoWrite`-Aufrufe aus Plan-Änderungen, damit jeder eine eigene ID hat.
    plan_updates: u64,
    /// Benachrichtigungen und Elemente, die schon einmal als unbekannt gemeldet wurden.
    reported_methods: HashSet<String>,
}

pub fn run(args: AgentArgs, exe: &Path) -> i32 {
    let cwd = match env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            eprintln!("Arbeitsordner unbekannt: {error}");
            return EXIT_START_FAILED;
        }
    };
    let (sender, receiver) = mpsc::channel::<Input>();
    let codex_sender = sender.clone();
    let rpc = match RpcClient::start(exe, &cwd, move |message: Incoming| {
        let _ = codex_sender.send(Input::Codex(message));
    }) {
        Ok(rpc) => rpc,
        Err(error) => {
            eprintln!("Codex startet nicht ({}): {error}", exe.display());
            return EXIT_START_FAILED;
        }
    };
    let home = home_dir().unwrap_or_default();
    // Was Codex beim Start der Server meldet, wartet im Kanal, bis die Hauptschleife läuft.
    let mcp = McpStatus::load(&home, &cwd, &args);
    let started = rpc.initialize().and_then(|()| {
        let hooks = HookRegistration::prepare(&rpc, &home, &cwd, &args.add_dirs);
        let opened = open_thread(&rpc, &args, &cwd, &mcp, &hooks)?;
        Ok((opened, hooks))
    });
    let ((session_id, thread_id, model), hooks) = match started {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("{error}");
            rpc.shutdown();
            return EXIT_START_FAILED;
        }
    };
    let hook_warning = hooks.warning(&rpc, &thread_id);
    if let Some(warning) = &hook_warning {
        eprintln!("{warning}");
    }
    if let Err(error) = spawn_stdin_reader(sender) {
        eprintln!("Lese-Thread startet nicht: {error}");
        rpc.shutdown();
        return EXIT_START_FAILED;
    }
    let models = models::list(&rpc).unwrap_or_else(|error: String| {
        eprintln!("Modelle von Codex nicht lesbar: {error}");
        Vec::new()
    });
    let output = Output::default();
    let scratchpad = scratchpad(&session_id);
    output.line(&output::init(&session_id, &model, &cwd, &[], &scratchpad));
    // Der Arbeitsordner zuletzt: dort liegen die mitgelieferten Skills.
    let skill_roots: Vec<(String, PathBuf)> = args
        .add_dirs
        .iter()
        .chain([&cwd])
        .map(|folder: &PathBuf| skill_root(folder))
        .collect();
    let mut session = Session {
        output,
        rpc,
        session_id,
        thread_id,
        model,
        requested_model: Some(args.model.clone()).filter(|id: &String| !id.is_empty()),
        requested_effort: args.effort,
        models,
        tokens: None,
        limit_windows: LimitWindows::default(),
        mode: args.mode,
        cwd,
        skill_roots,
        add_dirs: args.add_dirs,
        home,
        scratchpad,
        allowed_rules: args.allowed_rules,
        queue: VecDeque::new(),
        turn: None,
        approvals: Approvals::default(),
        mcp,
        mcp_tool_names: None,
        hook_warning,
        changed_files: HashMap::new(),
        plan_updates: 0,
        reported_methods: HashSet::new(),
        children: HashMap::new(),
    };
    let exit_code = session.run_loop(&receiver);
    session.rpc.shutdown();
    exit_code
}

/// Legt den Thread an bzw. setzt ihn fort; Rückgabe Session-ID, Thread-ID und Modell.
fn open_thread(
    rpc: &RpcClient,
    args: &AgentArgs,
    cwd: &Path,
    mcp: &McpStatus,
    hooks: &HookRegistration,
) -> Result<(String, String, String), String> {
    let cwd_text = cwd.to_string_lossy();
    match &args.start {
        Start::New(session_id) => {
            let file = thread_file(session_id).ok_or("Benutzerordner unbekannt")?;
            if file.exists() {
                return Err(format!(
                    "Für die Session {session_id} gibt es schon einen Codex-Thread ({})",
                    file.display()
                ));
            }
            let mut params = json!({
                "cwd": cwd_text,
                "approvalPolicy": policy::approval_policy(args.mode),
                "approvalsReviewer": policy::approvals_reviewer(args.mode),
                "sandbox": policy::sandbox_mode(args.mode),
            });
            if !args.model.is_empty() {
                params["model"] = json!(args.model);
            }
            add_instructions(&mut params, args, cwd);
            add_config(&mut params, mcp, hooks);
            let result = rpc.call("thread/start", params, CALL_TIMEOUT)?;
            let thread_id = result
                .pointer("/thread/id")
                .and_then(Value::as_str)
                .ok_or("thread/start: Antwort ohne thread.id")?
                .to_owned();
            write_thread_file(&file, &thread_id)?;
            Ok((session_id.clone(), thread_id, model_of(&result)))
        }
        Start::Resume(session_id) => {
            let file = thread_file(session_id).ok_or("Benutzerordner unbekannt")?;
            let thread_id = read_thread_file(&file)?;
            let mut params = json!({ "threadId": thread_id, "cwd": cwd_text });
            add_instructions(&mut params, args, cwd);
            add_config(&mut params, mcp, hooks);
            let result = rpc.call("thread/resume", params, CALL_TIMEOUT)?;
            Ok((session_id.clone(), thread_id, model_of(&result)))
        }
        Start::None => Err("--session-id oder --resume fehlt".to_owned()),
    }
}

/// Setzt `developerInstructions` — beim Fortsetzen neu, damit geänderte Anweisungsdateien, Skills
/// oder ein anderes Scratchpad gelten.
fn add_instructions(params: &mut Value, args: &AgentArgs, cwd: &Path) {
    let home = home_dir().unwrap_or_default();
    if let Some(text) = instructions::developer_instructions(args, cwd, &home) {
        params["developerInstructions"] = json!(text);
    }
}

/// Codex speichert `config` nicht mit dem Thread: Schalter, Server und Hooks gehen auch beim
/// Fortsetzen mit.
fn add_config(params: &mut Value, mcp: &McpStatus, hooks: &HookRegistration) {
    let mut config = Map::new();
    // Ohne den Schalter sperrt Codex `request_user_input` außerhalb seines eigenen Plan-Modus.
    config.insert(
        "features".to_owned(),
        json!({ "default_mode_request_user_input": true }),
    );
    // Ohne den Schalter fehlt `update_plan` und die Aufgabenliste bleibt leer. Der Wert muss eine
    // Tabelle sein, ein bloßes `true` weist Codex als Konfigurationsfehler ab.
    config.insert(
        "tools".to_owned(),
        json!({ "update_plan": { "enabled": true } }),
    );
    if let Some(servers) = mcp.servers_config() {
        config.insert("mcp_servers".to_owned(), servers);
    }
    if let Some(hooks) = hooks.config() {
        config.insert("hooks".to_owned(), hooks.clone());
    }
    params["config"] = Value::Object(config);
}

fn model_of(result: &Value) -> String {
    result
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn write_thread_file(file: &Path, thread_id: &str) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|error: io::Error| {
            format!("Ordner {} nicht anlegbar: {error}", dir.display())
        })?;
    }
    fs::write(file, json!({ "threadId": thread_id }).to_string())
        .map_err(|error: io::Error| format!("{} nicht schreibbar: {error}", file.display()))
}

fn read_thread_file(file: &Path) -> Result<String, String> {
    let text = fs::read_to_string(file)
        .map_err(|error: io::Error| format!("{} nicht lesbar: {error}", file.display()))?;
    serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|value: Value| value.get("threadId")?.as_str().map(str::to_owned))
        .ok_or_else(|| format!("{} enthält keine threadId", file.display()))
}

/// Der Ordner, den der Verwalter vorgibt, sonst der Ersatz unter `.verwalter\agent`. Steht in
/// der `init`-Zeile; Codex bekommt ihn über den Systemprompt-Zusatz (`developerInstructions`).
fn scratchpad(session_id: &str) -> PathBuf {
    env::var_os(SCRATCHPAD_VARIABLE)
        .filter(|value: &OsString| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| fallback_scratchpad(session_id))
        .unwrap_or_default()
}

/// Liest bis Dateiende; danach kommt genau ein `StdinClosed`.
fn spawn_stdin_reader(sender: Sender<Input>) -> io::Result<()> {
    thread::Builder::new()
        .name("codex-stdin".to_owned())
        .spawn(move || {
            for line in io::stdin().lock().lines() {
                let Ok(line) = line else {
                    break;
                };
                if !line.trim().is_empty() && sender.send(Input::Line(line)).is_err() {
                    return;
                }
            }
            let _ = sender.send(Input::StdinClosed);
        })?;
    Ok(())
}

impl Session {
    fn run_loop(&mut self, input: &Receiver<Input>) -> i32 {
        loop {
            let Ok(message) = input.recv() else {
                return 0;
            };
            match message {
                Input::Line(line) => self.handle_line(&line),
                Input::Codex(Incoming::Notification { method, params }) => {
                    self.handle_notification(&method, &params);
                }
                Input::Codex(Incoming::Request { id, method, params }) => {
                    self.handle_request(&id, &method, &params);
                }
                Input::Codex(Incoming::Closed) => {
                    self.fail_turn(CODEX_CLOSED);
                    eprintln!("{CODEX_CLOSED}");
                    return 1;
                }
                Input::StdinClosed => return 0,
            }
            if self.turn.is_none()
                && let Some(content) = self.queue.pop_front()
            {
                self.start_turn(&content);
            }
        }
    }

    fn handle_line(&mut self, line: &str) {
        // Manche Aufrufer (.NET-`Process`) schreiben ein Byte-Order-Mark vor die erste Zeile.
        let line = line.trim_start_matches(BYTE_ORDER_MARK);
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            eprintln!("Zeile ist kein JSON, überlesen");
            return;
        };
        match value.get("type").and_then(Value::as_str) {
            Some("user") => match value.pointer("/message/content") {
                Some(content) => self.queue.push_back(content.clone()),
                None => eprintln!("user-Zeile ohne message.content, überlesen"),
            },
            Some("control_request") => self.handle_control(&value),
            Some("control_response") => self.handle_answer(&value),
            other => eprintln!("Unbekannte Zeile, überlesen: {other:?}"),
        }
    }

    fn handle_control(&mut self, value: &Value) {
        let request_id = value
            .get("request_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let request = value.get("request").unwrap_or(&Value::Null);
        let subtype = request
            .get("subtype")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match subtype {
            "interrupt" => {
                self.reply_success(request_id);
                self.interrupt();
            }
            "set_permission_mode" => {
                match request
                    .get("mode")
                    .and_then(Value::as_str)
                    .and_then(args::mode_from_cli)
                {
                    Some(mode) => {
                        self.mode = mode;
                        self.reply_success(request_id);
                    }
                    None => self.reply_error(request_id, "unbekannter Modus"),
                }
            }
            "set_model" => match request.get("model").and_then(Value::as_str) {
                Some(model) => {
                    self.requested_model =
                        Some(model.to_owned()).filter(|id: &String| !id.is_empty());
                    self.reply_success(request_id);
                }
                None => self.reply_error(request_id, "model fehlt"),
            },
            "set_effort" => {
                match request
                    .get("effort")
                    .and_then(Value::as_str)
                    .and_then(args::effort_from_cli)
                {
                    Some(effort) => {
                        self.requested_effort = Some(effort);
                        self.reply_success(request_id);
                    }
                    None => self.reply_error(request_id, "unbekannter Denkaufwand"),
                }
            }
            "get_context_usage" => match self.tokens {
                Some(count) => self.output.line(&output::control_success(
                    request_id,
                    count.context_usage(&self.model),
                )),
                None => self.reply_error(request_id, "Codex hat noch keine Token gezählt"),
            },
            "mcp_status" => {
                let tools = self.mcp_tools();
                self.output
                    .line(&output::control_success(request_id, self.mcp.reply(&tools)));
            }
            // Codex lädt alle Server neu, einzelne kann er nicht neu verbinden.
            "mcp_reconnect" => match self.reload_mcp() {
                Ok(()) => self.reply_success(request_id),
                Err(error) => self.reply_error(request_id, &error),
            },
            "mcp_authenticate" => self.authenticate_mcp(request_id, request),
            // Codex liest die Aus-Listen nur beim Start: der Verwalter schaltet über die Datei.
            "mcp_toggle" => self.reply_error(request_id, NOT_IN_CODEX),
            other => self.reply_error(request_id, &format!("nicht unterstützt: {other}")),
        }
    }

    /// Werkzeugnamen je Server von Codex; leer, wenn die Abfrage scheitert — die Liste ist Beiwerk.
    /// Die Antwort ist über 1 MB groß (sie trägt die Schemas aller Werkzeuge), darum bleibt sie
    /// im Speicher, bis ein Server seinen Stand meldet oder Codex neu lädt.
    fn mcp_tools(&mut self) -> HashMap<String, Vec<String>> {
        if let Some(cached) = &self.mcp_tool_names {
            return cached.clone();
        }
        let params = json!({ "threadId": self.thread_id, "detail": "toolsAndAuthOnly" });
        match self.rpc.call("mcpServerStatus/list", params, CALL_TIMEOUT) {
            Ok(response) => {
                let names = mcp::tools_by_server(&response);
                self.mcp_tool_names = Some(names.clone());
                names
            }
            Err(error) => {
                eprintln!("MCP-Werkzeuge von Codex nicht lesbar: {error}");
                HashMap::new()
            }
        }
    }

    fn reload_mcp(&mut self) -> Result<(), String> {
        self.mcp_tool_names = None;
        self.rpc
            .call("config/mcpServer/reload", json!({}), CALL_TIMEOUT)
            .map(|_: Value| ())
    }

    fn authenticate_mcp(&self, request_id: &str, request: &Value) {
        let Some(name) = request.get("serverName").and_then(Value::as_str) else {
            self.reply_error(request_id, "serverName fehlt");
            return;
        };
        let params = json!({ "name": name, "threadId": self.thread_id });
        match self.rpc.call("mcpServer/oauth/login", params, CALL_TIMEOUT) {
            Ok(response) => match mcp::login_reply(&response) {
                Some(reply) => self
                    .output
                    .line(&output::control_success(request_id, reply)),
                None => self.reply_error(request_id, "Codex nennt keine Anmeldeadresse"),
            },
            Err(error) => self.reply_error(request_id, &error),
        }
    }

    fn reply_success(&self, request_id: &str) {
        self.output
            .line(&output::control_success(request_id, json!({})));
    }

    fn reply_error(&self, request_id: &str, error: &str) {
        self.output.line(&output::control_error(request_id, error));
    }

    /// Eine Freigabe oder Frage von Codex geht als Rückfrage an den Verwalter; alles andere
    /// beantwortet der Übersetzer mit einem Fehler, damit Codex nicht auf eine Antwort wartet, die
    /// nie kommt.
    fn handle_request(&mut self, id: &Value, method: &str, params: &Value) {
        // Planen ändert nichts: Codex fragt dort nur, um die read-only-Sandbox zu verlassen.
        if self.mode == Mode::Plan && approvals::is_change_request(method) {
            self.send_answer(&Answer {
                rpc_id: id.clone(),
                result: approvals::declined(),
            });
            return;
        }
        if method == approvals::ELICITATION_METHOD
            && let Some(result) = self.elicitation_without_prompt(params)
        {
            self.send_answer(&Answer {
                rpc_id: id.clone(),
                result,
            });
            return;
        }
        let item_id = params.get("itemId").and_then(Value::as_str);
        let changed_files: &[String] = item_id
            .and_then(|item_id: &str| self.changed_files.get(item_id))
            .map(Vec::as_slice)
            .unwrap_or_default();
        if let Some(line) = self.approvals.ask(id, method, params, changed_files) {
            self.output.line(&line);
            return;
        }
        eprintln!("Anfrage von Codex abgelehnt: {method}");
        let answered = self
            .rpc
            .respond_error(id, &format!("nicht unterstützt: {method}"));
        if let Err(error) = answered {
            eprintln!("Antwort an Codex gescheitert: {error}");
        }
    }

    /// Was ohne Rückfrage feststeht: Werkzeuge des Verwalters und im Modus Auto jedes
    /// MCP-Werkzeug laufen, jede andere Elicitation wird abgelehnt. `None`: der Benutzer
    /// entscheidet.
    fn elicitation_without_prompt(&self, params: &Value) -> Option<Value> {
        let Some(call) = approvals::mcp_tool_call(params) else {
            return Some(approvals::elicitation_declined());
        };
        let is_allowed = self.mode == Mode::Auto || self.mcp.is_access_server(call.server);
        is_allowed.then(approvals::elicitation_accepted)
    }

    /// Die Antwort des Verwalters auf eine Rückfrage geht an Codex weiter.
    fn handle_answer(&mut self, value: &Value) {
        let Some(response) = value.get("response") else {
            return;
        };
        let request_id = response
            .get("request_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let is_success = response.get("subtype").and_then(Value::as_str) == Some("success");
        // Eine Antwort mit Fehler gilt als Absage: Codex soll weiterarbeiten können.
        let body = if is_success {
            response.get("response").cloned().unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        match self.approvals.answer(request_id, &body) {
            Some(answer) => self.send_answer(&answer),
            None => eprintln!("Antwort auf unbekannte Rückfrage, überlesen: {request_id}"),
        }
    }

    fn send_answer(&self, answer: &Answer) {
        if let Err(error) = self.rpc.respond(&answer.rpc_id, answer.result.clone()) {
            eprintln!("Antwort an Codex gescheitert: {error}");
        }
    }

    fn start_turn(&mut self, content: &Value) {
        match input::command(content) {
            Some(input::Command::Compact) => return self.start_compact(),
            Some(input::Command::Review(extra)) => return self.start_review(&extra),
            None => {}
        }
        let entries = input::user_input(content, &self.home, &self.skill_roots);
        if entries.is_empty() {
            self.output.line(&self.result_error(EMPTY_MESSAGE));
            return;
        }
        let mut params = json!({ "threadId": self.thread_id, "input": entries });
        let turn_policy = policy::turn_policy(
            self.mode,
            &self.cwd,
            &self.add_dirs,
            &self.scratchpad,
            &self.allowed_rules,
        );
        if let (Some(fields), Some(policy_fields)) =
            (params.as_object_mut(), turn_policy.as_object())
        {
            fields.extend(policy_fields.clone());
        }
        if let Some(model) = &self.requested_model {
            params["model"] = json!(model);
        }
        if let Some(effort) = self.turn_effort() {
            params["effort"] = json!(effort.cli_value());
        }
        let started = self.rpc.call("turn/start", params, CALL_TIMEOUT);
        let turn_id = started.and_then(|result: Value| {
            result
                .pointer("/turn/id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| "turn/start: Antwort ohne turn.id".to_owned())
        });
        match turn_id {
            Ok(id) => {
                if let Some(model) = &self.requested_model {
                    model.clone_into(&mut self.model);
                }
                self.turn = Some(ActiveTurn::new(id, TurnKind::Message));
                if let Some(warning) = self.hook_warning.take() {
                    self.notice(&warning);
                }
            }
            Err(error) => self.output.line(&self.result_error(&error)),
        }
    }

    /// `/compact`: Codex fasst den Thread selbst zusammen. Die Turn-ID nennt erst `turn/started`.
    fn start_compact(&mut self) {
        let params = json!({ "threadId": self.thread_id });
        match self.rpc.call("thread/compact/start", params, CALL_TIMEOUT) {
            Ok(_) => self.turn = Some(ActiveTurn::new(String::new(), TurnKind::Compact)),
            Err(error) => self.output.line(&self.result_error(&error)),
        }
    }

    /// `/codex-review`: prüft per `target: custom` die Repository-Ordner der Session.
    fn start_review(&mut self, extra: &str) {
        if self.add_dirs.is_empty() {
            self.output.line(&self.result_error(NO_REVIEW_FOLDER));
            return;
        }
        let params = json!({
            "threadId": self.thread_id,
            "delivery": "inline",
            "target": {
                "type": "custom",
                "instructions": input::review_instructions(&self.add_dirs, extra),
            },
        });
        let started = self.rpc.call("review/start", params, CALL_TIMEOUT);
        let turn_id = started.and_then(|result: Value| {
            result
                .pointer("/turn/id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| "review/start: Antwort ohne turn.id".to_owned())
        });
        match turn_id {
            Ok(id) => self.turn = Some(ActiveTurn::new(id, TurnKind::Review)),
            Err(error) => self.output.line(&self.result_error(&error)),
        }
    }

    /// Meldet den Turn sofort als abgebrochen; Codex schließt ihn danach mit `interrupted` ab.
    fn interrupt(&mut self) {
        let Some(turn) = &mut self.turn else {
            return;
        };
        if turn.is_aborted {
            return;
        }
        turn.is_aborted = true;
        let params = json!({ "threadId": self.thread_id, "turnId": turn.id });
        let has_turn_id = !turn.id.is_empty();
        // Offene Rückfragen zuerst abbrechen: Codex wartet sonst auf Antworten, die nie kommen.
        for answer in self.approvals.cancel_all() {
            self.send_answer(&answer);
        }
        // Vor `turn/started` kennt der Übersetzer die ID nicht; Codex bekäme eine leere.
        if has_turn_id && let Err(error) = self.rpc.call("turn/interrupt", params, CALL_TIMEOUT) {
            eprintln!("{error}");
        }
        self.output.line(&self.result_aborted());
    }

    fn handle_notification(&mut self, method: &str, params: &Value) {
        let thread_id = params.get("threadId").and_then(Value::as_str);
        // Laut Schema darf `threadId` beim Startstand eines Servers fehlen.
        if method == mcp::STATUS_NOTIFICATION
            && thread_id.is_none_or(|id: &str| id == self.thread_id)
        {
            self.mcp.update(params);
            self.mcp_tool_names = None;
            return;
        }
        // Nach der Anmeldung lädt Codex die Server neu, damit der angemeldete sich verbindet.
        if method == mcp::LOGIN_NOTIFICATION {
            if params.get("success").and_then(Value::as_bool) == Some(true)
                && let Err(error) = self.reload_mcp()
            {
                eprintln!("MCP-Server nach der Anmeldung nicht neu geladen: {error}");
            }
            return;
        }
        // Muss vor dem Thread-Filter stehen: die Meldung trägt keine `threadId`.
        if method == limits::UPDATE_NOTIFICATION {
            self.limit_windows.update(params);
            return;
        }
        if thread_id != Some(self.thread_id.as_str()) {
            if let Some(id) = thread_id
                && self.children.contains_key(id)
            {
                self.child_item(id, method, &params["item"]);
            }
            return;
        }
        match method {
            "item/started" => self.item_started(params.get("item").unwrap_or(&Value::Null)),
            "item/completed" => self.item_completed(params.get("item").unwrap_or(&Value::Null)),
            "turn/started" => self.turn_started(params.get("turn").unwrap_or(&Value::Null)),
            "turn/plan/updated" => self.plan_updated(params),
            "thread/tokenUsage/updated" => self.token_usage_updated(params),
            "serverRequest/resolved" => {
                if let Some(request_id) = params.get("requestId") {
                    self.approvals.forget(request_id);
                }
            }
            "turn/completed" => self.turn_completed(params.get("turn").unwrap_or(&Value::Null)),
            "hook/completed" => self.hook_completed(params),
            "error" => {
                let will_retry = params
                    .get("willRetry")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let message = params.pointer("/error/message").and_then(Value::as_str);
                if let (false, Some(message), Some(turn)) = (will_retry, message, &mut self.turn) {
                    turn.error = Some(message.to_owned());
                }
            }
            other => {
                let is_silent = SILENT_NOTIFICATIONS.contains(&other)
                    || DELTA_SUFFIXES
                        .iter()
                        .any(|suffix: &&str| other.ends_with(suffix));
                if !is_silent {
                    self.report_once(other, "Benachrichtigung von Codex noch nicht übersetzt");
                }
            }
        }
    }

    /// Gesperrte Befehle meldet das Modell selbst; nur ein gescheiterter Hook braucht den Hinweis,
    /// je Wortlaut einmal.
    fn hook_completed(&mut self, params: &Value) {
        if params.pointer("/run/source").and_then(Value::as_str) == Some("sessionFlags")
            && let Some(entries) = params.pointer("/run/entries").and_then(Value::as_array)
        {
            for entry in entries {
                if entry["kind"] == "warning"
                    && let Some(message) = entry["text"].as_str()
                    && self
                        .reported_methods
                        .insert(format!("hook-warning:{message}"))
                {
                    self.notice(message);
                }
            }
        }
        let Some(failure) = hook_registration::failure(params) else {
            return;
        };
        if self.reported_methods.insert(failure.clone()) {
            eprintln!("{failure}");
            self.notice(&failure);
        }
    }

    /// Eine Zeile im Chat, die vom Verwalter stammt und nicht vom Modell.
    fn notice(&self, text: &str) {
        let text = format!("⚠️ Hinweis des Verwalters: {text}");
        self.write_line(output::assistant(
            &self.session_id,
            vec![json!({ "type": "text", "text": text })],
            0,
            0,
        ));
    }

    /// Meldet `name` einmal auf stderr, danach nicht mehr.
    fn report_once(&mut self, name: &str, text: &str) {
        if self.reported_methods.insert(name.to_owned()) {
            eprintln!("{text}: {name}");
        }
    }

    /// Ein Element zählt nur im laufenden, nicht abgebrochenen Turn.
    fn is_turn_open(&self) -> bool {
        self.turn
            .as_ref()
            .is_some_and(|turn: &ActiveTurn| !turn.is_aborted)
    }

    /// Übernimmt die ID des laufenden Turns: beim Zusammenfassen gibt es sonst keine, und beim Review
    /// ist es nicht die der Antwort auf `review/start`, sondern die, die Codex tatsächlich abbricht.
    fn turn_started(&mut self, started: &Value) {
        let Some(turn) = &mut self.turn else {
            return;
        };
        if let Some(id) = started.get("id").and_then(Value::as_str) {
            id.clone_into(&mut turn.id);
        }
    }

    /// Die Zählung des Threads als eine Zahl: Eingabe plus Ausgabe des letzten Aufrufs.
    fn used_tokens(&self) -> Option<u64> {
        self.tokens
            .map(|count: TokenCount| count.input + count.output)
    }

    fn item_started(&mut self, item: &Value) {
        if !self.is_turn_open() {
            return;
        }
        let item_type = item.get("type").and_then(Value::as_str);
        if item_type == Some("subAgentActivity") {
            self.child_activity(item);
            return;
        }
        if item_type == Some(CONTEXT_COMPACTION) {
            // Die Zählung nach dem Zusammenfassen kommt erst danach.
            let before = self.used_tokens();
            if let Some(turn) = &mut self.turn {
                turn.compact_before = before;
            }
            return;
        }
        if item_type == Some(FILE_CHANGE) {
            let item_id = item.get("id").and_then(Value::as_str).unwrap_or_default();
            self.changed_files
                .insert(item_id.to_owned(), items::change_paths(&self.cwd, item));
        }
        match items::started(&self.session_id, &self.cwd, item) {
            Some(lines) => self.write_lines(&lines),
            None => self.report_unknown_item(item),
        }
    }

    fn child_activity(&mut self, item: &Value) {
        let Some(thread) = item["agentThreadId"].as_str() else {
            self.write_lines(
                &items::started(&self.session_id, &self.cwd, item).unwrap_or_default(),
            );
            return;
        };
        match item["kind"].as_str() {
            Some("started" | "interacted") if !self.children.contains_key(thread) => {
                let Some(parent) = item["id"].as_str() else {
                    return;
                };
                self.write_lines(
                    &items::started(&self.session_id, &self.cwd, item).unwrap_or_default(),
                );
                self.write_line(json!({"type":"system","subtype":"task_started","session_id":self.session_id,"task_id":parent,"tool_use_id":parent,"task_type":"local_agent","description":item["agentPath"]}));
                self.children.insert(
                    thread.to_owned(),
                    ChildTrail {
                        parent: parent.to_owned(),
                        seen: HashSet::new(),
                    },
                );
            }
            Some("completed" | "interrupted") if self.children.contains_key(thread) => {
                // Manche Server liefern die Kind-Elemente erst im gespeicherten Thread.
                match self.rpc.call(
                    "thread/read",
                    json!({"threadId":thread,"includeTurns":true}),
                    CALL_TIMEOUT,
                ) {
                    Ok(response) => {
                        for turn in response
                            .pointer("/thread/turns")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                        {
                            for child in turn["items"].as_array().into_iter().flatten() {
                                self.child_item(thread, "item/started", child);
                                self.child_item(thread, "item/completed", child);
                            }
                        }
                    }
                    Err(error) => eprintln!("Unteragenten-Verlauf nicht lesbar: {error}"),
                }
                if let Some(trail) = self.children.remove(thread) {
                    let status = if item["kind"] == "completed" {
                        "completed"
                    } else {
                        "stopped"
                    };
                    self.write_line(json!({"type":"system","subtype":"task_notification","session_id":self.session_id,"task_id":trail.parent,"status":status}));
                }
            }
            _ => self.write_lines(
                &items::started(&self.session_id, &self.cwd, item).unwrap_or_default(),
            ),
        }
    }

    fn child_item(&mut self, thread: &str, method: &str, item: &Value) {
        let Some(id) = item["id"].as_str() else {
            return;
        };
        let lines = items::child_lines(&self.session_id, &self.cwd, method, item);
        let Some(lines) = lines.filter(|lines| !lines.is_empty()) else {
            return;
        };
        let Some(trail) = self.children.get_mut(thread) else {
            return;
        };
        if !trail.seen.insert((method.to_owned(), id.to_owned())) {
            return;
        }
        let parent = trail.parent.clone();
        for mut line in lines {
            line["parent_tool_use_id"] = json!(parent);
            for block in line
                .pointer_mut("/message/content")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                for field in ["id", "tool_use_id"] {
                    if let Some(local) = block[field].as_str() {
                        block[field] = json!(format!("{thread}/{local}"));
                    }
                }
            }
            self.write_line(line);
        }
    }

    fn item_completed(&mut self, item: &Value) {
        if !self.is_turn_open() {
            return;
        }
        let item_type = item.get("type").and_then(Value::as_str);
        if item_type == Some(AGENT_MESSAGE) {
            self.agent_message(item);
            return;
        }
        if item_type == Some(CONTEXT_COMPACTION) {
            self.compaction_completed();
            return;
        }
        match items::completed(&self.session_id, &self.cwd, item) {
            Some(lines) => self.write_lines(&lines),
            None => self.report_unknown_item(item),
        }
    }

    /// Die Trennzeile wie bei der Claude-Kommandozeile; `manual` nur, wenn der Benutzer `/compact`
    /// geschickt hat, sonst hat Codex mitten im Turn selbst zusammengefasst.
    fn compaction_completed(&mut self) {
        let Some(turn) = &self.turn else {
            return;
        };
        let trigger = if turn.kind == TurnKind::Compact {
            "manual"
        } else {
            "auto"
        };
        let saturate = |tokens: u64| u32::try_from(tokens).unwrap_or(u32::MAX);
        let before = turn.compact_before.map(saturate);
        let after = self.used_tokens().map(saturate);
        self.output
            .line(&output::compact_boundary(trigger, before, after));
    }

    fn agent_message(&mut self, item: &Value) {
        let Some(turn) = &mut self.turn else {
            return;
        };
        let text = item.get("text").and_then(Value::as_str).unwrap_or_default();
        text.clone_into(&mut turn.last_text);
        self.write_line(output::assistant(
            &self.session_id,
            vec![json!({ "type": "text", "text": text })],
            0,
            0,
        ));
    }

    fn plan_updated(&mut self, params: &Value) {
        if !self.is_turn_open() {
            return;
        }
        self.plan_updates += 1;
        let call_id = format!("plan-{}", self.plan_updates);
        self.write_lines(&items::plan_update(&self.session_id, &call_id, params));
    }

    /// Jede `assistant`-Zeile trägt die letzte Token-Zählung: der Verwalter liest den Balken des
    /// Kontexts aus ihr und setzte ihn bei einer Zeile mit 0 zurück.
    fn write_line(&self, mut line: Value) {
        tokens::apply_to_assistant(&mut line, self.tokens);
        self.output.line(&line);
    }

    fn write_lines(&self, lines: &[Value]) {
        for line in lines {
            self.write_line(line.clone());
        }
    }

    fn window(&self) -> u32 {
        let window = self.tokens.and_then(|count: TokenCount| count.window);
        u32::try_from(window.unwrap_or(0)).unwrap_or(u32::MAX)
    }

    /// Ohne bekanntes Fenster fehlt `modelUsage`, statt ein Fenster von 0 zu behaupten.
    fn without_unknown_window(&self, mut line: Value) -> Value {
        if self.window() == 0
            && let Some(fields) = line.as_object_mut()
        {
            fields.remove("modelUsage");
        }
        line
    }

    fn result_success(&self, text: &str) -> Value {
        self.without_unknown_window(output::result_success(
            &self.session_id,
            text,
            &self.model,
            self.window(),
        ))
    }

    fn result_error(&self, text: &str) -> Value {
        self.without_unknown_window(output::result_error(
            &self.session_id,
            text,
            &self.model,
            self.window(),
        ))
    }

    fn result_aborted(&self) -> Value {
        self.without_unknown_window(output::result_aborted(
            &self.session_id,
            &self.model,
            self.window(),
        ))
    }

    /// Der Denkaufwand für den nächsten Turn: der gewählte, wenn das Modell ihn anbietet, sonst der
    /// Standard des Modells. Kennt der Übersetzer die Modelle nicht, geht die Wahl unverändert hin.
    fn turn_effort(&self) -> Option<Effort> {
        let requested = self.requested_effort?;
        let model_id = self.requested_model.as_deref().unwrap_or(&self.model);
        let Some(model) = self
            .models
            .iter()
            .find(|candidate: &&AgentModel| candidate.id == model_id)
        else {
            return Some(requested);
        };
        if model.efforts.contains(&requested) {
            return Some(requested);
        }
        Some(model.default_effort)
    }

    fn token_usage_updated(&mut self, params: &Value) {
        let Some(count) = TokenCount::from_notification(params) else {
            return;
        };
        self.tokens = Some(count);
        // Eine leere Zeile genügt: die Zählung selbst setzt `write_line`.
        if self.is_turn_open() {
            self.write_line(output::assistant(&self.session_id, Vec::new(), 0, 0));
        }
    }

    fn report_unknown_item(&mut self, item: &Value) {
        let item_type = item.get("type").and_then(Value::as_str).unwrap_or_default();
        self.report_once(
            &format!("item:{item_type}"),
            "Element von Codex noch nicht übersetzt",
        );
    }

    fn turn_completed(&mut self, finished: &Value) {
        let Some(turn) = self.turn.take() else {
            return;
        };
        self.end_turn_state();
        if turn.is_aborted {
            // Der Verwalter hat `result` schon bei Esc bekommen.
            return;
        }
        let line = match finished.get("status").and_then(Value::as_str) {
            Some("completed") => self.result_success(&turn.last_text),
            Some("interrupted") => self.result_aborted(),
            _ => {
                let error = finished
                    .pointer("/error/message")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or(turn.error)
                    .unwrap_or_else(|| UNKNOWN_FAILURE.to_owned());
                let failure = limits::failure(finished, error, &self.limit_windows);
                // Vor der Fehlerzeile: der Verwalter braucht die Reset-Zeit beim Ende der Antwort.
                if let Some(limit_line) = &failure.limit_line {
                    self.output.line(limit_line);
                }
                self.result_error(&failure.text)
            }
        };
        self.output.line(&line);
    }

    /// Codex ist weg: ein laufender Turn endet für den Verwalter mit einem Fehler.
    fn fail_turn(&mut self, error: &str) {
        let Some(turn) = self.turn.take() else {
            return;
        };
        self.end_turn_state();
        if turn.is_aborted {
            return;
        }
        self.output.line(&self.result_error(error));
    }

    /// Was nur für den Turn galt: Rückfragen, die Codex nicht mehr stellt, und die Dateiliste.
    fn end_turn_state(&mut self) {
        self.changed_files.clear();
        for answer in self.approvals.cancel_all() {
            self.send_answer(&answer);
        }
    }
}
