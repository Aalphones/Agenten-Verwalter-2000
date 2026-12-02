//! Job Object je App-Lauf: Agenten-Prozesse und ihre Kinder enden mit dem Verwalter.
//!
//! Aufgenommen wird nur, wer hier ausdrücklich `adopt` aufruft — nie der Verwalter selbst, denn der
//! Updater (`app_update/swap.rs`) muss das Ende des Verwalters überleben.
use std::process::Child;

#[cfg(windows)]
mod platform {
    use std::mem::size_of;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use std::ptr;
    use std::sync::OnceLock;

    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    /// Das Handle wird nie geschlossen: Windows beendet die Mitglieder, wenn der Verwalter endet
    /// und damit das letzte Handle des Jobs verschwindet.
    static JOB: OnceLock<Result<usize, String>> = OnceLock::new();

    fn create() -> Result<usize, String> {
        // SAFETY: both arguments may be null (default security, unnamed job).
        let job: HANDLE = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if job.is_null() {
            return Err(format!(
                "Job Object nicht angelegt: {}",
                std::io::Error::last_os_error()
            ));
        }
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: limits is a fully initialized extended-limit structure of the stated size.
        let configured = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
                    .unwrap_or(u32::MAX),
            )
        };
        if configured == 0 {
            return Err(format!(
                "Job Object nicht eingestellt: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(job as usize)
    }

    pub fn adopt(child: &Child) -> Result<(), String> {
        let job = JOB.get_or_init(create).clone()?;
        // SAFETY: job is the valid job handle owned for the process lifetime; the child handle
        // stays valid while `child` is borrowed.
        let assigned =
            unsafe { AssignProcessToJobObject(job as HANDLE, child.as_raw_handle() as HANDLE) };
        if assigned == 0 {
            return Err(format!(
                "Prozess nicht ins Job Object aufgenommen: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    }
}

/// Nimmt den frisch gestarteten Kindprozess ins Job Object auf. Ein Fehler ändert nichts am Start;
/// der Prozess läuft dann nur ohne den Schutz vor Waisen. Kinder, die er vor der Aufnahme schon
/// gestartet hat, bleiben außerhalb des Jobs (kleines Wettlauf-Fenster).
pub fn adopt(child: &Child) {
    #[cfg(windows)]
    if let Err(error) = platform::adopt(child) {
        eprintln!("{error}");
    }
    #[cfg(not(windows))]
    {
        let _ = child;
    }
}
