//! Manuelle Probe gegen den gebauten Unterbefehl. Format und Grenzen in docs/probes.md.
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use verwalter_lib::{gemini, standalone::SCRATCHPAD_VARIABLE};

#[derive(Deserialize)]
struct Message {
    /// Ohne Inhalt geht nur `control` hinaus, ohne Modellaufruf.
    #[serde(default)]
    content: Value,
    /// Steueranfrage (`request` der Zeile), vor der Nachricht gesendet.
    control: Option<Value>,
    #[serde(default)]
    answers: Vec<String>,
    #[serde(default)]
    interrupt: bool,
    mode: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let folder = PathBuf::from(args.next().ok_or("Scratchpad-Ordner fehlt")?);
    let messages: Vec<Message> =
        serde_json::from_slice(&fs::read(args.next().ok_or("Nachrichtendatei fehlt")?)?)?;
    let allow = match args.next().as_deref() {
        Some("--allow") => true,
        Some("--deny") => false,
        _ => return Err("--allow oder --deny fehlt".into()),
    };
    let mut extra: Vec<String> = args.collect();
    let start = if extra.first().is_some_and(|first| first == "--resume") {
        extra.remove(0);
        "--resume"
    } else {
        "--session-id"
    };
    match extra.first().map(String::as_str) {
        None => {}
        Some("--") => {
            extra.remove(0);
        }
        Some(_) => return Err("Unbekannte Option".into()),
    }
    fs::create_dir_all(&folder)?;
    let folder = std::path::absolute(folder)?;
    let exe = env::current_exe()?
        .parent()
        .and_then(|examples| examples.parent())
        .ok_or("Build-Ordner fehlt")?
        .join(format!("verwalter{}", env::consts::EXE_SUFFIX));
    let timer = Instant::now();
    let mut command = Command::new(exe);
    command
        .args([
            gemini::SUBCOMMAND,
            start,
            "probe",
            "--model",
            "gemini-helium",
            "--effort",
            "low",
            "--permission-mode",
            "default",
        ])
        .args(&extra)
        .env(gemini::PROBE_DIR, &folder)
        .env(SCRATCHPAD_VARIABLE, &folder)
        .env_remove(gemini::MCP_OFF_VARIABLE)
        .current_dir(&folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    // Nur ein Zugang aus dem Probe-Ordner: nie der einer laufenden Session.
    let access = folder.join("access.json");
    if access.is_file() {
        command.env(gemini::MCP_ACCESS_VARIABLE, access);
    } else {
        command.env_remove(gemini::MCP_ACCESS_VARIABLE);
    }
    let mut child = command.spawn()?;
    let mut writer = child.stdin.take().ok_or("stdin fehlt")?;
    let reader = BufReader::new(child.stdout.take().ok_or("stdout fehlt")?);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for line in reader.lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut send = |line: Value| -> io::Result<()> {
        writeln!(writer, "{line}")?;
        writer.flush()
    };
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let next = || -> Result<Value, Box<dyn std::error::Error>> {
            let left = Duration::from_secs(180).saturating_sub(timer.elapsed());
            let line = rx.recv_timeout(left)?;
            println!("[{:.3}s] {line}", timer.elapsed().as_secs_f64());
            io::stdout().flush()?;
            Ok(serde_json::from_str(&line)?)
        };
        let init = next()?;
        if init["subtype"] != "init" || init["model"] != "gemini-helium" {
            return Err("Gemini-Start fehlgeschlagen".into());
        }
        for (index, message) in messages.iter().enumerate() {
            println!("[{}/{}] Nachricht senden", index + 1, messages.len());
            if let Some(mode) = &message.mode {
                send(
                    json!({"type":"control_request","request_id":"mode","request":{"subtype":"set_permission_mode","mode":mode}}),
                )?;
                loop {
                    let line = next()?;
                    if line["response"]["request_id"] == "mode" {
                        if line["response"]["subtype"] != "success" {
                            return Err("Moduswechsel fehlgeschlagen".into());
                        }
                        break;
                    }
                }
            }
            if let Some(control) = &message.control {
                send(json!({"type":"control_request","request_id":"probe","request":control}))?;
                while next()?["response"]["request_id"] != "probe" {}
            }
            if message.content.is_null() {
                continue;
            }
            send(json!({"type":"user","message":{"content":message.content}}))?;
            let mut answers = message.answers.iter();
            let mut interrupted = false;
            loop {
                let line = next()?;
                if line["type"] == "result" {
                    if line["is_error"] == true {
                        return Err("Gemini meldet einen Fehler".into());
                    }
                    break;
                }
                if line["type"] != "control_request" {
                    continue;
                }
                if message.interrupt && !interrupted {
                    interrupted = true;
                    send(
                        json!({"type":"control_request","request_id":"stop","request":{"subtype":"interrupt"}}),
                    )?;
                    continue;
                }
                let request = &line["request"];
                let mut input = request["input"].clone();
                let mut accept = allow;
                if request["tool_name"] == "AskUserQuestion" {
                    for question in request["input"]["questions"]
                        .as_array()
                        .into_iter()
                        .flatten()
                    {
                        if let Some(answer) = answers.next() {
                            input["answers"]
                                [question["question"].as_str().ok_or("Fragetext fehlt")?] =
                                json!(answer);
                        } else {
                            accept = false;
                        }
                    }
                }
                let behavior = if accept { "allow" } else { "deny" };
                send(
                    json!({"type":"control_response","response":{"subtype":"success","request_id":line["request_id"],
                    "response":{"behavior":behavior,"updatedInput":input}}}),
                )?;
            }
        }
        Ok(())
    })();
    drop(writer);
    if result.is_err() && timer.elapsed() >= Duration::from_secs(180) {
        let _ = child.kill();
    }
    let status = child.wait()?;
    result?;
    if !status.success() {
        return Err(format!("Unterbefehl: {status}").into());
    }
    Ok(())
}
