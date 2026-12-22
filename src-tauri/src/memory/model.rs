//! Typen der Speicheranzeige über die Tauri-Grenze.
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum MemoryLevel {
    Ok,
    Caution,
    Critical,
}

impl MemoryLevel {
    /// Kleingeschriebener Name wie in der Serialisierung.
    pub fn name(self) -> &'static str {
        match self {
            MemoryLevel::Ok => "ok",
            MemoryLevel::Caution => "caution",
            MemoryLevel::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemorySnapshot {
    /// serde liefert Größen als JSON-Zahl; sie bleiben unter der TypeScript-Genauigkeitsgrenze.
    #[ts(type = "number")]
    pub commit_bytes: u64,
    #[ts(type = "number")]
    pub limit_bytes: u64,
    #[ts(type = "number")]
    pub ram_used_bytes: u64,
    #[ts(type = "number")]
    pub ram_total_bytes: u64,
    #[ts(type = "number")]
    pub swap_used_bytes: u64,
    pub swap_measured: bool,
    /// Reserviertes zählt mit: Windows ja, Linux nein.
    pub counts_reserved: bool,
    pub percent: u8,
    pub level: MemoryLevel,
    pub idle_minutes: u32,
    pub measured_at: f64,
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemoryProcessTree {
    pub pid: u32,
    #[ts(type = "number")]
    pub bytes: u64,
    pub helpers: u32,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemorySessionUsage {
    pub session_id: String,
    pub project_id: String,
    pub tree: MemoryProcessTree,
    pub busy: bool,
    pub background: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemoryOrphan {
    pub pid: u32,
    pub started_at: f64,
    #[ts(type = "number")]
    pub bytes: u64,
    pub helpers: u32,
    pub image: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemoryProgram {
    pub name: String,
    pub processes: u32,
    #[ts(type = "number")]
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemoryDetails {
    pub snapshot: MemorySnapshot,
    pub sessions: Vec<MemorySessionUsage>,
    pub orphans: Vec<MemoryOrphan>,
    pub app: MemoryProgram,
    pub programs: Vec<MemoryProgram>,
    #[ts(type = "number")]
    pub rest_bytes: u64,
}
