//! Einzelne Aufrufe von `agy` außerhalb einer Session. `agy.exe` bleibt unverändert, die
//! Zugangsdaten liest nur `agy` selbst.
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::agents::gemini::find_agy;
use crate::cli_update::{Finished, run_command};
use crate::error::CommandError;

/// Schaltet die automatische Aktualisierung von `agy` ab: den Zeitpunkt bestimmt der Knopf in den
/// Einstellungen, und keine Station wechselt mitten im Lauf die Version.
pub const AUTO_UPDATE_OFF_VARIABLE: &str = "AGY_CLI_DISABLE_AUTO_UPDATE";

pub fn command(exe: &Path) -> Command {
    let mut command = Command::new(exe);
    command.env(AUTO_UPDATE_OFF_VARIABLE, "1");
    command
}

/// Startet `agy` ohne Fenster und wartet höchstens `timeout`.
pub(crate) fn run(exe: &Path, args: &[&str], timeout: Duration) -> Result<Finished, String> {
    let mut command = command(exe);
    command.args(args);
    run_command(command, "Gemini", timeout)
}

/// Das installierte `agy`, sonst der Satz, wie man es installiert.
pub(crate) fn require_exe() -> Result<std::path::PathBuf, String> {
    find_agy().ok_or_else(|| CommandError::GeminiNotFound.to_string())
}
