//! Übersetzt Zeilen der Claude-Kommandozeile in anbieterneutrale `AgentEvent`s.
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use super::protocol::{
    AssistantMessage, CacheCreation, ContentBlock, ControlRequestLine, ControlResponseLine,
    Incoming, MessageLine, ModelUsage, PermissionDenialLine, RateLimitLine, ResultLine, SystemLine,
    TaskPatch, Usage, UserContent, UserMessage, WindowLine,
};
use super::{mcp, stats};
use crate::agents::event::{
    AgentEvent, Question, QuestionKind, QuestionOption, RateLimitInfo, TaskEnd, TaskKind, TodoItem,
    TodoState, TurnEnd,
};
use crate::background::output::{head_text, tail_text};
use crate::db::tool_details::{MAX_TOOL_INPUT_BYTES, MAX_TOOL_OUTPUT_BYTES};
use crate::notices::model::Denial;
use crate::settings::model::OperatingMode;

const ASK_USER_TOOL: &str = "AskUserQuestion";
const TODO_TOOL: &str = "TodoWrite";
const GREP_TOOL: &str = "Grep";
const BASH_TOOL: &str = "Bash";
const POWERSHELL_TOOL: &str = "PowerShell";
/// Woran ein Shell-Befehl zu erkennen ist, der committen kann, ohne Git-Unterbefehl: ein
/// Commit-Helfer oder ein Skript, dessen Inhalt der Befehl nicht verrät.
const COMMIT_HINTS: [&str; 5] = ["commit", ".sh", ".ps1", ".cmd", ".bat"];
/// Git-Unterbefehle, die außer `commit` Commits auf den Branch bringen.
const COMMITTING_SUBCOMMANDS: [&str; 6] =
    ["merge", "rebase", "cherry-pick", "revert", "pull", "am"];
/// Globale Git-Optionen, deren Wert als eigenes Wort folgt (`git -C <Ordner> merge`).
const GIT_OPTIONS_WITH_VALUE: [&str; 7] = [
    "-c",
    "-C",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--config-env",
    "--super-prefix",
];
const ABORTED_REASON: &str = "aborted_streaming";
const TASK_TYPE_BASH: &str = "local_bash";
const TASK_TYPE_AGENT: &str = "local_agent";
const OUTPUT_FILE_MARKER: &str = "Output is being written to: ";
const EXIT_CODE_PREFIX: &str = "Exit code ";
const RESOLVED_MODEL_FIELD: &str = "resolvedModel";
const TEXT_BLOCK_TYPE: &str = "text";

const USED_PATH_FIELDS: [&str; 4] = ["file_path", "notebook_path", "path", "command"];

const TARGET_MAX_CHARS: usize = 120;
const TARGET_FIELDS: [&str; 9] = [
    "file_path",
    "notebook_path",
    "path",
    "command",
    "pattern",
    "url",
    "query",
    "description",
    "skill",
];

#[derive(Debug)]
pub struct Translator {
    agent_name: &'static str,
    thinking_started: Option<Instant>,
    /// Bash-Aufrufe des Hauptagenten nach `tool_use_id`, bis ihr Ergebnis (Vordergrund) bzw. ihr
    /// `task_started` (Hintergrund) kommt.
    bash_calls: HashMap<String, BashCall>,
    /// `tool_use_id`s, deren `task_started` schon kam.
    started_tasks: HashSet<String>,
    /// Ereignisse aus einem Werkzeug-Ergebnis, das vor seinem `task_started` kam: die Reihenfolge
    /// der beiden ist nicht belegt, ohne Eintrag gingen Ausgabedatei und Modell verloren.
    /// `task_started` schickt sie noch einmal hinterher.
    early_task_events: HashMap<String, Vec<AgentEvent>>,
    /// Vorgänge von Vordergrund-Befehlen (`task_id` → `tool_use_id`), bis ihr Ende oder ihr Wechsel
    /// in den Hintergrund kommt. Sie werden kein eigener Hintergrund-Eintrag.
    foreground_tasks: HashMap<String, String>,
    /// Laufende Bash-/PowerShell-Aufrufe, die committen können (Hauptagent und Subagenten, nur
    /// Vordergrund) nach `tool_use_id` → Eingang in ms; ihr Ergebnis schließt das Zeitfenster für
    /// die Commit-Suche (ADR 014).
    git_calls: HashMap<String, f64>,
    /// Bash-/PowerShell-Aufrufe des Hauptagenten bis zu ihrem Ergebnis: bei ihnen behalten die
    /// Werkzeug-Details das Ende der Ausgabe, bei allen anderen den Anfang.
    shell_calls: HashSet<String>,
    /// Nach `compact_boundary`: die nächste synthetische `user`-Zeile ist die Zusammenfassung.
    awaiting_compact_summary: bool,
}

/// Shell-Aufruf für Bash und PowerShell.
#[derive(Debug)]
struct BashCall {
    tool: String,
    command: String,
    background: bool,
}

impl Default for Translator {
    fn default() -> Self {
        Self::for_mode(OperatingMode::Claude)
    }
}

