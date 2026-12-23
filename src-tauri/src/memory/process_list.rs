//! Windows-Prozesse, ihre privaten Commit-Werte und die Waisen-Regel.
use std::collections::HashMap;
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

use super::processes::ProcessRecord;

const WINDOWS_EPOCH_TICKS: u64 = 116_444_736_000_000_000;
const TICKS_PER_MILLISECOND: u64 = 10_000;

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            // SAFETY: this RAII wrapper owns one valid Windows handle.
            unsafe { CloseHandle(self.0) };
        }
    }
}

pub fn list() -> Vec<ProcessRecord> {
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

/// Name, unter dem `process` als Waise erscheint: eine Agenten-Kommandozeile, deren Elternprozess
/// nicht mehr existiert.
pub fn orphan_name(
    process: &ProcessRecord,
    processes: &[ProcessRecord],
    by_pid: &HashMap<u32, usize>,
) -> Option<String> {
    if process.parent_pid == 0
        || by_pid.contains_key(&process.parent_pid)
        || !is_orphan_image(process, processes, by_pid)
    {
        return None;
    }
    Some(process.image.clone())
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

fn is_orphan_image(
    process: &ProcessRecord,
    processes: &[ProcessRecord],
    by_pid: &HashMap<u32, usize>,
) -> bool {
    let image = process.image.to_ascii_lowercase();
    if matches!(image.as_str(), "claude.exe" | "codex.exe" | "agy.exe") {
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
