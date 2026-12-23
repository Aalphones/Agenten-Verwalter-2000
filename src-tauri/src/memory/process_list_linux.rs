//! Linux-Prozesse aus `/proc`, ihr belegter RAM plus Swap und die Waisen-Regel.
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use super::AGENT_VARIABLE;
use super::processes::ProcessRecord;
use crate::processes::stat_linux::{self, Stat};

const BYTES_PER_KIB: u64 = 1024;
const MILLISECONDS_PER_SECOND: u64 = 1000;
const INIT_PID: u32 = 1;
/// Name des Benutzer-Dienstverwalters, an den Linux Waisen einer Sitzung hängt.
const SERVICE_MANAGER: &str = "systemd";
/// Node benennt seinen Haupt-Thread um, `stat` nennt dann nicht das Programm.
const NODE_THREAD_SUFFIX: &str = "MainThread";
const AGENT_NAMES: [&str; 3] = ["claude", "codex", "agy"];
/// Programm und erstes Argument: bei `node …/claude` steht der Agent an zweiter Stelle.
const COMMAND_ENTRIES: usize = 2;

pub fn list() -> Vec<ProcessRecord> {
    stat_linux::pids().into_iter().filter_map(record).collect()
}

/// `claude`, `codex` oder `agy`, wenn `process` eine vom Verwalter gestartete Kommandozeile ist, deren
/// Elternprozess nicht mehr lebt. Linux hängt Waisen sofort um, deshalb zählt der neue
/// Elternprozess; die Umgebungsvariable hält selbst eingerichtete Dienste des Benutzers heraus.
pub fn orphan_name(
    process: &ProcessRecord,
    processes: &[ProcessRecord],
    by_pid: &HashMap<u32, usize>,
) -> Option<String> {
    let is_adopted = process.parent_pid == INIT_PID
        || by_pid
            .get(&process.parent_pid)
            .is_some_and(|index: &usize| processes[*index].image == SERVICE_MANAGER);
    if !is_adopted {
        return None;
    }
    let name = agent_name(process)?;
    if !was_started_by_app(process.pid) {
        return None;
    }
    Some(name.to_owned())
}

/// Ein zwischendurch verschwundener Prozess fehlt in der Liste.
fn record(pid: u32) -> Option<ProcessRecord> {
    let stat = stat_linux::read(pid)?;
    Some(ProcessRecord {
        pid,
        parent_pid: stat.parent_pid,
        bytes: used_bytes(pid),
        started_at: started_at(&stat),
        image: image(pid, stat.name),
    })
}

fn image(pid: u32, name: String) -> String {
    if !name.ends_with(NODE_THREAD_SUFFIX) {
        return name;
    }
    fs::read_link(format!("/proc/{pid}/exe"))
        .ok()
        .and_then(|path: std::path::PathBuf| file_name(&path))
        .unwrap_or(name)
}

/// `RssAnon` plus `VmSwap`; Kernel-Threads haben beide Zeilen nicht.
fn used_bytes(pid: u32) -> u64 {
    let Ok(bytes) = fs::read(format!("/proc/{pid}/status")) else {
        return 0;
    };
    let status = String::from_utf8_lossy(&bytes);
    let resident = field_kib(&status, "RssAnon:");
    resident
        .saturating_add(field_kib(&status, "VmSwap:"))
        .saturating_mul(BYTES_PER_KIB)
}

fn field_kib(status: &str, label: &str) -> u64 {
    status
        .lines()
        .find_map(|line: &str| line.strip_prefix(label))
        .and_then(|value: &str| value.split_whitespace().next()?.parse().ok())
        .unwrap_or(0)
}

/// Millisekunden seit 1970; 0, wenn Systemstart oder Taktrate nicht lesbar sind.
fn started_at(stat: &Stat) -> f64 {
    // SAFETY: sysconf only reads a system constant.
    let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    let Ok(ticks_per_second) = u64::try_from(ticks_per_second) else {
        return 0.0;
    };
    let since_boot = stat
        .start_ticks
        .saturating_mul(MILLISECONDS_PER_SECOND)
        .checked_div(ticks_per_second);
    match (boot_seconds(), since_boot) {
        (Some(boot), Some(since_boot)) => boot
            .saturating_mul(MILLISECONDS_PER_SECOND)
            .saturating_add(since_boot) as f64,
        _ => 0.0,
    }
}

/// Einmal je App-Lauf: `btime` kann bei einer Uhrkorrektur springen, und „Waise beenden“
/// vergleicht die Startzeit auf die Millisekunde.
fn boot_seconds() -> Option<u64> {
    static BOOT: OnceLock<Option<u64>> = OnceLock::new();
    *BOOT.get_or_init(|| {
        fs::read_to_string("/proc/stat")
            .ok()?
            .lines()
            .find_map(|line: &str| line.strip_prefix("btime "))?
            .trim()
            .parse()
            .ok()
    })
}

fn agent_name(process: &ProcessRecord) -> Option<&'static str> {
    if let Some(name) = known_agent(&process.image) {
        return Some(name);
    }
    let command = fs::read(format!("/proc/{}/cmdline", process.pid)).ok()?;
    command
        .split(|byte: &u8| *byte == 0)
        .take(COMMAND_ENTRIES)
        .filter_map(|entry: &[u8]| file_name(Path::new(String::from_utf8_lossy(entry).as_ref())))
        .find_map(|name: String| known_agent(&name))
}

fn known_agent(name: &str) -> Option<&'static str> {
    AGENT_NAMES.into_iter().find(|agent: &&str| *agent == name)
}

fn was_started_by_app(pid: u32) -> bool {
    let prefix = format!("{AGENT_VARIABLE}=");
    fs::read(format!("/proc/{pid}/environ")).is_ok_and(|environment: Vec<u8>| {
        environment
            .split(|byte: &u8| *byte == 0)
            .any(|entry: &[u8]| entry.starts_with(prefix.as_bytes()))
    })
}

fn file_name(path: &Path) -> Option<String> {
    path.file_name()
        .map(|name: &std::ffi::OsStr| name.to_string_lossy().into_owned())
}