impl Translator {
    pub fn for_mode(operating_mode: OperatingMode) -> Self {
        Self {
            agent_name: operating_mode.display_name(),
            thinking_started: None,
            bash_calls: HashMap::new(),
            started_tasks: HashSet::new(),
            early_task_events: HashMap::new(),
            foreground_tasks: HashMap::new(),
            git_calls: HashMap::new(),
            shell_calls: HashSet::new(),
            awaiting_compact_summary: false,
        }
    }

    pub fn handle_line(&mut self, line: &str) -> Vec<AgentEvent> {
        let Ok(incoming) = serde_json::from_str::<Incoming>(line) else {
            return vec![AgentEvent::Unknown(line.to_owned())];
        };
        match incoming {
            Incoming::System(system) => self.handle_system(*system),
            Incoming::Assistant(assistant) => self.handle_assistant(assistant),
            Incoming::User(user) => self.handle_user(user),
            Incoming::ControlRequest(request) => {
                handle_control_request(request, line, self.agent_name)
            }
            Incoming::Result(result) => vec![turn_ended(result)],
            Incoming::ControlResponse(line) => control_answered(line),
            Incoming::RateLimitEvent(line) => rate_limit(line).into_iter().collect(),
            Incoming::Other => Vec::new(),
        }
    }

    fn handle_system(&mut self, system: SystemLine) -> Vec<AgentEvent> {
        match system.subtype.as_str() {
            "init" => {
                let mut events = vec![AgentEvent::Ready {
                    model: system.model.unwrap_or_default(),
                    slash_commands: system.slash_commands,
                }];
                if let Some(dir) = system.scratchpad_path {
                    events.push(AgentEvent::ScratchpadDir(dir));
                }
                events
            }
            "thinking_tokens" => {
                if self.thinking_started.is_some() {
                    return Vec::new();
                }
                self.thinking_started = Some(Instant::now());
                vec![AgentEvent::ThinkingStarted]
            }
            "task_started" => self.task_started(system),
            "task_updated" => self.task_updated(system),
            "task_progress" => task_progress(system).into_iter().collect(),
            "task_notification" => {
                // Ende eines Vordergrund-Befehls: das meldet sein Werkzeug-Ergebnis.
                if let Some(task_id) = &system.task_id
                    && self.foreground_tasks.remove(task_id).is_some()
                {
                    return Vec::new();
                }
                task_ended(system).into_iter().collect()
            }
            "compact_boundary" => {
                self.awaiting_compact_summary = true;
                vec![compacted(system)]
            }
            "status" => system
                .permission_mode
                .map(AgentEvent::PermissionMode)
                .into_iter()
                .collect(),
            "informational" => system
                .content
                .filter(|content: &String| !content.trim().is_empty())
                .map(AgentEvent::Info)
                .into_iter()
                .collect(),
            "model_refusal_fallback" => model_fallback(system).into_iter().collect(),
            _ => Vec::new(),
        }
    }

    fn task_started(&mut self, system: SystemLine) -> Vec<AgentEvent> {
        let (Some(task_id), Some(tool_use_id)) = (system.task_id, system.tool_use_id) else {
            return Vec::new();
        };
        let kind = match system.task_type.as_deref() {
            Some(TASK_TYPE_BASH) => TaskKind::Process,
            Some(TASK_TYPE_AGENT) => TaskKind::Subagent,
            _ => return Vec::new(),
        };
        let is_foreground_command = kind == TaskKind::Process
            && system.is_backgrounded == Some(false)
            && self
                .bash_calls
                .get(&tool_use_id)
                .is_some_and(|call: &BashCall| !call.background);
        if is_foreground_command {
            self.foreground_tasks
                .insert(task_id.clone(), tool_use_id.clone());
            return vec![AgentEvent::CommandTask {
                tool_use_id,
                task_id,
            }];
        }
        let description = system.description.unwrap_or_default();
        let tool = match kind {
            TaskKind::Process => self
                .bash_calls
                .get(&tool_use_id)
                .map(|call| call.tool.clone()),
            TaskKind::Subagent => Some("Agent".to_owned()),
        };
        let title = match kind {
            TaskKind::Process => self.process_title(&tool_use_id, description.clone()),
            TaskKind::Subagent => description.clone(),
        };
        // Bei einem Prozess ersetzt der Befehl die Beschreibung als Titel; sie bleibt als eigener
        // Text. Fehlt der Befehl, ist die Beschreibung schon der Titel und braucht keine Kopie.
        let description = Some(description.trim().to_owned()).filter(|text: &String| {
            kind == TaskKind::Process && !text.is_empty() && *text != title
        });
        self.started_tasks.insert(tool_use_id.clone());
        let output_file = system.output_file;
        let mut events = vec![AgentEvent::TaskStarted {
            task_id,
            tool_use_id: tool_use_id.clone(),
            kind,
            title,
            tool,
            subagent_type: system.subagent_type,
            description,
        }];
        if let Some(path) = output_file.filter(|path: &String| !path.is_empty()) {
            events.push(AgentEvent::TaskOutputFile {
                tool_use_id: tool_use_id.clone(),
                path,
            });
        }
        events.extend(
            self.early_task_events
                .remove(&tool_use_id)
                .unwrap_or_default(),
        );
        events
    }

