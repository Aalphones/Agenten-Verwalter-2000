//! Kindprozesse der App; Plattformunterschiede beim Starten bleiben hier gekapselt.
use std::process::{Command, Stdio};

#[cfg(target_os = "linux")]
pub mod stat_linux;
#[cfg(target_os = "linux")]
mod tree_linux;

/// Unterdrückt das Konsolenfenster, das Windows für jeden Kindprozess einer GUI-App öffnet.
pub fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = command;
    }
}

/// Windows zeigt für diesen Prozess und seine Kindprozesse keine Fehlerfenster. Scheitert der Start
/// eines Kindprozesses (etwa `git.exe` mangels Speicher), hielte sonst ein modales Fenster den
/// wartenden Aufrufer bis zum Klick fest; Kindprozesse erben den Modus (ADR 097).
pub fn suppress_error_dialogs() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Diagnostics::Debug::{
            SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
        };
        // SAFETY: keine Zeiger; ändert nur den Fehlermodus dieses Prozesses. Der Rückgabewert ist
        // der alte Modus und wird nicht gebraucht.
        unsafe {
            SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
        }
    }
}

/// Beendet den Baum eines eigenen Kindprozesses — `bash -c` und die Agenten starten ihre Helfer als
/// eigene Prozesse, die den Abschuss der Wurzel sonst überleben.
pub fn kill_process_tree(pid: u32) {
    #[cfg(windows)]
    taskkill(pid);
    // Linux vergibt die PID nach dem Ende des Kindes neu; ein fremder Prozess darunter hat einen
    // anderen Elternprozess.
    #[cfg(target_os = "linux")]
    if stat_linux::read(pid)
        .is_some_and(|stat: stat_linux::Stat| stat.parent_pid == std::process::id())
    {
        tree_linux::kill_tree(pid);
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    let _ = pid;
}

/// Wie [`kill_process_tree`] für einen Prozess, der kein eigenes Kind ist. Der Aufrufer prüft
/// unmittelbar davor, dass die PID noch zur Waise gehört.
pub fn kill_orphan_tree(pid: u32) {
    #[cfg(windows)]
    taskkill(pid);
    #[cfg(target_os = "linux")]
    tree_linux::kill_tree(pid);
    #[cfg(not(any(windows, target_os = "linux")))]
    let _ = pid;
}

/// `/T` nimmt die Kindprozesse mit.
#[cfg(windows)]
fn taskkill(pid: u32) {
    let mut taskkill = Command::new("taskkill");
    taskkill
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_console(&mut taskkill);
    let _ = taskkill.status();
}

/// Gegenstück zu `hide_console`: Unter Windows bekommt der Kindprozess ein eigenes sichtbares
/// Konsolenfenster (für Programme, die dem Nutzer etwas anzeigen oder von ihm lesen). Anderswo gibt
/// es kein Fenster, die Ein- und Ausgaben gehen ins Leere.
pub fn show_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        command.creation_flags(CREATE_NEW_CONSOLE);
    }
    #[cfg(not(windows))]
    {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
    }
}
