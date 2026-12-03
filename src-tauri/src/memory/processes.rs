//! Prozessbäume, Waisen und Fremdprogramme; Liste und Waisen-Regel liefert `process_list`.
use std::collections::{HashMap, HashSet};

use super::AgentRoot;
use super::model::{
    MemoryDetails, MemoryOrphan, MemoryProcessTree, MemoryProgram, MemorySessionUsage,
    MemorySnapshot,
};
use super::process_list::{list, orphan_name};

const MAX_PROGRAMS: usize = 5;

#[derive(Clone)]
pub struct ProcessRecord {
    pub pid: u32,
    pub parent_pid: u32,
    pub image: String,
    pub bytes: u64,
    /// Millisekunden seit 1970; 0, wenn nicht lesbar.
    pub started_at: f64,
}

pub fn details(snapshot: MemorySnapshot, roots: Vec<AgentRoot>) -> MemoryDetails {
    let processes = list();
    let by_pid = index_by_pid(&processes);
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

/// Verwaiste Agenten-Kommandozeilen außerhalb jedes Session-Baums; ihre Bäume landen in `claimed`.
fn collect_orphans(
    processes: &[ProcessRecord],
    by_pid: &HashMap<u32, usize>,
    claimed: &mut HashSet<u32>,
) -> Vec<MemoryOrphan> {
    let mut orphans = Vec::new();
    for process in processes {
        if claimed.contains(&process.pid) {
            continue;
        }
        let Some(name) = orphan_name(process, processes, by_pid) else {
            continue;
        };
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
            image: name,
        });
    }
    orphans.sort_by_key(|orphan: &MemoryOrphan| std::cmp::Reverse(orphan.bytes));
    orphans
}

/// Frischer Schnappschuss: ist `pid` mit genau dieser Startzeit noch eine Waise? Die Startzeit
/// schützt davor, dass das System die PID inzwischen an ein fremdes Programm vergeben hat.
pub fn is_current_orphan(pid: u32, started_at: f64) -> bool {
    let processes = list();
    let by_pid = index_by_pid(&processes);
    collect_orphans(&processes, &by_pid, &mut HashSet::new())
        .iter()
        .any(|orphan: &MemoryOrphan| {
            orphan.pid == pid && (orphan.started_at - started_at).abs() < 1.0
        })
}

fn index_by_pid(processes: &[ProcessRecord]) -> HashMap<u32, usize> {
    processes
        .iter()
        .enumerate()
        .map(|(index, process): (usize, &ProcessRecord)| (process.pid, index))
        .collect()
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