    /// Ein Vordergrund-Befehl, der sein Zeitlimit überschreitet, läuft als Hintergrundprozess
    /// weiter. Ab hier gilt er als Vorgang: sein Werkzeug-Ergebnis beendet ihn nicht mehr, sondern
    /// liefert nur die Ausgabedatei. Kam das Ergebnis schon vorher, hat es den Befehl beendet; die
    /// Session-Seite macht ihn dann wieder laufend.
    fn task_updated(&mut self, system: SystemLine) -> Vec<AgentEvent> {
        let is_backgrounded = system
            .patch
            .and_then(|patch: TaskPatch| patch.is_backgrounded)
            == Some(true);
        let Some(task_id) = system.task_id.filter(|_: &String| is_backgrounded) else {
            return Vec::new();
        };
        let Some(tool_use_id) = self.foreground_tasks.remove(&task_id) else {
            return Vec::new();
        };
        // Ohne Eintrag in `bash_calls` erkennt `handle_user` den Aufruf über `started_tasks` als
        // Vorgang.
        self.bash_calls.remove(&tool_use_id);
        self.started_tasks.insert(tool_use_id.clone());
        vec![AgentEvent::CommandBackgrounded {
            tool_use_id,
            task_id,
        }]
    }

    /// Der Befehl des Shell-Aufrufs, sonst die `description` der Kommandozeile. Ein Aufruf aus dem
    /// Vordergrund bleibt gemerkt: sein Ergebnis beendet noch den ausgeführten Befehl, auch wenn
    /// die Kommandozeile ihn inzwischen in den Hintergrund geschoben hat.
    fn process_title(&mut self, tool_use_id: &str, description: String) -> String {
        let Some(call) = self.bash_calls.get(tool_use_id) else {
            return description;
        };
        let command = call.command.clone();
        if call.background {
            self.bash_calls.remove(tool_use_id);
        }
        if command.is_empty() {
            description
        } else {
            command
        }
    }

    fn handle_assistant(&mut self, line: MessageLine<AssistantMessage>) -> Vec<AgentEvent> {
        for block in &line.message.content {
            self.remember_git_call(block);
        }
        // Die `usage` eines Subagenten gilt seinem eigenen Kontext, nicht dem Balken der Session.
        if let Some(parent) = line.parent_tool_use_id {
            return subagent_events(&parent, line.message.content, &mut self.shell_calls);
        }
        let mut events: Vec<AgentEvent> = Vec::new();
        if let Some(usage) = line.message.usage {
            events.push(AgentEvent::ContextUsed(context_used(&usage)));
            events.extend(cache_used(line.message.id, &usage));
        }
        for block in line.message.content {
            let command_started = self.remember_shell(&block);
            events.extend(self.translate_block(block));
            events.extend(command_started);
        }
        events
    }

    /// Merkt sich den Eingang eines Vordergrund-Befehls, der committen kann, auch den eines
    /// Subagenten.
    fn remember_git_call(&mut self, block: &ContentBlock) {
        let ContentBlock::ToolUse { id, name, input } = block else {
            return;
        };
        if !is_shell_tool(name) {
            return;
        }
        let command = input
            .get("command")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let is_background = input.get("run_in_background").and_then(Value::as_bool) == Some(true);
        if may_commit(command) && !is_background {
            self.git_calls.insert(id.clone(), now_ms());
        }
    }

    /// Schließt die Zeitfenster der Git-Befehle, deren Ergebnis in `blocks` steht.
    fn ended_git_calls(&mut self, blocks: &[ContentBlock]) -> Vec<AgentEvent> {
        blocks
            .iter()
            .filter_map(|block: &ContentBlock| {
                let ContentBlock::ToolResult { tool_use_id, .. } = block else {
                    return None;
                };
                let started_at = self.git_calls.remove(tool_use_id)?;
                Some(AgentEvent::GitCommandEnded {
                    started_at,
                    ended_at: now_ms(),
                })
            })
            .collect()
    }

    /// Merkt sich einen Shell-Aufruf; im Vordergrund beginnt damit ein ausgeführter Befehl.
    fn remember_shell(&mut self, block: &ContentBlock) -> Option<AgentEvent> {
        let ContentBlock::ToolUse { id, name, input } = block else {
            return None;
        };
        if !is_shell_tool(name) {
            return None;
        }
        let command = input
            .get("command")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let background = input.get("run_in_background").and_then(Value::as_bool) == Some(true);
        self.bash_calls.insert(
            id.clone(),
            BashCall {
                tool: name.clone(),
                command: command.clone(),
                background,
            },
        );
        if background {
            return None;
        }
        Some(AgentEvent::CommandStarted {
            tool_use_id: id.clone(),
            command,
            tool: Some(name.clone()),
            description: description_of(name, input),
        })
    }

