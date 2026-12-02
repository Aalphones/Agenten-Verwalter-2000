//! Windows-Prozesse und ihre privaten Commit-Werte.
use std::collections::{HashMap, HashSet};
use std::mem::size_of;

use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

use super::AgentRoot;
use super::model::{
    MemoryDetails, MemoryOrphan, MemoryProcessTree, MemoryProgram, MemorySessionUsage,
    MemorySnapshot,
};

const WINDOWS_EPOCH_TICKS: u64 = 116_444_736_000_000_000;
const TICKS_PER_MILLISECOND: u64 = 10_000;
const MAX_PROGRAMS: usize = 5;

#[derive(Clone)]
struct ProcessRecord {
    pid: u32,
    parent_pid: u32,
    image: String,
    bytes: u64,
    started_at: f64,
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            // SAFETY: this RAII wrapper owns one valid Windows handle.
            unsafe { CloseHandle(self.0) };
        }
    }
}

pub fn details(snapshot: MemorySnapshot, roots: Vec<AgentRoot>) -> MemoryDetails {
    let processes = list();
    let by_pid: HashMap<u32, usize> = processes
        .iter()
        .enumerate()
        .map(|(index, process): (usize, &ProcessRecord)| (process.pid, index))
        .collect();
    let mut claimed = HashSet::new();
    let mut sessions = Vec::new();

    for root in roots {
        if !by_pid.contains_key(&root.pid) || claimed.contains(&root.pid) {
            continue;
        }
        let members = descendants(root.pid, &processes, &by_pid);
        for pid in &members {
            claimed.insert(*pid);
        }
        let bytes = members
            .iter()
            .filter_map(|pid: &u32| by_pid.get(pid))
            .map(|index: &usize| processes[*index].bytes)
            .fold(0_u64, u64::saturating_add);
        sessions.push(MemorySessionUsage {
            session_id: root.session_id,
            project_id: root.project_id,
            tree: MemoryProcessTree {
                pid: root.pid,
                bytes,
                helpers: u32::try_from(members.len().saturating_sub(1)).unwrap_or(u32::MAX),
            },
            busy: root.busy,
            background: root.background,
        });
    }
    sessions.sort_by(|left: &MemorySessionUsage, right: &MemorySessionUsage| {
        right.tree.bytes.cmp(&left.tree.bytes)
    });

    let orphans = collect_orphans(&processes, &by_pid, &mut claimed);

    let app_pid = std::process::id();
    let app_members = descendants(app_pid, &processes, &by_pid)
        .into_iter()
        .filter(|pid: &u32| !claimed.contains(pid))
        .collect::<Vec<u32>>();
    for pid in &app_members {
        claimed.insert(*pid);
    }
    let app = program_for_members(current_image(), &app_members, &processes, &by_pid);

    let mut programs_by_name: HashMap<String, MemoryProgram> = HashMap::new();
    for process in &processes {
        if claimed.contains(&process.pid) {
            continue;
        }
        let program = programs_by_name
            .entry(process.image.clone())
            .or_insert_with(|| MemoryProgram {
                name: process.image.clone(),
                processes: 0,
                bytes: 0,
            });
        program.processes = program.processes.saturating_add(1);
        program.bytes = program.bytes.saturating_add(process.bytes);
    }
    let mut programs = programs_by_name
        .into_values()
        .collect::<Vec<MemoryProgram>>();
    programs.sort_by_key(|program: &MemoryProgram| std::cmp::Reverse(program.bytes));
    programs.truncate(MAX_PROGRAMS);

    let measured_bytes: u64 = processes
        .iter()
        .map(|process: &ProcessRecord| process.bytes)
        .fold(0_u64, u64::saturating_add);
    MemoryDetails {
        rest_bytes: snapshot.commit_bytes.saturating_sub(measured_bytes),
        snapshot,
        sessions,
        orphans,
        app,
        programs,
    }
}

/// Prozesse außerhalb jedes Session-Baums, deren Elternprozess nicht mehr existiert; ihre Bäume
/// landen in `claimed`.
fn collect_orphans(
    processes: &[ProcessRecord],
    by_pid: &HashMap<u32, usize>,
    claimed: &mut HashSet<u32>,
) -> Vec<MemoryOrphan> {
    let mut orphans = Vec::new();
    for process in processes {
        if claimed.contains(&process.pid)
            || process.parent_pid == 0
            || by_pid.contains_key(&process.parent_pid)
            || !is_orphan_image(process, processes, by_pid)
        {
            continue;
        }
        let members = descendants(process.pid, processes, by_pid);
        for pid in &members {
            claimed.insert(*pid);
        }
        let bytes = members
            .iter()
            .filter_map(|pid: &u32| by_pid.get(pid))
            .map(|index: &usize| processes[*index].bytes)
            .fold(0_u64, u64::saturating_add);
        orphans.push(MemoryOrphan {
            pid: process.pid,
            started_at: process.started_at,
            bytes,
            helpers: u32::try_from(members.len().saturating_sub(1)).unwrap_or(u32::MAX),
            image: process.image.clone(),
        });
    }
    orphans.sort_by_key(|orphan: &MemoryOrphan| std::cmp::Reverse(orphan.bytes));
    orphans
}

