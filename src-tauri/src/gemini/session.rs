use super::{
    SentPackage, limits, mcp, options::Options, tokens::Tokens, tools::GeminiTools, usage,
};
use crate::acp::{
    self,
    permissions::{self, Cards},
    questions::{self, Form},
    updates::{Tools, Updates},
};
use crate::standalone::{
    args::AgentArgs,
    output::{self, Output},
    session::skill_root,
};
use crate::translator::{
    control::{self, Control, Line},
    files::{self, Stdin},
    input::{self, Part},
    mcp::{McpStatus, State},
    rpc::{Incoming, Peer, RpcClient},
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    env,
    path::PathBuf,
    sync::mpsc,
};

/// Antwort auf Steueranfragen des MCP-Dialogs, die `agy` nicht anbietet.
const NOT_IN_GEMINI: &str = "In Gemini nicht verfügbar.";

enum Event {
    Client(Stdin),
    Agent(Incoming),
}

struct Turn {
    request: u64,
    aborted: bool,
    compact: bool,
    before: Option<u32>,
    updates: Updates,
}

struct Session<'a> {
    rpc: &'a RpcClient,
    /// Das `agy`, mit dem die Session läuft; fragt auch das Kontingent.
    exe: PathBuf,
    output: Output,
    id: String,
    remote: String,
    cwd: PathBuf,
    options: Options,
    rules: Vec<String>,
    tools: GeminiTools,
    mcp: McpStatus,
    sent_package: Option<SentPackage>,
    home: PathBuf,
    roots: Vec<(String, PathBuf)>,
    queue: VecDeque<Value>,
    turn: Option<Turn>,
    cards: Cards,
    tokens: Tokens,
}

pub fn run(args: AgentArgs, peer: &Peer) -> Result<(), String> {
    let cwd = env::current_dir().map_err(|e| e.to_string())?;
    let home = super::home_folder();
    let warning = super::hook_file::prepare(&home, &cwd, &args.add_dirs);
    let servers = mcp::load(&home, &cwd, &args);
    let (tx, rx) = mpsc::channel();
    let agent = tx.clone();
    let rpc = RpcClient::start_redacted(
        peer,
        &cwd,
        move |msg| {
            let _ = agent.send(Event::Agent(msg));
        },
        servers.redactor(),
    )
    .map_err(|e| format!("Gemini startet nicht: {e}"))?;
    let result = (|| {
        acp::initialize(&rpc)?;
        let super::Opened {
            id,
            remote,
            config,
            sent_package,
        } = super::open(&rpc, &args, &cwd, &home, &servers)?;
        let options = Options::start(&rpc, &remote, &args, config)?;
        files::spawn_stdin_reader("gemini", move |line| tx.send(Event::Client(line)).is_ok())
            .map_err(|e| e.to_string())?;
        let output = Output::default();
        output.line(&output::init(
            &id,
            &options.model,
            &cwd,
            &[],
            &files::scratchpad(&id),
        ));
        if let Some(warning) = warning {
            let text = format!("⚠️ Hinweis des Verwalters: {warning}");
            output.line(&output::assistant(
                &id,
                vec![json!({"type":"text","text":text})],
                0,
                0,
            ));
        }
        let roots = args
            .add_dirs
            .iter()
            .chain([&cwd])
            .map(|dir| skill_root(dir))
            .collect();
        let mut session = Session {
            rpc: &rpc,
            exe: peer.exe.clone(),
            output,
            id,
            remote,
            cwd,
            options,
            rules: args.allowed_rules,
            tools: GeminiTools::from_mcp(&servers),
            mcp: servers,
            sent_package,
            home,
            roots,
            queue: VecDeque::new(),
            turn: None,
            cards: Cards::default(),
            tokens: Tokens::default(),
        };
        session.listen(rx)
    })();
    rpc.shutdown();
    result
}