    /// Werkzeug-Ergebnisse des Hauptagenten; die eines Subagenten zeigt nur dessen Schrittliste.
    fn handle_user(&mut self, line: MessageLine<UserMessage>) -> Vec<AgentEvent> {
        if self.awaiting_compact_summary
            && line.is_synthetic
            && line.parent_tool_use_id.is_none()
            && let UserContent::Text(text) = &line.message.content
        {
            self.awaiting_compact_summary = false;
            return vec![AgentEvent::CompactSummary(text.clone())];
        }
        let resolved_model: Option<String> = line
            .tool_use_result
            .as_ref()
            .and_then(|result: &Value| result.get(RESOLVED_MODEL_FIELD))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let UserContent::Blocks(blocks) = line.message.content else {
            return Vec::new();
        };
        let mut events = self.ended_git_calls(&blocks);
        // Von einem Subagenten zählt nur das Ende eines Git-Befehls; seine Ergebnisse zeigt nur
        // seine Schrittliste.
        if let Some(parent) = line.parent_tool_use_id {
            for block in blocks {
                if let ContentBlock::ToolResult {
                    tool_use_id,
                    content,
                    ..
                } = block
                {
                    let text = result_text(content.as_ref());
                    let (detail, truncated) = if self.shell_calls.remove(&tool_use_id) {
                        tail_text(&text, MAX_TOOL_OUTPUT_BYTES)
                    } else {
                        head_text(&text, MAX_TOOL_OUTPUT_BYTES)
                    };
                    events.push(AgentEvent::SubagentToolOutput {
                        parent_tool_use_id: parent.clone(),
                        tool_use_id,
                        detail,
                        truncated,
                    });
                }
            }
            return events;
        }
        for block in blocks {
            let ContentBlock::ToolResult {
                tool_use_id,
                is_error,
                content,
            } = block
            else {
                continue;
            };
            let failed = is_error == Some(true);
            events.push(AgentEvent::ToolFinished {
                tool_use_id: tool_use_id.clone(),
                failed,
            });
            let text = result_text(content.as_ref());
            let is_background_shell = match self.bash_calls.get(&tool_use_id) {
                Some(call) if !call.background => {
                    self.bash_calls.remove(&tool_use_id);
                    events.push(command_finished(tool_use_id.clone(), &text, failed));
                    false
                }
                Some(_) => true,
                None => false,
            };
            let is_task = is_background_shell || self.started_tasks.contains(&tool_use_id);
            if is_task && let Some(path) = output_file_of(&text) {
                let event = AgentEvent::TaskOutputFile {
                    tool_use_id: tool_use_id.clone(),
                    path,
                };
                self.push_task_detail(&tool_use_id, event, &mut events);
            }
            if let Some(model) = &resolved_model {
                let event = AgentEvent::SubagentModel {
                    tool_use_id: tool_use_id.clone(),
                    model: model.clone(),
                };
                self.push_task_detail(&tool_use_id, event, &mut events);
            }
            let keeps_end = self.shell_calls.remove(&tool_use_id);
            if !text.is_empty() {
                let (detail, truncated) = if keeps_end {
                    tail_text(&text, MAX_TOOL_OUTPUT_BYTES)
                } else {
                    head_text(&text, MAX_TOOL_OUTPUT_BYTES)
                };
                events.push(AgentEvent::ToolOutput {
                    tool_use_id,
                    text,
                    detail,
                    truncated,
                });
            }
        }
        events
    }

    fn push_task_detail(
        &mut self,
        tool_use_id: &str,
        event: AgentEvent,
        events: &mut Vec<AgentEvent>,
    ) {
        if !self.started_tasks.contains(tool_use_id) {
            self.early_task_events
                .entry(tool_use_id.to_owned())
                .or_default()
                .push(event.clone());
        }
        events.push(event);
    }

    fn translate_block(&mut self, block: ContentBlock) -> Option<AgentEvent> {
        match block {
            ContentBlock::Text { text } => {
                if text.trim().is_empty() {
                    None
                } else {
                    Some(AgentEvent::Text(text))
                }
            }
            ContentBlock::Thinking { thinking } => Some(AgentEvent::Thinking {
                seconds: self.take_thinking_seconds(),
                text: thinking,
            }),
            ContentBlock::ToolUse { id, name, input } => {
                if is_shell_tool(&name) {
                    self.shell_calls.insert(id.clone());
                }
                translate_tool_use(id, name, &input)
            }
            ContentBlock::ToolResult { .. } | ContentBlock::Other => None,
        }
    }

    fn take_thinking_seconds(&mut self) -> u32 {
        let Some(started) = self.thinking_started.take() else {
            return 1;
        };
        let rounded_seconds = (started.elapsed().as_millis() + 500) / 1000;
        u32::try_from(rounded_seconds).unwrap_or(u32::MAX).max(1)
    }
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed: Duration| elapsed.as_secs_f64() * 1000.0)
}

