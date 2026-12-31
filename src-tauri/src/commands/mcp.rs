use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

use crate::agents::claude::locate::find_claude;
use crate::error::CommandError;
use crate::mcp::config_files::ProbeTarget;
use crate::mcp::model::{McpConfigView, McpDraft, McpLogout, McpProbeResult, SessionMcp};
use crate::mcp::{oauth, probe};
use crate::processes::show_console;
use crate::sessions::registry::SessionRegistry;

#[derive(Default, Clone)]
pub struct McpLogin(Arc<Mutex<Option<Arc<AtomicBool>>>>);

impl McpLogin {
    fn active(&self) -> MutexGuard<'_, Option<Arc<AtomicBool>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn start(&self) -> Result<LoginRun, CommandError> {
        let mut active = self.active();
        if active.is_some() {
            return Err(CommandError::Invalid(
                "Es läuft bereits eine MCP-Anmeldung.".to_owned(),
            ));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        *active = Some(Arc::clone(&cancel));
        Ok(LoginRun {
            login: self.clone(),
            cancel,
        })
    }
}

struct LoginRun {
    login: McpLogin,
    cancel: Arc<AtomicBool>,
}

impl Drop for LoginRun {
    fn drop(&mut self) {
        *self.login.active() = None;
    }
}

impl LoginRun {
    fn cancel_flag(&self) -> &AtomicBool {
        &self.cancel
    }
}

// `async`, damit der Zugriff auf den Session-Zustand nicht auf dem Haupt-Thread läuft.

#[tauri::command]
pub async fn mcp_load(
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
) -> Result<SessionMcp, CommandError> {
    registry.mcp(&session_id)
}

/// `false`, wenn der Agent nicht zuhört und deshalb nichts angefragt wurde.
#[tauri::command]
pub async fn mcp_refresh(
    app: tauri::AppHandle,
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
) -> Result<bool, CommandError> {
    registry.refresh_mcp(&app, &session_id)
}

/// `false`, wenn der Agent nicht zuhört und deshalb nichts angefragt wurde.
#[tauri::command]
pub async fn mcp_reconnect(
    app: tauri::AppHandle,
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    server: String,
) -> Result<bool, CommandError> {
    registry.reconnect_mcp(&app, &session_id, &server)
}

/// `false`, wenn der Agent nicht zuhört und deshalb nichts angefragt wurde.
#[tauri::command]
pub async fn mcp_authenticate(
    app: tauri::AppHandle,
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    server: String,
) -> Result<bool, CommandError> {
    registry.authenticate_mcp(&app, &session_id, &server)
}

