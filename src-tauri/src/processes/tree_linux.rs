//! Abschuss eines ganzen Prozessbaums unter Linux.
use super::stat_linux;

const INIT_PID: u32 = 1;

/// Hält von der Wurzel abwärts jeden Prozess an, bevor seine Kinder gesammelt werden — sonst
/// entstünden währenddessen neue —, und beendet dann alle.
pub fn kill_tree(root: u32) {
    let mut stopped: Vec<u32> = Vec::new();
    let mut pending = vec![root];
    while let Some(pid) = pending.pop() {
        if stopped.contains(&pid) || !send(pid, libc::SIGSTOP) {
            continue;
        }
        stopped.push(pid);
        pending.extend(children(pid));
    }
    for pid in stopped {
        send(pid, libc::SIGKILL);
    }
}

fn children(parent_pid: u32) -> Vec<u32> {
    stat_linux::pids()
        .into_iter()
        .filter(|pid: &u32| {
            stat_linux::read(*pid)
                .is_some_and(|stat: stat_linux::Stat| stat.parent_pid == parent_pid)
        })
        .collect()
}

/// PID 0, 1, die eigene und Werte, die als `pid_t` negativ würden, bekommen nie ein Signal:
/// `kill(0)` und `kill(-1)` träfen ganze Gruppen.
fn send(pid: u32, signal: libc::c_int) -> bool {
    let Ok(target) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid == 0 || pid == INIT_PID || pid == std::process::id() {
        return false;
    }
    // SAFETY: kill takes plain integers; target is a single positive process id.
    unsafe { libc::kill(target, signal) == 0 }
}