fn context_used(usage: &Usage) -> u32 {
    let total = usage.input_tokens.unwrap_or(0)
        + usage.cache_creation_input_tokens.unwrap_or(0)
        + usage.cache_read_input_tokens.unwrap_or(0);
    u32::try_from(total).unwrap_or(u32::MAX)
}

/// Nur wenn die Antwort den Cache gelesen oder geschrieben hat.
fn cache_used(message_id: Option<String>, usage: &Usage) -> Option<AgentEvent> {
    let cached =
        usage.cache_creation_input_tokens.unwrap_or(0) + usage.cache_read_input_tokens.unwrap_or(0);
    if cached == 0 {
        return None;
    }
    let creation = usage.cache_creation.as_ref();
    let written = |tokens: Option<u64>| u32::try_from(tokens.unwrap_or(0)).unwrap_or(u32::MAX);
    Some(AgentEvent::CacheUsed {
        message_id,
        tokens: context_used(usage),
        written_5m: written(
            creation.and_then(|cache: &CacheCreation| cache.ephemeral_5m_input_tokens),
        ),
        written_1h: written(
            creation.and_then(|cache: &CacheCreation| cache.ephemeral_1h_input_tokens),
        ),
    })
}

/// Ohne `compact_metadata` bleiben alle Angaben leer.
fn compacted(system: SystemLine) -> AgentEvent {
    let Some(metadata) = system.compact_metadata else {
        return AgentEvent::Compacted {
            trigger: None,
            pre_tokens: None,
            post_tokens: None,
        };
    };
    AgentEvent::Compacted {
        trigger: metadata.trigger,
        pre_tokens: metadata.pre_tokens,
        post_tokens: metadata.post_tokens,
    }
}

fn model_fallback(system: SystemLine) -> Option<AgentEvent> {
    Some(AgentEvent::ModelFallback {
        original_model: system.original_model?,
        fallback_model: system.fallback_model?,
        direction: system.direction.unwrap_or_default(),
        text: system.content,
    })
}

fn rate_limit(line: RateLimitLine) -> Option<AgentEvent> {
    let info = line.rate_limit_info?;
    let utilization =
        |window: Option<WindowLine>| window.and_then(|line: WindowLine| line.utilization);
    let (five_hour, seven_day) = match info.unified_windows {
        Some(windows) => (
            utilization(windows.five_hour),
            utilization(windows.seven_day),
        ),
        None => (None, None),
    };
    Some(AgentEvent::RateLimit(RateLimitInfo {
        status: info.status?,
        rate_limit_type: info.rate_limit_type,
        resets_at: info.resets_at,
        five_hour,
        seven_day,
    }))
}

fn translate_tool_use(id: String, name: String, input: &Value) -> Option<AgentEvent> {
    match name.as_str() {
        TODO_TOOL => Some(AgentEvent::Todos(todo_items(input))),
        // Die Frage selbst kommt als `can_use_tool`-Anfrage.
        ASK_USER_TOOL => None,
        _ => {
            let target = target_of(&name, input);
            let description = description_of(&name, input);
            let (detail_input, input_truncated) =
                head_text(&input_text(&name, input), MAX_TOOL_INPUT_BYTES);
            Some(AgentEvent::ToolStarted {
                tool_use_id: id,
                tool: name,
                target,
                description,
                used_paths: used_paths(input),
                input: detail_input,
                input_truncated,
            })
        }
    }
}

fn is_shell_tool(name: &str) -> bool {
    name == BASH_TOOL || name == POWERSHELL_TOOL
}

/// Ob ein Shell-Befehl Commits anlegen kann: ein Commit-Helfer, ein Skript oder ein Git-Aufruf mit
/// einem Unterbefehl aus `COMMITTING_SUBCOMMANDS`. Nur nach so einem Befehl sucht die Commit-Suche
/// (ADR 014, 097) Commits der Session. Git-Aufrufe in einer Zeichenkette, die eine zweite Shell
/// ausführt (`bash -c "git merge x"`), erkennt die Regel nicht.
fn may_commit(command: &str) -> bool {
    let lowercase = command.to_ascii_lowercase();
    if COMMIT_HINTS
        .iter()
        .any(|hint: &&str| lowercase.contains(hint))
    {
        return true;
    }
    git_subcommands(command)
        .iter()
        .any(|subcommand: &String| COMMITTING_SUBCOMMANDS.contains(&subcommand.as_str()))
}

/// Ein Wort oder ein Trenner (`;`, `&`, `|`, Klammern, Zeilenumbruch) eines Shell-Befehls.
enum ShellToken {
    Word(String),
    Separator,
}

/// Wo `git_subcommands` in einem Git-Aufruf steht.
enum GitCall {
    /// Nicht hinter einem `git`: das nächste Wort ist kein Teil eines Git-Aufrufs.
    Outside,
    /// Hinter `git` oder einer Option: ein Wort mit `-` ist eine Option, jedes andere der
    /// Unterbefehl.
    Options,
    /// Hinter einer Option aus `GIT_OPTIONS_WITH_VALUE`: das nächste Wort ist ihr Wert.
    OptionValue,
}