/// Frischer Schnappschuss: ist `pid` mit genau dieser Startzeit noch eine Waise? Die Startzeit
/// schützt davor, dass Windows die PID inzwischen an ein fremdes Programm vergeben hat.
pub fn is_current_orphan(pid: u32, started_at: f64) -> bool {
    let processes = list();
    let by_pid: HashMap<u32, usize> = processes
        .iter()
        .enumerate()
        .map(|(index, process): (usize, &ProcessRecord)| (process.pid, index))
        .collect();
    collect_orphans(&processes, &by_pid, &mut HashSet::new())
        .iter()
        .any(|orphan: &MemoryOrphan| {
            orphan.pid == pid && (orphan.started_at - started_at).abs() < 1.0
        })
}

fn list() -> Vec<ProcessRecord> {
    // SAFETY: Toolhelp accepts this flag and the current-process sentinel for a process snapshot.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot.is_null() || snapshot == INVALID_HANDLE_VALUE {
        return Vec::new();
    }
    let _snapshot = OwnedHandle(snapshot);
    let mut entry = PROCESSENTRY32W {
        dwSize: u32::try_from(size_of::<PROCESSENTRY32W>()).unwrap_or(u32::MAX),
        ..Default::default()
    };
    // SAFETY: entry points to writable storage with dwSize initialized as required by Toolhelp.
    if unsafe { Process32FirstW(snapshot, &mut entry) } == 0 {
        return Vec::new();
    }
    let mut processes = Vec::new();
    loop {
        let image_end = entry
            .szExeFile
            .iter()
            .position(|unit: &u16| *unit == 0)
            .unwrap_or(entry.szExeFile.len());
        let image = String::from_utf16_lossy(&entry.szExeFile[..image_end]);
        let (bytes, started_at) = process_metrics(entry.th32ProcessID);
        processes.push(ProcessRecord {
            pid: entry.th32ProcessID,
            parent_pid: entry.th32ParentProcessID,
            image,
            bytes,
            started_at,
        });
        // SAFETY: entry remains a valid writable PROCESSENTRY32W for the snapshot handle.
        if unsafe { Process32NextW(snapshot, &mut entry) } == 0 {
            break;
        }
    }
    processes
}

fn process_metrics(pid: u32) -> (u64, f64) {
    // SAFETY: OpenProcess is called with query-only access for one snapshot PID.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return (0, 0.0);
    }
    let _handle = OwnedHandle(handle);
    let mut counters = PROCESS_MEMORY_COUNTERS_EX {
        cb: u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS_EX>()).unwrap_or(u32::MAX),
        ..Default::default()
    };
    // SAFETY: the EX structure begins with PROCESS_MEMORY_COUNTERS and cb is its full size.
    let has_memory = unsafe {
        GetProcessMemoryInfo(
            handle,
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),
            counters.cb,
        )
    } != 0;
    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: all FILETIME values are valid output locations and handle is open.
    let has_time =
        unsafe { GetProcessTimes(handle, &mut creation, &mut exit, &mut kernel, &mut user) } != 0;
    let bytes = if has_memory {
        counters.PrivateUsage as u64
    } else {
        0
    };
    let started_at = if has_time {
        let ticks = (u64::from(creation.dwHighDateTime) << 32) | u64::from(creation.dwLowDateTime);
        ticks
            .saturating_sub(WINDOWS_EPOCH_TICKS)
            .checked_div(TICKS_PER_MILLISECOND)
            .unwrap_or(0) as f64
    } else {
        0.0
    };
    (bytes, started_at)
}

fn descendants(
    root_pid: u32,
    processes: &[ProcessRecord],
    by_pid: &HashMap<u32, usize>,
) -> HashSet<u32> {
    if !by_pid.contains_key(&root_pid) {
        return HashSet::new();
    }
    let mut members = HashSet::from([root_pid]);
    let mut pending = vec![root_pid];
    while let Some(parent_pid) = pending.pop() {
        let Some(parent_index) = by_pid.get(&parent_pid).copied() else {
            continue;
        };
        for child in processes.iter().filter(|process: &&ProcessRecord| {
            process.parent_pid == parent_pid
                && process.started_at >= processes[parent_index].started_at
        }) {
            if members.insert(child.pid) {
                pending.push(child.pid);
            }
        }
    }
    members
}

fn is_orphan_image(
    process: &ProcessRecord,
    processes: &[ProcessRecord],
    by_pid: &HashMap<u32, usize>,
) -> bool {
    let image = process.image.to_ascii_lowercase();
    if image == "claude.exe" || image == "codex.exe" {
        return true;
    }
    image == "node.exe"
        && (processes.iter().any(|candidate: &ProcessRecord| {
            candidate.parent_pid == process.pid
                && candidate.image.eq_ignore_ascii_case("claude.exe")
        }) || by_pid
            .get(&process.parent_pid)
            .is_some_and(|parent_index: &usize| {
                processes[*parent_index]
                    .image
                    .eq_ignore_ascii_case("claude.exe")
            }))
}

fn program_for_members(
    name: String,
    members: &[u32],
    processes: &[ProcessRecord],
    by_pid: &HashMap<u32, usize>,
) -> MemoryProgram {
    let bytes = members
        .iter()
        .filter_map(|pid: &u32| by_pid.get(pid))
        .map(|index: &usize| processes[*index].bytes)
        .fold(0_u64, u64::saturating_add);
    MemoryProgram {
        name,
        processes: u32::try_from(members.len()).unwrap_or(u32::MAX),
        bytes,
    }
}

fn current_image() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|path: std::path::PathBuf| {
            path.file_name()
                .map(|name: &std::ffi::OsStr| name.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "verwalter".to_owned())
}