#[tauri::command]
pub async fn mcp_login(
    app: tauri::AppHandle,
    login: tauri::State<'_, McpLogin>,
    session_id: String,
    source_id: String,
    name: String,
) -> Result<(), CommandError> {
    let run = login.start()?;
    tauri::async_runtime::spawn_blocking(move || {
        let registry = app.state::<SessionRegistry>();
        let (config, _) = registry.mcp_probe_context(&session_id)?;
        let (url, settings) = config.oauth_target(&source_id, &name)?;
        let open = |raw: &str| {
            let address = oauth::address(raw)?;
            app.opener()
                .open_url(address.as_str(), None::<&str>)
                .map_err(|_| "Die Anmeldeadresse ließ sich nicht öffnen.".to_owned())
        };
        let result = oauth::login(&url, &settings, &open, run.cancel_flag());
        if result.is_ok() {
            registry.reconnect_autark_for_oauth(&app, &url);
        }
        registry.emit_mcp_changed(&app);
        result.map_err(CommandError::Invalid)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

#[tauri::command]
pub fn mcp_login_cancel(login: tauri::State<'_, McpLogin>) {
    if let Some(cancel) = login.active().as_ref() {
        cancel.store(true, Ordering::Release);
    }
}

#[tauri::command]
pub async fn mcp_logout(
    app: tauri::AppHandle,
    session_id: String,
    source_id: String,
    name: String,
) -> Result<McpLogout, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let registry = app.state::<SessionRegistry>();
        let (config, _) = registry.mcp_probe_context(&session_id)?;
        let (url, _) = config.oauth_target(&source_id, &name)?;
        let result = oauth::logout(&url);
        if result.is_ok() {
            registry.reconnect_autark_for_oauth(&app, &url);
        }
        registry.emit_mcp_changed(&app);
        result.map_err(CommandError::Invalid)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

#[tauri::command]
pub async fn mcp_claude_login(
    app: tauri::AppHandle,
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    source_id: String,
    name: String,
) -> Result<(), CommandError> {
    let Some(folder) = registry.claude_mcp_login_folder(&app, &session_id, &source_id, &name)?
    else {
        return Ok(());
    };
    let exe = find_claude().ok_or(CommandError::ClaudeNotFound)?;
    let mut command = Command::new(exe);
    command
        .args(["mcp", "login", "--", &name])
        .current_dir(folder);
    show_console(&mut command);
    let mut child = command.spawn()?;
    tauri::async_runtime::spawn_blocking(move || {
        let _ = child.wait();
        app.state::<SessionRegistry>().emit_mcp_changed(&app);
    });
    Ok(())
}

/// Mit zuhörendem Agenten eine Steueranfrage, sonst schreibt der Core die Datei; in beiden
/// Fällen `true`. `everywhere`: beim Ausschalten in allen Vorhaben, beim Einschalten ohne Wirkung.
#[tauri::command]
pub async fn mcp_toggle(
    app: tauri::AppHandle,
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    server: String,
    enabled: bool,
    everywhere: bool,
) -> Result<bool, CommandError> {
    registry.toggle_mcp(&app, &session_id, &server, enabled, everywhere)
}

/// Legt einen Server an oder ersetzt einen; Fehler als `invalid` mit einem Satz.
#[tauri::command]
pub async fn mcp_config_save(
    app: tauri::AppHandle,
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    draft: McpDraft,
) -> Result<(), CommandError> {
    registry.save_mcp_server(&app, &session_id, &draft)
}

/// Entfernt einen Server aus seiner Quelle; fehlt er, ist das kein Fehler.
#[tauri::command]
pub async fn mcp_config_remove(
    app: tauri::AppHandle,
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    source_id: String,
    name: String,
) -> Result<(), CommandError> {
    registry.remove_mcp_server(&app, &session_id, &source_id, &name)
}

/// Testet einen Entwurf, ohne ihn zu speichern; braucht keinen Agenten. Verbindungsfehler stehen
/// in `error` des Ergebnisses.
#[tauri::command]
pub async fn mcp_probe(
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    draft: McpDraft,
) -> Result<McpProbeResult, CommandError> {
    let (config, folder) = registry.mcp_probe_context(&session_id)?;
    probe_in_background(config.probe_draft(&draft), folder).await
}

/// Liest Werkzeuge und Anweisungen eines gespeicherten Servers; braucht keinen Agenten.
#[tauri::command]
pub async fn mcp_inspect(
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
    source_id: String,
    name: String,
) -> Result<McpProbeResult, CommandError> {
    let (config, folder) = registry.mcp_probe_context(&session_id)?;
    probe_in_background(config.probe_stored(&source_id, &name), folder).await
}

/// Der Server darf bis zu 20 s brauchen — nicht auf dem Thread der übrigen Befehle.
async fn probe_in_background(
    target: Result<ProbeTarget, String>,
    folder: PathBuf,
) -> Result<McpProbeResult, CommandError> {
    tauri::async_runtime::spawn_blocking(move || probe::run(target, &folder))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// Die Server aus den Konfigurationsdateien; braucht keinen Agenten.
#[tauri::command]
pub async fn mcp_config_load(
    registry: tauri::State<'_, SessionRegistry>,
    session_id: String,
) -> Result<McpConfigView, CommandError> {
    registry.mcp_config(&session_id)
}