/// Zerlegt einen Shell-Befehl grob in Wörter: Anführungszeichen fassen Leerraum und Trenner zu
/// einem Wort zusammen. Mehr braucht die Erkennung der Git-Aufrufe nicht.
fn shell_tokens(command: &str) -> Vec<ShellToken> {
    let mut tokens: Vec<ShellToken> = Vec::new();
    let mut word = String::new();
    let mut quote: Option<char> = None;
    for character in command.chars() {
        if let Some(closing) = quote {
            if character == closing {
                quote = None;
            } else {
                word.push(character);
            }
            continue;
        }
        match character {
            '\'' | '"' => quote = Some(character),
            ';' | '&' | '|' | '(' | ')' | '\n' => {
                push_word(&mut tokens, &mut word);
                tokens.push(ShellToken::Separator);
            }
            _ if character.is_whitespace() => push_word(&mut tokens, &mut word),
            _ => word.push(character),
        }
    }
    push_word(&mut tokens, &mut word);
    tokens
}

/// Hängt das gesammelte Wort an die Tokens; ein leeres entfällt.
fn push_word(tokens: &mut Vec<ShellToken>, word: &mut String) {
    if !word.is_empty() {
        tokens.push(ShellToken::Word(std::mem::take(word)));
    }
}

/// Ob ein Wort das Programm `git` nennt, auch mit Pfad davor und `.exe` dahinter.
fn is_git_program(word: &str) -> bool {
    let name = word
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(word)
        .to_ascii_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name) == "git"
}

/// Die Unterbefehle aller Git-Aufrufe eines Shell-Befehls, kleingeschrieben: für
/// `git -C ../repo merge main && git push` also `merge` und `push`.
fn git_subcommands(command: &str) -> Vec<String> {
    let mut subcommands: Vec<String> = Vec::new();
    let mut position = GitCall::Outside;
    for token in shell_tokens(command) {
        let ShellToken::Word(word) = token else {
            position = GitCall::Outside;
            continue;
        };
        position = match position {
            GitCall::Outside if is_git_program(&word) => GitCall::Options,
            GitCall::Outside => GitCall::Outside,
            GitCall::OptionValue => GitCall::Options,
            GitCall::Options if GIT_OPTIONS_WITH_VALUE.contains(&word.as_str()) => {
                GitCall::OptionValue
            }
            GitCall::Options if word.starts_with('-') => GitCall::Options,
            GitCall::Options => {
                subcommands.push(word.to_ascii_lowercase());
                GitCall::Outside
            }
        };
    }
    subcommands
}

/// Was der Befehl bewirkt, in den Worten des Agenten (`description` der Eingabe); nur bei Bash und
/// PowerShell. Leer oder fehlend → `None`, lange Texte werden auf eine Zeile gekürzt.
fn description_of(name: &str, input: &Value) -> Option<String> {
    if !is_shell_tool(name) {
        return None;
    }
    let text = input.get("description").and_then(Value::as_str)?.trim();
    if text.is_empty() {
        return None;
    }
    Some(shorten_to_line(text))
}

/// Bei Bash/PowerShell der Befehl wie geschrieben, sonst die ganze Eingabe als JSON.
fn input_text(name: &str, input: &Value) -> String {
    if is_shell_tool(name)
        && let Some(command) = input.get("command").and_then(Value::as_str)
    {
        return command.to_owned();
    }
    serde_json::to_string_pretty(input).unwrap_or_default()
}

fn todo_items(input: &Value) -> Vec<TodoItem> {
    let Some(todos) = input.get("todos").and_then(Value::as_array) else {
        return Vec::new();
    };
    todos
        .iter()
        .filter_map(|todo: &Value| {
            let label = todo.get("content").and_then(Value::as_str)?;
            Some(TodoItem {
                label: label.to_owned(),
                state: todo_state(todo.get("status").and_then(Value::as_str)),
            })
        })
        .collect()
}

fn todo_state(status: Option<&str>) -> TodoState {
    match status {
        Some("completed") => TodoState::Done,
        Some("in_progress") => TodoState::Active,
        _ => TodoState::Todo,
    }
}

/// Werkzeugaufrufe und Text eines Subagenten, zugeordnet über seinen `Agent`-Aufruf.
fn subagent_events(
    parent: &str,
    content: Vec<ContentBlock>,
    shell_calls: &mut HashSet<String>,
) -> Vec<AgentEvent> {
    content
        .into_iter()
        .filter_map(|block: ContentBlock| match block {
            ContentBlock::ToolUse { id, name, input } => {
                if is_shell_tool(&name) {
                    shell_calls.insert(id.clone());
                }
                let (detail, input_truncated) =
                    head_text(&input_text(&name, &input), MAX_TOOL_INPUT_BYTES);
                Some(AgentEvent::SubagentStep {
                    tool_use_id: id,
                    input: detail,
                    input_truncated,
                    parent_tool_use_id: parent.to_owned(),
                    target: target_of(&name, &input),
                    used_paths: used_paths(&input),
                    tool: name,
                })
            }
            ContentBlock::Text { text } if !text.trim().is_empty() => {
                Some(AgentEvent::SubagentText {
                    parent_tool_use_id: parent.to_owned(),
                    text,
                })
            }
            _ => None,
        })
        .collect()
}

