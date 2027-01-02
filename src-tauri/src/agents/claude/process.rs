//! Start und Ein-/Ausgabe eines `claude.exe`-Prozesses.
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::Value;

use crate::agents::claude::local::{self, LocalBackend, LocalProgram};
use crate::agents::event::{Effort, Mode, ModelId};
use crate::agents::translator::TranslatorTarget;
use crate::processes::hide_console;
use crate::settings::model::TranslatorAgent;
use crate::{codex, gemini, memory, standalone};

const EXIT_POLL_INTERVAL: Duration = Duration::from_millis(50);
/// Die Texte stehen auf der Kommandozeile, und Windows fasst dort nur 32 767 Zeichen.
const MAX_AGENTS_PROMPT_BYTES: u64 = 16 * 1024;
/// Erlaubt alle Werkzeuge des MCP-Zugangs (`mcp__verwalter__…`).
const VERWALTER_MCP_RULE: &str = "mcp__verwalter";
/// Werkzeuge, die eine Station nie braucht; sie fehlen dann auch im Kontext (ADR 061).
pub(crate) const STATION_DISALLOWED_TOOLS: &[&str] = &[
    "Artifact",
    "Workflow",
    "ScheduleWakeup",
    "ReportFindings",
    "ShareOnboardingGuide",
    "ListAgents",
];

pub struct SpawnOptions {
    pub exe: PathBuf,
    /// Vor allen übrigen Argumenten, z. B. der Unterbefehl des eigenen Agenten.
    pub leading_args: Vec<String>,
    pub cwd: PathBuf,
    pub session_id: String,
    pub resume: bool,
    pub model: ModelId,
    pub effort: Effort,
    pub mode: Mode,
    /// Ordner der Session-Repositories (Haupt-Checkout oder App-Worktree): ohne `--add-dir` findet
    /// Claude ihre Skills nicht.
    pub add_dirs: Vec<PathBuf>,
    /// Freigaben für Ticket-Worktrees neben den Haupt-Checkouts (`worktrees::permission_rules`).
    pub allowed_rules: Vec<String>,
    /// Modellziel für Autark und Claude Code + LM Studio.
    pub local: Option<LocalBackend>,
    /// Ordner, in den der Agent alle Arbeitsdateien außerhalb der Repositories legen soll; der
    /// Scratchpad-Reiter zeigt genau diesen.
    pub scratchpad: Option<PathBuf>,
    /// Ordner `.artefakte` des Vorhabens; der Reiter „Artefakte“ zeigt genau diesen.
    pub artifacts: Option<PathBuf>,
    /// Browser-Zugriff (Claude in Chrome); nur im Claude-Betrieb wirksam.
    pub chrome: bool,
    /// `Some` in einer Übersetzer-Betriebsart (ADR 103); `model` gilt dann nicht.
    pub translator: Option<TranslatorTarget>,
    /// Konfigurationsdatei des MCP-Zugangs der Session (ADR 046); `None`: ohne Zugang.
    pub verwalter_mcp: Option<PathBuf>,
    /// Nur Stationen in der Betriebsart Claude (ADR 058): Fenster für das automatische
    /// Zusammenfassen; `None` = Standard der Kommandozeile.
    pub auto_compact_window: Option<u32>,
    /// Nur Stationen unter Claude und in den Übersetzer-Betriebsarten, nur wenn der Stil `station`
    /// installiert ist: schlanker Ausgabestil statt des Benutzer-Stils.
    pub station_style: bool,
    /// Nur Stationen in der Betriebsart Claude (ADR 061): selten genutzte Werkzeuge sperren, damit
    /// ihre Beschreibungen nicht in jeder Anfrage mitgehen.
    pub lean_tools: bool,
    /// Nur Stationen unter Claude und in den Übersetzer-Betriebsarten, nur bei eingeschaltetem
    /// Review-Bericht (ADR 073): die Anweisung zu den `report_*`-Werkzeugen geht mit.
    pub report: bool,
}