impl Session<'_> {
    fn listen(&mut self, rx: mpsc::Receiver<Event>) -> Result<(), String> {
        for event in rx {
            match event {
                Event::Client(Stdin::Closed) => {
                    self.interrupt();
                    break;
                }
                Event::Client(Stdin::Line(line)) => self.client(&line),
                Event::Agent(Incoming::Notification { method, params }) => {
                    if method == "session/update" && params["sessionId"] == self.remote {
                        self.update(&params["update"]);
                    }
                }
                Event::Agent(Incoming::Request { id, method, params }) => {
                    self.request(id, &method, &params)
                }
                Event::Agent(Incoming::Response { id, result }) => {
                    if self.turn.as_ref().is_some_and(|t| t.request == id) {
                        self.finish(result);
                    }
                }
                Event::Agent(Incoming::Closed) => {
                    let message = "Gemini wurde beendet";
                    self.finish(Err(message.into()));
                    return Err(message.into());
                }
            }
            while self.turn.is_none()
                && let Some(content) = self.queue.pop_front()
            {
                if let Err(error) = self.prompt(&content) {
                    self.output.line(&output::result_error(
                        &self.id,
                        &error,
                        &self.options.model,
                        self.tokens.size,
                    ));
                }
            }
        }
        Ok(())
    }

    fn client(&mut self, line: &str) {
        match control::parse(line) {
            Some(Line::User(content)) => self.queue.push_back(content),
            Some(Line::Control { id, control }) => {
                let reply = match self.control(control) {
                    Ok(body) => output::control_success(&id, body),
                    Err(message) => output::control_error(&id, &message),
                };
                self.output.line(&reply);
            }
            Some(Line::Answer { id, response }) => {
                if let Some((id, result)) = self.cards.answer(&id, &response) {
                    let _ = self.rpc.respond(&id, result);
                }
            }
            None => {}
        }
    }

    fn control(&mut self, control: Control) -> Result<Value, String> {
        match control {
            Control::Interrupt => self.interrupt(),
            Control::SetMode(Some(mode)) => self.options.set_mode(self.rpc, &self.remote, mode)?,
            Control::SetModel(Some(model)) => {
                self.options.set_model(self.rpc, &self.remote, &model)?
            }
            Control::SetEffort(Some(effort)) => {
                self.options.set_effort(self.rpc, &self.remote, effort)?
            }
            Control::SetMode(None) | Control::SetModel(None) | Control::SetEffort(None) => {
                return Err("Ungültige Gemini-Einstellung".into());
            }
            Control::ContextUsage => return self.tokens.context(&self.options.model),
            // `agy` nennt weder Stand noch Werkzeuge der Server.
            Control::McpStatus => return Ok(self.mcp.reply(&HashMap::new())),
            Control::McpToggle | Control::McpReconnect | Control::McpAuthenticate(_) => {
                return Err(NOT_IN_GEMINI.into());
            }
            Control::Unknown(name) => return Err(format!("Nicht unterstützt: {name}")),
        }
        Ok(json!({}))
    }

    fn prompt(&mut self, content: &Value) -> Result<(), String> {
        let command = input::first_text(content)
            .filter(|s| input::after_command(s.trim_start(), "/compact").is_some());
        let compact = command.is_some();
        // Der mitgelieferte Befehl hat Vorrang vor einer gleichnamigen Skill-Datei.
        let parts = if let Some(text) = command {
            vec![Part::Text(text)]
        } else {
            input::parts(content, &self.home, &self.roots)
        };
        let mut prompt = Vec::new();
        for part in parts {
            prompt.push(match part {
                Part::Text(text) => json!({ "type": "text", "text": text }),
                Part::Image(image) => json!({
                    "type": "image", "mimeType": image.media_type, "data": image.data
                }),
                Part::Document(Some(pdf)) => json!({
                    "type": "resource",
                    "resource": {
                        "mimeType": "application/pdf",
                        "uri": format!("attachment:///{}.pdf", prompt.len()),
                        "blob": pdf.data
                    }
                }),
                Part::Document(None) => return Err("PDF ohne Inhalt".into()),
            });
        }
        let request = self
            .rpc
            .send(
                "session/prompt",
                json!({"sessionId":self.remote,"prompt":prompt}),
            )
            .map_err(|e| e.to_string())?;
        self.turn = Some(Turn {
            request,
            aborted: false,
            compact,
            before: self.tokens.used,
            updates: Updates::default(),
        });
        Ok(())
    }

    fn update(&mut self, update: &Value) {
        let Some(turn) = self.turn.as_mut().filter(|t| !t.aborted) else {
            return;
        };
        if update["sessionUpdate"] == "usage_update" {
            self.tokens.update(update);
            self.emit(output::assistant(&self.id, vec![], 0, 0));
            return;
        }
        if matches!(
            update["sessionUpdate"].as_str(),
            Some("tool_call" | "tool_call_update")
        ) {
            // Vor `receive`: danach ist der Aufruf nicht mehr offen.
            let call = turn.updates.complete_call(update);
            if call["status"] == "completed"
                && let Some(server) = self.tools.server_of(&call)
            {
                self.mcp.set_state(server, State::Connected);
            }
        }
        for line in turn.updates.receive(&self.id, update, &self.tools) {
            self.emit(line);
        }
    }

    fn remember_package(&mut self) {
        let Some(package) = self.sent_package.take() else {
            return;
        };
        if let Err(error) = package.remember(&self.remote) {
            eprintln!("{error}");
        }
    }

    fn emit(&self, mut line: Value) {
        if line["type"] == "assistant"
            && let Some(message) = line["message"].as_object_mut()
        {
            if let Some(used) = self.tokens.used {
                message.insert(
                    "usage".into(),
                    json!({"input_tokens":used,"output_tokens":0}),
                );
            } else {
                message.remove("usage");
            }
        }
        self.output.line(&line);
    }

    fn request(&mut self, id: Value, method: &str, params: &Value) {
        let active = self
            .turn
            .as_mut()
            .filter(|t| !t.aborted && params["sessionId"] == self.remote);
        let result = match method {
            "session/request_permission" => {
                let Some(turn) = active else {
                    let _ = self.rpc.respond(&id, permissions::cancelled());
                    return;
                };
                let call = turn.updates.complete_call(&params["toolCall"]);
                let Some(tool) = self.tools.translate(&call) else {
                    let _ = self.rpc.respond(&id, permissions::selected(false));
                    return;
                };
                let kind = call["kind"].as_str().unwrap_or_default();
                if let Some(allow) = permissions::decision(
                    self.options.mode,
                    kind,
                    self.tools.is_verwalter(&call),
                    &tool,
                    &self.cwd,
                    &self.rules,
                ) {
                    permissions::selected(allow)
                } else {
                    self.output.line(&self.cards.ask(id, tool));
                    return;
                }
            }
            "elicitation/create" => {
                if active.is_some()
                    && let Some(form) = Form::parse(params)
                {
                    self.output.line(&self.cards.question(id, form));
                    return;
                }
                questions::cancel()
            }
            _ => {
                let _ = self.rpc.respond_error(&id, "Unbekannte ACP-Methode");
                return;
            }
        };
        let _ = self.rpc.respond(&id, result);
    }

    fn cancel_cards(&mut self) {
        for (id, result) in self.cards.cancel_all() {
            let _ = self.rpc.respond(&id, result);
        }
    }

    fn interrupt(&mut self) {
        let Some(turn) = self.turn.as_mut().filter(|t| !t.aborted) else {
            return;
        };
        // Bis zur prompt-Antwort bleibt der Platz für diesen Turn belegt.
        turn.aborted = true;
        let pending = turn.updates.flush(&self.id);
        self.cancel_cards();
        let _ = self
            .rpc
            .notify("session/cancel", json!({"sessionId":self.remote}));
        if let Some(line) = pending {
            self.emit(line);
        }
        self.output.line(&output::result_aborted(
            &self.id,
            &self.options.model,
            self.tokens.size,
        ));
    }

    fn finish(&mut self, result: Result<Value, String>) {
        let Some(mut turn) = self.turn.take() else {
            return;
        };
        self.cancel_cards();
        if result.is_ok() {
            self.remember_package();
        }
        if turn.aborted {
            return;
        }
        if let Some(line) = turn.updates.flush(&self.id) {
            self.emit(line);
        }
        let model = &self.options.model;
        let size = self.tokens.size;
        let line = match result {
            Ok(data) if data["stopReason"] == "cancelled" => {
                output::result_aborted(&self.id, model, size)
            }
            Ok(data) if data["stopReason"] == "end_turn" => {
                if turn.compact {
                    self.output.line(&output::compact_boundary(
                        "manual",
                        turn.before,
                        self.tokens.used,
                    ));
                }
                output::result_success(&self.id, &turn.updates.last_text, model, size)
            }
            Ok(data) => output::result_error(
                &self.id,
                &format!("Gemini hat die Antwort beendet ({})", data["stopReason"]),
                model,
                size,
            ),
            Err(error) => {
                let answer: Option<Value> = usage::query(&self.exe).ok();
                let now: i64 = chrono::Utc::now().timestamp();
                let failure = limits::failure(answer.as_ref(), error, now);
                if let Some(limit_line) = failure.limit_line {
                    self.output.line(&limit_line);
                }
                output::result_error(&self.id, &failure.text, model, size)
            }
        };
        self.output.line(&line);
    }
}
