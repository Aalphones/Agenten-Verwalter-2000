//! Speicherzusage und Prozessverbrauch der Agenten.
pub mod brake;
pub mod job;
pub mod model;

#[cfg(windows)]
mod process_list;
#[cfg(target_os = "linux")]
#[path = "process_list_linux.rs"]
mod process_list;
#[cfg(any(windows, target_os = "linux"))]
mod processes;
#[cfg(any(windows, target_os = "linux"))]
mod snapshot;
#[cfg(windows)]
mod system;
#[cfg(target_os = "linux")]
#[path = "system_linux.rs"]
mod system;

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
#[cfg(any(windows, target_os = "linux"))]
use std::thread;
#[cfg(any(windows, target_os = "linux"))]
use std::time::{Duration, Instant};

use tauri::AppHandle;
#[cfg(any(windows, target_os = "linux"))]
use tauri::{Emitter, Manager};

use crate::diagnostics;
use model::{MemoryLevel, MemorySnapshot};

pub const CAUTION_PERCENT: u8 = 85;
pub const CRITICAL_PERCENT: u8 = 92;
pub const MEMORY_CHANGED_EVENT: &str = "memory://changed";
/// Steht in der Umgebung jedes gestarteten Agenten und seiner Kinder.
pub const AGENT_VARIABLE: &str = "VERWALTER_AGENT";
#[cfg(any(windows, target_os = "linux"))]
const SAMPLE_INTERVAL: Duration = Duration::from_secs(5);
#[cfg(any(windows, target_os = "linux"))]
const LOG_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct AgentRoot {
    pub session_id: String,
    pub project_id: String,
    pub pid: u32,
    pub busy: bool,
    pub background: bool,
}

#[derive(Default)]
pub struct MemoryService {
    snapshot: Mutex<Option<MemorySnapshot>>,
    level: AtomicU8,
    /// Zeitpunkt und Stufe der letzten Zeile im Diagnose-Protokoll.
    #[cfg(any(windows, target_os = "linux"))]
    last_logged: Mutex<Option<(Instant, MemoryLevel)>>,
}

impl MemoryService {
    #[cfg(any(windows, target_os = "linux"))]
    pub fn start(app: AppHandle) -> MemoryService {
        let service = MemoryService::default();
        let sampler_app = app;
        let worker = thread::Builder::new()
            .name("memory-sampler".to_owned())
            .spawn(move || {
                let mut sampler = system::Sampler::new();
                loop {
                    thread::sleep(SAMPLE_INTERVAL);
                    let Some(snapshot) = sampler.snapshot() else {
                        continue;
                    };
                    if let Some(service) = sampler_app.try_state::<MemoryService>() {
                        service.update(&sampler_app, snapshot);
                    }
                }
            });
        if let Err(error) = worker {
            eprintln!("Speicher-Messdienst startet nicht: {error}");
        }
        service
    }

    #[cfg(not(any(windows, target_os = "linux")))]
    pub fn start(_app: AppHandle) -> MemoryService {
        MemoryService::default()
    }

    pub fn load(&self) -> Option<MemorySnapshot> {
        self.lock().clone()
    }

    pub fn level(&self) -> MemoryLevel {
        match self.level.load(Ordering::Relaxed) {
            1 => MemoryLevel::Caution,
            2 => MemoryLevel::Critical,
            _ => MemoryLevel::Ok,
        }
    }

    #[cfg(any(windows, target_os = "linux"))]
    fn update(&self, app: &AppHandle, snapshot: MemorySnapshot) {
        let level = match snapshot.level {
            MemoryLevel::Ok => 0,
            MemoryLevel::Caution => 1,
            MemoryLevel::Critical => 2,
        };
        self.log_snapshot(&snapshot);
        let should_emit = {
            let mut current = self.lock();
            let changed = current.as_ref().is_none_or(|previous: &MemorySnapshot| {
                previous.percent.abs_diff(snapshot.percent) >= 1 || previous.level != snapshot.level
            });
            *current = Some(snapshot.clone());
            self.level.store(level, Ordering::Relaxed);
            changed
        };
        if should_emit && let Err(error) = app.emit(MEMORY_CHANGED_EVENT, snapshot) {
            eprintln!("Speicher-Ereignis nicht gesendet: {error}");
        }
    }

    /// Eine Zeile bei der ersten Messung, bei jedem Wechsel der Stufe und sonst höchstens je Minute.
    #[cfg(any(windows, target_os = "linux"))]
    fn log_snapshot(&self, snapshot: &MemorySnapshot) {
        let now = Instant::now();
        {
            let mut last = self
                .last_logged
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let due = last.is_none_or(|(at, level): (Instant, MemoryLevel)| {
                level != snapshot.level || now.duration_since(at) >= LOG_INTERVAL
            });
            if !due {
                return;
            }
            *last = Some((now, snapshot.level));
        }
        const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
        let gib = |bytes: u64| bytes as f64 / GIB;
        diagnostics::log(
            "speicher",
            &format!(
                "Zusage {} % ({:.1} von {:.1} GB), RAM {:.1} von {:.1} GB, Stufe {}",
                snapshot.percent,
                gib(snapshot.commit_bytes),
                gib(snapshot.limit_bytes),
                gib(snapshot.ram_used_bytes),
                gib(snapshot.ram_total_bytes),
                snapshot.level.name()
            ),
        );
    }

    fn lock(&self) -> MutexGuard<'_, Option<MemorySnapshot>> {
        self.snapshot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Einmalige Messung ohne App, für `examples/memory-probe.rs`: zwei Proben im Messtakt, dann Details.
#[cfg(any(windows, target_os = "linux"))]
pub fn probe_once() -> Option<(MemorySnapshot, std::time::Duration, model::MemoryDetails)> {
    let mut sampler = system::Sampler::new();
    sampler.snapshot();
    thread::sleep(SAMPLE_INTERVAL);
    let snapshot = sampler.snapshot()?;
    let started = std::time::Instant::now();
    let details = processes::details(snapshot.clone(), Vec::new());
    Some((snapshot, started.elapsed(), details))
}

#[cfg(any(windows, target_os = "linux"))]
pub fn details(
    snapshot: MemorySnapshot,
    roots: Vec<AgentRoot>,
) -> Result<model::MemoryDetails, String> {
    Ok(processes::details(snapshot, roots))
}

/// Gilt `pid` mit genau dieser Startzeit jetzt noch als Waise?
#[cfg(any(windows, target_os = "linux"))]
pub fn is_current_orphan(pid: u32, started_at: f64) -> bool {
    processes::is_current_orphan(pid, started_at)
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn is_current_orphan(_pid: u32, _started_at: f64) -> bool {
    false
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn details(
    _snapshot: MemorySnapshot,
    _roots: Vec<AgentRoot>,
) -> Result<model::MemoryDetails, String> {
    Err("Speichermessung ist auf diesem System nicht verfügbar".to_owned())
}