#[derive(Debug, Clone)]
pub enum ProcessOutput {
    Line(String),
    Stderr(String),
    Exited(Option<i32>),
}

pub struct ClaudeProcess {
    child: Arc<Mutex<Child>>,
    stdin: Mutex<Option<ChildStdin>>,
    pid: u32,
}

type OutputHandler = Arc<dyn Fn(ProcessOutput) + Send + Sync>;

/// Startet `claude.exe` ohne Shell und ohne Konsolenfenster. `on_output` läuft auf den
/// Lese-Threads; nach dem letzten `Line` kommt genau ein `Exited`.
pub fn spawn(
    opts: SpawnOptions,
    on_output: impl Fn(ProcessOutput) + Send + Sync + 'static,
) -> io::Result<ClaudeProcess> {
    let mut child = build_command(&opts).spawn()?;
    memory::job::adopt(&child);
    let (Some(stdin), Some(stdout), Some(stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        let _ = child.kill();
        return Err(io::Error::other("Ein-/Ausgabe des Agenten nicht verfügbar"));
    };
    let pid = child.id();
    let child = Arc::new(Mutex::new(child));
    if let Err(error) = start_readers(Arc::clone(&child), stdout, stderr, Arc::new(on_output)) {
        let _ = lock(&child).kill();
        return Err(error);
    }
    Ok(ClaudeProcess {
        child,
        stdin: Mutex::new(Some(stdin)),
        pid,
    })
}

impl ClaudeProcess {
    pub fn write_line(&self, line: &str) -> io::Result<()> {
        let mut stdin = lock(&self.stdin);
        let Some(pipe) = stdin.as_mut() else {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        };
        pipe.write_all(line.as_bytes())?;
        pipe.write_all(b"\n")?;
        pipe.flush()
    }

    /// Ohne Standardeingabe beendet sich der Agent nach der laufenden Antwort von selbst.
    pub fn close_stdin(&self) {
        drop(lock(&self.stdin).take());
    }

    pub fn kill(&self) {
        let _ = lock(&self.child).kill();
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }
}

fn build_command(opts: &SpawnOptions) -> Command {
    let mut command = Command::new(&opts.exe);
    command
        .args(&opts.leading_args)
        .current_dir(&opts.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("-p")
        .arg("--input-format")
        .arg("stream-json")
        .arg("--output-format")
        .arg("stream-json")
        .arg("--verbose")
        .arg("--permission-prompt-tool")
        .arg("stdio");
    common_args(&mut command, opts, opts.mode.cli_value());
    // Daran erkennt die Speicheranzeige unter Linux eine eigene Waise.
    command.env(memory::AGENT_VARIABLE, "1");
    if opts.resume {
        command.arg("--resume");
    } else {
        command.arg("--session-id");
    }
    command.arg(&opts.session_id);
    hide_console(&mut command);
    command
}

/// Alles, was Systemprompt, Werkzeugliste und Modell bestimmt. Eine Nebenfrage (`side.rs`) setzt
/// dieselben Argumente, damit sie den Prompt-Cache des Hauptprozesses liest (ADR 044).
pub(super) fn common_args(command: &mut Command, opts: &SpawnOptions, permission_mode: &str) {
    command.arg("--model").arg(model_arg(opts));
    if opts
        .local
        .as_ref()
        .is_some_and(|backend| backend.cloud_reference().is_some())
    {
        command.arg("--effort").arg(opts.effort.cli_value());
    }
    // Das lokale Modell kennt keinen Denkaufwand, und Artefakte veröffentlicht nur Anthropic.
    if opts.local.is_none() {
        command
            .arg("--effort")
            .arg(opts.effort.cli_value())
            // Ausdrücklich in beide Richtungen: der Schalter der Session gilt, nicht die
            // Voreinstellung der Kommandozeile.
            .arg(if opts.chrome {
                "--chrome"
            } else {
                "--no-chrome"
            })
            // Unter `-p` schaltet die Kommandozeile das Artefakt-Werkzeug sonst ab.
            .env("CLAUDE_CODE_ARTIFACT", "1");
        if opts.station_style {
            command
                .arg("--settings")
                .arg(r#"{"outputStyle":"station"}"#);
        }
        // Die nächste Option (`--permission-mode`) beendet die Werteliste.
        if opts.lean_tools {
            command
                .arg("--disallowedTools")
                .arg(STATION_DISALLOWED_TOOLS.join(","));
        }
    }
    command
        .arg("--permission-mode")
        .arg(permission_mode)
        // Ohne die Variable lädt Claude die `CLAUDE.md` eines `--add-dir`-Ordners nicht.
        .env("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "1");
    if let Some(window) = opts.auto_compact_window {
        command.env("CLAUDE_CODE_AUTO_COMPACT_WINDOW", window.to_string());
    }
    if let Some(backend) = &opts.local {
        local::apply(command, backend);
        // Der autarke Agent braucht den Ordner für die Ausgaben seiner Hintergrundprozesse, und den
        // Pfad aus dem Prompt-Text zu fischen wäre brüchig.
        if backend.program == LocalProgram::Standalone
            && let Some(dir) = &opts.scratchpad
        {
            command.env(standalone::SCRATCHPAD_VARIABLE, dir);
        }
    }
    if let Some(target) = &opts.translator {
        let (exe, access, off) = match target.agent {
            TranslatorAgent::Codex => (
                codex::EXE_VARIABLE,
                codex::MCP_ACCESS_VARIABLE,
                codex::MCP_OFF_VARIABLE,
            ),
            TranslatorAgent::Gemini => (
                gemini::EXE_VARIABLE,
                gemini::MCP_ACCESS_VARIABLE,
                gemini::MCP_OFF_VARIABLE,
            ),
        };
        command.env(exe, &target.exe);
        // Immer gesetzt oder entfernt: sonst gälte ein Wert aus der Umgebung des Verwalters.
        match &opts.verwalter_mcp {
            Some(file) => command.env(access, file),
            None => command.env_remove(access),
        };
        command.env(off, Value::from(target.mcp_off.as_slice()).to_string());
        if let Some(dir) = &opts.scratchpad {
            command.env(standalone::SCRATCHPAD_VARIABLE, dir);
        }
    }
    // Ein gemeinsamer Text: der autarke Agent liest nur ein `--append-system-prompt`, ein zweites
    // überschriebe das erste.
    let mut prompts: Vec<String> = vec![commands_prompt(), purpose_prompt()];
    if let Some(dir) = &opts.scratchpad {
        prompts.push(scratchpad_prompt(dir));
    }
    if let Some(dir) = &opts.artifacts {
        prompts.push(artifacts_prompt(
            dir,
            opts.local.is_none() && opts.translator.is_none() && !opts.lean_tools,
            opts.verwalter_mcp.is_some(),
        ));
    }
    // `report` gilt nur für Stationen. Ohne Zugang gäbe es die Werkzeuge nicht.
    if opts.report && opts.verwalter_mcp.is_some() {
        prompts.push(report_prompt());
    }
    // Ein Übersetzer reicht die Dateien selbst weiter (`codex/instructions.rs`).
    if opts.translator.is_none()
        && !opts
            .local
            .as_ref()
            .is_some_and(|backend| backend.program == LocalProgram::Standalone)
    {
        prompts.extend(agents_prompts(&opts.add_dirs));
    }
    command
        .arg("--append-system-prompt")
        .arg(prompts.join("\n\n"));
    // `--allowedTools` nimmt mehrere Werte; die nächste Option (`--add-dir`, `--resume`,
    // `--session-id`) beendet die Liste.
    // Die Werkzeuge des Verwalters lesen nur und wählen in der eigenen Oberfläche aus: keine
    // Rückfrage je Aufruf.
    let mut allowed_rules: Vec<&str> = opts.allowed_rules.iter().map(String::as_str).collect();
    if opts.verwalter_mcp.is_some() {
        allowed_rules.push(VERWALTER_MCP_RULE);
    }
    if !allowed_rules.is_empty() {
        command.arg("--allowedTools").args(&allowed_rules);
    }
    for dir in &opts.add_dirs {
        command.arg("--add-dir").arg(dir);
    }
    // Claude sucht die `.mcp.json` nur im Arbeitsverzeichnis, das hier der Workspace des Vorhabens
    // ist — die der Repositories reichen wir ausdrücklich nach.
    let mut mcp_configs = project_mcp_configs(&opts.add_dirs);
    mcp_configs.extend(opts.verwalter_mcp.iter().cloned());
    if !mcp_configs.is_empty() {
        command.arg("--mcp-config").args(&mcp_configs);
    }
}

/// In einer Übersetzer-Betriebsart deren Modell, leer = Standardmodell des Agenten; das
/// Claude-Modell gilt erst nach dem Zurückschalten wieder.
fn model_arg(opts: &SpawnOptions) -> &str {
    if let Some(target) = &opts.translator {
        return target.model_arg();
    }
    match &opts.local {
        Some(backend) => backend.model.as_str(),
        None => opts.model.cli_id(),
    }
}

/// Ohne die Vorgabe zeigt der Verwalter den rohen Shell-Befehl und kann bei langen Läufen keinen
/// Fortschritt lesen: die `description` ist der Text, den der Benutzer statt des Befehls sieht, die
/// Zeilen `[n/m] …` sind die Quelle des Fortschritts (ADR 066).
fn commands_prompt() -> String {
    "Shell-Befehle: Gib bei jedem Bash- und PowerShell-Aufruf `description` an — auf Deutsch, \
     höchstens acht Wörter, was der Befehl bewirkt, nicht wie (z. B. „Prüfkette laufen lassen“, \
     „Git-Status prüfen“). Der Benutzer sieht diese Zeile statt des Befehls. Skripte und \
     Schleifen, die du selbst schreibst und die länger als ein paar Sekunden laufen, geben je \
     Schritt eine Zeile `[<erledigt>/<gesamt>] <was gerade läuft>` auf der Standardausgabe aus, \
     sofort geschrieben und nicht gepuffert; der Verwalter zeigt daraus den Fortschritt."
        .to_owned()
}

/// Ohne die Zeile steht im Verlauf nur, was getan wurde, nicht wozu: der Verwalter macht die kurze
/// Zeile direkt vor einer Folge von Werkzeug-Aufrufen zur Überschrift des Blocks (ADR 066).
fn purpose_prompt() -> String {
    "Zweck: Bevor du eine Folge von Werkzeug-Aufrufen beginnst, schreib eine einzelne kurze Zeile, \
     wozu — auf Deutsch, höchstens sechs Wörter, wie eine Überschrift, ohne Punkt am Ende \
     (z. B. „Plan-Dateien schreiben“). Der Benutzer liest diese Zeilen im Verlauf als Überschrift \
     deiner Schritte. Keine neue Zeile, solange die vorige noch gilt."
        .to_owned()
}

/// Ohne die Vorgabe erfindet jeder Agent seine eigene Ablage (`%TEMP%\<ticket>`, `_scratch\` im
/// Repository), und der Scratchpad-Reiter bleibt leer.
fn scratchpad_prompt(dir: &Path) -> String {
    format!(
        "Scratchpad dieser Session: {}\n\
         Lege alle Arbeitsdateien, die nicht ins Repository gehören — Entwürfe, Screenshots, \
         Logs, Testausgaben, Hilfsskripte, Commit-Nachrichten —, ausschließlich in diesen Ordner \
         oder seine Unterordner. Nicht nach %TEMP%, nicht in Scratch- oder Temp-Ordner eines \
         Repositories und nicht ins Arbeitsverzeichnis. Der Benutzer sieht nur diesen Ordner; \
         nenne Dateien daraus mit absolutem Pfad.",
        dir.display()
    )
}

/// Ohne die Vorgabe schreibt der Agent Berichte und Entwürfe irgendwohin, und der Reiter
/// „Artefakte“ bleibt leer.
fn artifacts_prompt(dir: &Path, can_publish: bool, has_tools: bool) -> String {
    let mut prompt = format!(
        "Artefakte dieses Vorhabens: {}\n\
         Möchte der Benutzer etwas zum Ansehen, lege es als Artefakt direkt in diesen Ordner: \
         jede Datei, die einen Sachverhalt veranschaulicht — HTML-Seite, Markdown, Bild, \
         Diagramm (Mermaid), PDF, Video, Ton, JSON, YAML, CSV oder ein Ordner. Interaktives als \
         HTML mit sprechendem <title>. Dateiname in Kleinbuchstaben mit Bindestrichen. Dateien, \
         die nur eine Seite braucht (Bilder, Skripte, Stylesheets), gehören in einen Unterordner, \
         dessen Name mit _ beginnt, und werden relativ eingebunden. Der Verwalter zeigt jedes \
         Artefakt dieses Ordners im Reiter „Artefakte“ an und lädt es nach jedem Speichern neu; \
         zum Überarbeiten dieselbe Datei ändern statt eine neue anzulegen. Eine Seite darf \
         Skripte, Schriften und Bibliotheken über https aus dem Internet laden, hat aber keinen \
         Zugriff auf Dateien außerhalb dieses Ordners. Lege in diesem Ordner nichts anderes ab \
         als Artefakte und ihre Dateien.",
        dir.display()
    );
    if has_tools {
        prompt.push_str(
            "\nWerkzeuge des Verwalters: mcp__verwalter__artifact_list nennt die vorhandenen \
             Artefakte, mcp__verwalter__artifact_show wählt eines im Reiter „Artefakte“ aus.",
        );
    }
    if can_publish {
        prompt.push_str(
            "\nSoll eine Seite zusätzlich veröffentlicht werden, veröffentliche die Datei aus \
             diesem Ordner.",
        );
    }
    prompt
}

/// Ohne die Vorgabe bleibt der Review-Bericht leer, und die Station baut sich ihren eigenen
/// HTML-Bericht (ADR 073).
fn report_prompt() -> String {
    "Review-Bericht dieser Umsetzung: Erkläre jede Wirkung deiner Änderungen einmal, dort, wo sie \
     steht — nicht jeden Arbeitsschritt. Je Wirkung ein Eintrag in notes von \
     implementation_complete_station mit headline (eine Zeile, höchstens 80 Zeichen, was sich \
     für Benutzer oder System ändert), text (das Warum in zwei, drei Sätzen) und at auf die \
     Stelle; Risiken mit kind risk. mcp__verwalter__report_note nur für Notizen unterwegs. \
     Ändert deine Phase einen Ablauf oder die Grenzen zwischen Modulen, zeichne genau das \
     mit mcp__verwalter__report_figure (Mermaid); „+ “, „- “ oder „~ “ vor einer Zeile markieren \
     neu, entfällt, geändert. Sonst kein Schaubild. Bei Oberflächen je Bildschirm ein Aufruf \
     mcp__verwalter__report_screen mit deinen Fotos je Breite und Thema, dem Entwurfsbild \
     daneben, der Abweichung in einer Zeile und dem Klickpfad öffnen → tun → erwartet mit \
     Vorher- und Nachher-Bild. Im Review nur echte Befunde, je Befund ein Eintrag in notes \
     mit kind finding, severity (must: blockiert die Abnahme, should: vor dem Merge beheben, \
     minor: Kleinkram) und at. Im Fix notes mit resolves auf den Befund. Schreibe keinen \
     HTML-Bericht und kein Abnahme-Artefakt; Tests, Abdeckung und Mutation liest der Verwalter \
     selbst."
        .to_owned()
}

/// Die `AGENTS.md` je Ordner, zusammen höchstens `MAX_AGENTS_PROMPT_BYTES`; was nicht mehr passt,
/// nennt nur den Pfad.
fn agents_prompts(dirs: &[PathBuf]) -> Vec<String> {
    let mut remaining: u64 = MAX_AGENTS_PROMPT_BYTES;
    dirs.iter()
        .filter_map(|dir: &PathBuf| {
            let section: String = standalone::memory::agents_section(dir, remaining)?;
            remaining = remaining.saturating_sub(section.len() as u64);
            Some(section)
        })
        .collect()
}

/// Die `.mcp.json` der Ordner, die eine hat. Ordner ohne Datei fallen still weg.
fn project_mcp_configs(dirs: &[PathBuf]) -> Vec<PathBuf> {
    dirs.iter()
        .map(|dir: &PathBuf| dir.join(".mcp.json"))
        .filter(|file: &PathBuf| file.is_file())
        .collect()
}

fn start_readers(
    child: Arc<Mutex<Child>>,
    stdout: ChildStdout,
    stderr: ChildStderr,
    on_output: OutputHandler,
) -> io::Result<()> {
    let stderr_output = Arc::clone(&on_output);
    thread::Builder::new()
        .name("claude-stderr".to_owned())
        .spawn(move || {
            for_each_line(stderr, |line: String| {
                stderr_output(ProcessOutput::Stderr(line));
            });
        })?;
    thread::Builder::new()
        .name("claude-stdout".to_owned())
        .spawn(move || {
            for_each_line(stdout, |line: String| {
                if !line.trim().is_empty() {
                    on_output(ProcessOutput::Line(line));
                }
            });
            on_output(ProcessOutput::Exited(wait_for_exit(&child)));
        })?;
    Ok(())
}

/// Liest bis Dateiende. Ungültiges UTF-8 wird ersetzt statt das Lesen zu beenden —
/// ein nicht mehr gelesener Pipe-Puffer würde den Agenten sonst blockieren.
fn for_each_line(stream: impl Read, mut handle: impl FnMut(String)) {
    let mut reader = BufReader::new(stream);
    let mut buffer: Vec<u8> = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer) {
            Ok(0) => return,
            Ok(_) => {
                let line = String::from_utf8_lossy(&buffer);
                handle(line.trim_end_matches(['\r', '\n']).to_owned());
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return,
        }
    }
}

/// Fragt den Exit-Status in kurzen Abständen ab, statt `wait()` unter der Sperre zu halten —
/// sonst müsste ein gleichzeitiges `kill()` warten, bis der Prozess von selbst endet.
fn wait_for_exit(child: &Mutex<Child>) -> Option<i32> {
    loop {
        // Eigene Zeile: im `match`-Kopf hielte die Sperre bis nach dem `sleep`.
        let exit_status = lock(child).try_wait();
        match exit_status {
            Ok(Some(status)) => return status.code(),
            Ok(None) => thread::sleep(EXIT_POLL_INTERVAL),
            Err(_) => return None,
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(station_style: bool) -> SpawnOptions {
        SpawnOptions {
            exe: PathBuf::from("claude"),
            leading_args: Vec::new(),
            cwd: PathBuf::from("."),
            session_id: "s".to_owned(),
            resume: false,
            model: ModelId::Sonnet,
            effort: Effort::Medium,
            mode: Mode::Auto,
            add_dirs: Vec::new(),
            allowed_rules: Vec::new(),
            local: None,
            scratchpad: None,
            artifacts: None,
            chrome: false,
            translator: None,
            verwalter_mcp: None,
            auto_compact_window: None,
            station_style,
            lean_tools: false,
            report: false,
        }
    }

    fn args(station_style: bool) -> Vec<String> {
        let mut command = Command::new("claude");
        common_args(&mut command, &options(station_style), "auto");
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn station_style_adds_settings_argument() {
        let with = args(true);
        let position = with.iter().position(|arg| arg == "--settings");
        assert_eq!(
            position
                .and_then(|index| with.get(index + 1))
                .map(String::as_str),
            Some(r#"{"outputStyle":"station"}"#)
        );
        assert!(!args(false).iter().any(|arg| arg == "--settings"));
    }
}