fn task_progress(system: SystemLine) -> Option<AgentEvent> {
    Some(AgentEvent::TaskProgress {
        task_id: system.task_id?,
        tool_uses: system.usage?.tool_uses?,
    })
}

fn task_ended(system: SystemLine) -> Option<AgentEvent> {
    let end = match system.status.as_deref() {
        Some("completed") => TaskEnd::Completed,
        Some("stopped" | "killed") => TaskEnd::Stopped,
        _ => TaskEnd::Failed,
    };
    Some(AgentEvent::TaskEnded {
        task_id: system.task_id?,
        end,
        summary: system.summary,
        output_file: system.output_file,
    })
}

/// Der Text eines Werkzeug-Ergebnisses: ein String direkt, bei einem Array die `text`-Blöcke.
fn result_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .filter(|block: &&Value| {
                block.get("type").and_then(Value::as_str) == Some(TEXT_BLOCK_TYPE)
            })
            .filter_map(|block: &Value| block.get("text").and_then(Value::as_str))
            .collect::<Vec<&str>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Ein fehlgeschlagener Befehl beginnt mit `Exit code <n>`; diese Zeile wird zum Exit-Code und
/// verschwindet aus der Ausgabe. Ein Fehler ohne sie (z.B. abgelehnt) hat keinen Exit-Code.
fn command_finished(tool_use_id: String, text: &str, failed: bool) -> AgentEvent {
    if !failed {
        return AgentEvent::CommandFinished {
            tool_use_id,
            output: text.to_owned(),
            exit_code: Some(0),
        };
    }
    let parsed = text.strip_prefix(EXIT_CODE_PREFIX).and_then(|rest: &str| {
        let (first_line, output) = rest.split_once('\n').unwrap_or((rest, ""));
        let code = first_line.trim().parse::<i32>().ok()?;
        Some((code, output))
    });
    match parsed {
        Some((code, output)) => AgentEvent::CommandFinished {
            tool_use_id,
            output: output.to_owned(),
            exit_code: Some(code),
        },
        None => AgentEvent::CommandFinished {
            tool_use_id,
            output: text.to_owned(),
            exit_code: None,
        },
    }
}

/// Aus „… Output is being written to: <Datei>“ im sofortigen Ergebnis eines Hintergrund-Aufrufs.
fn output_file_of(text: &str) -> Option<String> {
    let start = text.find(OUTPUT_FILE_MARKER)? + OUTPUT_FILE_MARKER.len();
    let path = text[start..].lines().next().unwrap_or_default().trim();
    let path = match path.rfind(".output") {
        Some(index) => &path[..index + ".output".len()],
        None => path.trim_end_matches('.'),
    };
    if path.is_empty() {
        return None;
    }
    Some(path.to_owned())
}

fn handle_control_request(
    request: ControlRequestLine,
    line: &str,
    agent_name: &str,
) -> Vec<AgentEvent> {
    let ControlRequestLine {
        request_id,
        request: body,
    } = request;
    if body.subtype != "can_use_tool" {
        return vec![AgentEvent::Unknown(line.to_owned())];
    }
    let input = body.input.unwrap_or_else(|| Value::Object(Map::new()));
    let tool = body.tool_name.unwrap_or_default();
    let (question_kind, questions) = if tool == ASK_USER_TOOL {
        (QuestionKind::AskUser, ask_user_questions(&input))
    } else {
        (
            QuestionKind::Permission,
            vec![permission_question(&tool, &input, agent_name)],
        )
    };
    vec![AgentEvent::QuestionAsked {
        request_id,
        question_kind,
        questions,
        input,
    }]
}

/// Erkennung am Inhalt: `get_context_usage` trägt `categories` und `maxTokens`, `mcp_status`
/// trägt `mcpServers`, `mcp_authenticate` trägt `requiresUserAction`. Alles andere — leere Bestätigungen und Fehler — geht mit seiner Request-ID
/// weiter; die Registry wertet nur IDs aus, die sie selbst für eine MCP-Aktion vergeben hat.
fn control_answered(line: ControlResponseLine) -> Vec<AgentEvent> {
    let body = line.response;
    let request_id = body.request_id.unwrap_or_default();
    if body.subtype != "success" {
        return vec![AgentEvent::ControlFailed {
            request_id,
            error: body.error.unwrap_or_default(),
        }];
    }
    let Some(response) = body.response else {
        return vec![AgentEvent::ControlSucceeded { request_id }];
    };
    if let Some(breakdown) = stats::context_breakdown(&response) {
        return vec![AgentEvent::ContextBreakdown(breakdown)];
    }
    if let Some(servers) = mcp::mcp_servers(&response) {
        return vec![AgentEvent::McpServers(servers)];
    }
    if let Some(answer) = mcp::mcp_auth(&response) {
        return vec![AgentEvent::McpAuthStarted {
            request_id,
            auth_url: answer.auth_url,
            callback_expected: answer.callback_expected,
        }];
    }
    vec![AgentEvent::ControlSucceeded { request_id }]
}

