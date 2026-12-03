//! Die Einträge unter `/proc`, gemeinsam für Prozessliste und Baum-Abschuss unter Linux.
use std::fs;

/// Felder nach dem Namen, an Leerzeichen getrennt und von 0 gezählt (Feld 0 ist der Zustand).
const PARENT_FIELD: usize = 1;
const START_TICKS_FIELD: usize = 19;

pub struct Stat {
    pub name: String,
    pub parent_pid: u32,
    /// Startzeit in Takten seit dem Systemstart.
    pub start_ticks: u64,
}

/// `None`, wenn der Prozess nicht (mehr) lesbar ist.
pub fn read(pid: u32) -> Option<Stat> {
    let bytes = fs::read(format!("/proc/{pid}/stat")).ok()?;
    parse(&String::from_utf8_lossy(&bytes))
}

/// PIDs aller Prozesse, die es gerade gibt.
pub fn pids() -> Vec<u32> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry: fs::DirEntry| entry.file_name().to_str()?.parse::<u32>().ok())
        .collect()
}

/// Der Name darf Leerzeichen und Klammern enthalten, deshalb zählt die letzte `)`.
fn parse(stat: &str) -> Option<Stat> {
    let (head, tail) = stat.rsplit_once(')')?;
    let (_, name) = head.split_once('(')?;
    let fields: Vec<&str> = tail.split_whitespace().collect();
    Some(Stat {
        name: name.to_owned(),
        parent_pid: fields.get(PARENT_FIELD)?.parse().ok()?,
        start_ticks: fields.get(START_TICKS_FIELD)?.parse().ok()?,
    })
}