fn ask_user_questions(input: &Value) -> Vec<Question> {
    let Some(questions) = input.get("questions").and_then(Value::as_array) else {
        return Vec::new();
    };
    questions
        .iter()
        .map(|question: &Value| Question {
            question: string_field(question, "question"),
            header: string_field(question, "header"),
            options: question_options(question),
            multi_select: question
                .get("multiSelect")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        })
        .collect()
}

fn question_options(question: &Value) -> Vec<QuestionOption> {
    let Some(options) = question.get("options").and_then(Value::as_array) else {
        return Vec::new();
    };
    options
        .iter()
        .map(|option: &Value| QuestionOption {
            label: string_field(option, "label"),
            hint: string_field(option, "description"),
        })
        .collect()
}

fn permission_question(tool: &str, input: &Value, agent_name: &str) -> Question {
    let target = target_of(tool, input);
    let tool_label = if tool.is_empty() {
        "ein Werkzeug"
    } else {
        tool
    };
    let question = if target.is_empty() {
        format!("{agent_name} möchte {tool_label} ausführen")
    } else {
        format!("{agent_name} möchte {tool_label} ausführen: {target}")
    };
    Question {
        question,
        header: String::new(),
        options: vec![
            QuestionOption {
                label: "Erlauben".to_owned(),
                hint: "Nur diesen Aufruf".to_owned(),
            },
            QuestionOption {
                label: "Ablehnen".to_owned(),
                hint: format!("{agent_name} bekommt eine Absage und sucht einen anderen Weg"),
            },
        ],
        multi_select: false,
    }
}

fn turn_ended(result: ResultLine) -> AgentEvent {
    // Größtes Fenster statt „erster Eintrag“: `modelUsage` ist eine Map ohne Reihenfolge und
    // listet neben dem Hauptmodell auch Hilfsmodelle, deren Fenster kleiner sein kann.
    let context_window = result.model_usage.as_ref().and_then(|usage_by_model| {
        usage_by_model
            .values()
            .filter_map(|usage: &ModelUsage| usage.context_window)
            .max()
    });
    let end = if result.terminal_reason.as_deref() == Some(ABORTED_REASON) {
        TurnEnd::Aborted
    } else if result.is_error {
        let message = result
            .result
            .filter(|text: &String| !text.trim().is_empty())
            .unwrap_or(result.subtype);
        TurnEnd::Failed(message)
    } else {
        TurnEnd::Completed
    };
    let denials = result
        .permission_denials
        .unwrap_or_default()
        .into_iter()
        .map(denial)
        .collect();
    AgentEvent::TurnEnded {
        end,
        context_window,
        denials,
        total_cost_usd: result.total_cost_usd,
    }
}

fn denial(line: PermissionDenialLine) -> Denial {
    let tool = line.tool_name.unwrap_or_default();
    let input = line.tool_input.unwrap_or_else(|| Value::Object(Map::new()));
    Denial {
        target: target_of(&tool, &input),
        tool,
    }
}

/// Kurzbeschreibung, worauf ein Werkzeug zielt: eine Zeile, höchstens 120 Zeichen.
fn target_of(tool: &str, input: &Value) -> String {
    let grep_target = if tool == GREP_TOOL {
        grep_target(input)
    } else {
        None
    };
    let full_target = grep_target
        .or_else(|| first_string_field(input))
        .unwrap_or_default();
    shorten_to_line(&full_target)
}

fn used_paths(input: &Value) -> Vec<String> {
    USED_PATH_FIELDS
        .iter()
        .filter_map(|field: &&str| input.get(*field).and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

fn grep_target(input: &Value) -> Option<String> {
    let pattern = input.get("pattern").and_then(Value::as_str)?;
    match input.get("path").and_then(Value::as_str) {
        Some(path) => Some(format!("\"{pattern}\" in {path}")),
        None => Some(format!("\"{pattern}\"")),
    }
}

fn first_string_field(input: &Value) -> Option<String> {
    TARGET_FIELDS
        .iter()
        .find_map(|field: &&str| input.get(*field).and_then(Value::as_str))
        .map(str::to_owned)
}

fn shorten_to_line(text: &str) -> String {
    let trimmed = text.trim();
    let first_line = trimmed.lines().next().unwrap_or_default().trim_end();
    let is_cut = trimmed.contains('\n') || first_line.chars().count() > TARGET_MAX_CHARS;
    if !is_cut {
        return first_line.to_owned();
    }
    let mut shortened: String = first_line.chars().take(TARGET_MAX_CHARS - 1).collect();
    shortened.push('…');
    shortened
}

fn string_field(value: &Value, field: &str) -> String {
    value
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}
