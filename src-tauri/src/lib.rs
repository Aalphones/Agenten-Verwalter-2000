pub mod account;
mod acp;
pub mod agents;
pub mod app_update;
pub mod archive;
pub mod artifacts;
pub mod attachments;
pub mod background;
pub mod changes;
pub mod cli_update;
pub mod codex;
pub mod codex_account;
pub mod codex_update;
pub mod commands;
pub mod consumption;
pub mod context;
#[cfg(windows)]
mod credential_store;
pub mod db;
pub mod design;
pub mod diagnostics;
pub mod environment;
pub mod error;
pub mod file_links;
pub mod files;
pub mod filesystem;
pub mod gemini;
pub mod gemini_account;
pub mod gemini_update;
pub mod git;
pub mod implementation;
pub mod keep_awake;
pub mod limit_resume;
pub mod lmstudio;
pub mod mcp;
pub mod mcp_access;
pub mod memory;
pub mod notes;
pub mod notices;
pub mod processes;
pub mod projects;
pub mod prompt_cache;
pub mod providers;
pub mod recovery;
pub mod report;
pub mod repositories;
pub mod retention;
pub mod retro;
pub mod review;
pub mod runs;
pub mod session_files;
pub mod sessions;
pub mod settings;
pub mod side;
pub mod skills;
pub mod skins;
pub mod sourcing;
pub mod standalone;
pub mod station_hooks;
pub mod terminal;
pub mod tldr;
pub mod translator;
pub mod usage;
pub mod vault;
pub mod voice;
pub mod worktrees;

use std::path::PathBuf;
use std::sync::Arc;

use tauri::Manager;

use account::AccountService;
use agents::availability::AvailabilityService;
use app_update::AppUpdateService;
use cli_update::CliUpdateService;
use codex::models::CodexService;
use codex_account::CodexAccountService;
use codex_update::CodexUpdateService;
use db::Database;
use environment::EnvironmentService;
use filesystem::workspace::data_dir;
use gemini::models::GeminiService;
use gemini_account::GeminiAccountService;
use gemini_update::GeminiUpdateService;
use keep_awake::KeepAwake;
use memory::MemoryService;
use session_files::handles::ViewHandles;
use sessions::registry::SessionRegistry;
use terminal::TerminalService;
use usage::UsageService;
use vault::VaultService;
use voice::VoiceService;

/// Füllt das Laufzeit-Gedächtnis einmalig aus den alten Hintergrund-Einträgen. Ein Fehler geht
/// ins Protokoll, die App startet weiter.
fn start_runs_backfill(database: Arc<Database>) {
    let spawned = std::thread::Builder::new()
        .name("runs-backfill".to_owned())
        .spawn(move || {
            if let Err(error) = database.with(runs::backfill::run) {
                eprintln!("Laufzeit-Gedächtnis nicht übernommen: {error}");
            }
        });
    if let Err(error) = spawned {
        eprintln!("Laufzeit-Gedächtnis nicht übernommen: {error}");
    }
}

/// Räumt abgelaufene Einträge aus dem Papierkorb der Bibliothek.
fn start_trash_purge(data_dir: PathBuf) {
    let spawned = std::thread::Builder::new()
        .name("vault-trash".to_owned())
        .spawn(move || {
            let trash_root: PathBuf = vault::edit::trash_root(&data_dir);
            vault::edit::purge_trash(&trash_root, vault::edit::TRASH_MAX_AGE);
        });
    if let Err(error) = spawned {
        eprintln!("Papierkorb der Bibliothek nicht aufgeräumt: {error}");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Zuerst: ab hier steht jede Wartezeit und jeder Stillstand im Protokoll.
            diagnostics::init(&data_dir(app.handle())?, !cfg!(debug_assertions));
            diagnostics::install_panic_hook();
            diagnostics::log_start(app.handle());
            // Ohne Datenbank startet die App nicht: ein stiller Weiterlauf verlöre jede Session beim Beenden.
            let database = Arc::new(Database::open(
                &data_dir(app.handle())?.join(db::FILE_NAME),
            )?);
            let providers = providers::ProviderService::new(&data_dir(app.handle())?);
            providers.recover(&database);
            app.manage(providers);
            // Nur hier, vor `SessionRegistry::restore` und jedem Hintergrund-Thread: `VACUUM`
            // blockiert die Datenbank für Sekunden.
            retention::compact_if_worthwhile(&database);
            attachments::clear_staging(app.handle());
            if let Err(error) = skins::purge_on_start(app.handle(), &database) {
                eprintln!("Skin-Pakete nicht aufgeräumt: {error}");
            }
            start_runs_backfill(Arc::clone(&database));
            let registry = SessionRegistry::restore(app.handle(), Arc::clone(&database))?;
            app.manage(registry);
            app.manage(commands::mcp::McpLogin::default());
            app.manage(MemoryService::start(app.handle().clone()));
            skins::icon::apply_with(app.handle(), &database);
            app.manage(database);
            app.manage(Arc::new(consumption::cache::ConsumptionCache::default()));
            app.manage(UsageService::new());
            app.manage(CodexService::new());
            app.manage(AccountService::new());
            app.manage(CodexAccountService::new());
            app.manage(GeminiService::new());
            app.manage(GeminiAccountService::new());
            app.manage(AvailabilityService::new());
            // Im Hintergrund: Codex braucht für die Frage nach dem Konto bis zu 20 s, `agy` bis zu
            // 15 s.
            app.state::<AvailabilityService>()
                .refresh_codex(app.handle());
            app.state::<AvailabilityService>()
                .refresh_gemini(app.handle());
            app.manage(CliUpdateService::new());
            app.manage(CodexUpdateService::new());
            app.manage(GeminiUpdateService::new());
            app.manage(EnvironmentService::new());
            app.manage(VaultService::new());
            let app_update = AppUpdateService::new();
            if let Some(exe) = app_update.exe() {
                app_update::swap::cleanup(exe);
            }
            app.manage(app_update);
            app.manage(VoiceService::new());
            app.manage(TerminalService::new());
            app.manage(KeepAwake::start(app.handle()));
            SessionRegistry::start_reaper(app.handle().clone());
            SessionRegistry::resume_commit_scans(app.handle().clone());
            retention::start(app.handle().clone());
            app.manage(ViewHandles::default());
            app.manage(design::DesignFolders::default());
            app.manage(report::TidyRuns::default());
            app.manage(report::SummaryRuns::default());
            app.manage(report::ReportNudges::default());
            app.manage(implementation::background::StationGates::default());
            app.manage(implementation::background::StationClosings::default());
            // Ohne Server fehlen nur Artefakte und Betrachter; `artifacts_list`, `file_view_url` und
            // `vault_preview_url` melden das.
            match artifacts::server::start(app.handle().clone()) {
                Ok(server) => {
                    app.manage(server);
                }
                Err(error) => eprintln!("Server für Artefakte nicht gestartet: {error}"),
            }
            // Ohne Zugang starten die Agenten ohne die Werkzeuge des Verwalters.
            match mcp_access::start(app.handle().clone()) {
                Ok(access) => {
                    app.manage(access);
                }
                Err(error) => eprintln!("MCP-Zugang nicht gestartet: {error}"),
            }
            // Im Hintergrund: der Start wartet nie auf den Abgleich.
            vault::spawn_scan(app.handle());
            start_trash_purge(data_dir(app.handle())?);
            // Faden, Kanal und Zustand jetzt: bei erschöpfter Speicherzusage entsteht kein neuer Faden.
            app.manage(recovery::RecoveryState::default());
            recovery::watch(app.handle());
            diagnostics::start_watchdog(app.handle().clone());
            // Zuletzt: ein Gate-Ende braucht alle Dienste oben, auch den MCP-Zugang für die Agenten.
            implementation::completion::resume_queued(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::projects::project_list,
            commands::providers::providers_list,
            commands::providers::providers_models,
            commands::providers::providers_verify,
            commands::providers::providers_save,
            commands::providers::providers_delete,
            commands::providers::providers_set_default_model,
            commands::providers::providers_recent_models,
            commands::providers::cloud_limits_get,
            commands::providers::cloud_limits_set,
            commands::projects::project_create,
            commands::projects::project_rename,
            commands::projects::project_set_auto_handoff,
            commands::projects::project_add_repository,
            commands::projects::project_archive,
            commands::archive::archive_search,
            commands::archive::project_restore,
            commands::retention::retention_preview,
            commands::sessions::session_list,
            commands::sessions::session_overlaps,
            commands::sessions::session_create_in_project,
            commands::sessions::session_pause,
            commands::sessions::session_resume,
            commands::sessions::session_cancel,
            commands::sessions::session_retire_agent,
            commands::sessions::session_rename,
            commands::sessions::session_delete,
            commands::sessions::session_set_viewed,
            commands::sessions::session_restart,
            commands::sessions::session_set_model,
            commands::sessions::session_cancel_auto_handoff,
            commands::sessions::session_set_mode,
            commands::sessions::session_set_effort,
            commands::sessions::session_set_chrome,
            commands::sessions::session_set_agent,
            commands::sessions::session_set_target,
            commands::sessions::session_log,
            commands::chat::chat_history,
            commands::chat::chat_send,
            commands::chat::chat_answer,
            commands::context::context_load,
            commands::context::context_refresh,
            commands::mcp::mcp_load,
            commands::mcp::mcp_refresh,
            commands::mcp::mcp_reconnect,
            commands::mcp::mcp_toggle,
            commands::mcp::mcp_authenticate,
            commands::mcp::mcp_login,
            commands::mcp::mcp_login_cancel,
            commands::mcp::mcp_logout,
            commands::mcp::mcp_claude_login,
            commands::mcp::mcp_config_load,
            commands::mcp::mcp_config_save,
            commands::mcp::mcp_config_remove,
            commands::mcp::mcp_probe,
            commands::mcp::mcp_inspect,
            commands::usage::usage_load,
            commands::usage::usage_refresh,
            commands::memory::memory_load,
            commands::memory::memory_details,
            commands::memory::memory_kill_orphan,
            commands::diagnostics::diagnostics_ui_stall,
            commands::diagnostics::diagnostics_ui_slow,
            commands::recovery::recovery_take_notice,
            commands::availability::agents_availability,
            commands::account::account_load,
            commands::account::account_login,
            commands::cli_update::cli_update_load,
            commands::cli_update::cli_update_run,
            commands::app_update::app_update_load,
            commands::app_update::app_update_install,
            commands::attachments::attachment_add_files,
            commands::attachments::attachment_add_bytes,
            commands::attachments::attachment_discard,
            commands::skills::skill_list_for_session,
            commands::skills::skill_list_for_repositories,
            commands::skills::skill_uses,
            commands::skins::skins_list,
            commands::skins::skins_get,
            commands::skins::skins_create,
            commands::skins::skins_rename,
            commands::skins::skins_save,
            commands::skins::skins_set_image,
            commands::skins::skins_remove_image,
            commands::skins::skins_delete,
            commands::skins::skins_undelete,
            commands::skins::skins_export,
            commands::skins::skins_import,
            commands::skins::skins_tool_usage,
            commands::background::background_load,
            commands::background::background_output,
            commands::background::background_stop,
            commands::tool_details::tool_detail,
            commands::repositories::repository_list,
            commands::repositories::repository_add,
            commands::repositories::repository_remove,
            commands::changes::changes_load,
            commands::changes::changes_file_diff,
            commands::changes::changes_file_lines,
            commands::files::files_tree,
            commands::files::files_ignored_children,
            commands::files::files_read,
            commands::files::files_history,
            commands::files::files_commit_diff,
            commands::session_files::session_files_list,
            commands::session_files::session_file_read,
            commands::session_files::file_view_url,
            commands::session_files::file_reveal,
            commands::session_files::file_open_default,
            commands::session_files::file_open_in_editor,
            commands::git::git_status,
            commands::git::git_branches,
            commands::git::git_commit,
            commands::git::git_push,
            commands::git::git_pull,
            commands::git::git_fetch,
            commands::git::git_switch,
            commands::git::git_create_branch,
            commands::git::git_abort_operation,
            commands::git::git_discard,
            commands::git::git_stash_push,
            commands::git::git_stash_list,
            commands::git::git_stash_pop,
            commands::git::git_pull_rebase,
            commands::git::git_merge,
            commands::git::git_delete_branch,
            commands::git::git_create_ticket_worktree,
            commands::git::git_open,
            commands::git::git_log,
            commands::git::git_suggest_message,
            commands::file_links::file_link_open,
            commands::file_links::file_link_resolve,
            commands::artifacts::artifacts_list,
            commands::artifacts::artifact_open_default,
            commands::artifacts::artifact_reveal,
            commands::side::side_ask,
            commands::side::side_load,
            commands::side::side_dismiss,
            commands::tldr::tldr_session_load,
            commands::tldr::tldr_session_create,
            commands::tldr::tldr_handoff_brief,
            commands::tldr::tldr_project_load,
            commands::tldr::tldr_project_create,
            commands::tldr::tldr_set_carry,
            commands::retro::retro_run,
            commands::consumption::consumption_session,
            commands::consumption::consumption_implementation,
            commands::consumption::session_overview,
            commands::consumption::consumption_compare,
            commands::consumption::consumption_backfill,
            commands::consumption::consumption_mark_add,
            commands::consumption::consumption_mark_remove,
            commands::providers::cloud_report,
            commands::report::report_load,
            commands::report::report_of_session,
            commands::report::report_retidy,
            commands::report::report_cancel_tidy,
            commands::report::report_tidying,
            commands::report::report_summarize,
            commands::report::report_cancel_summary,
            commands::implementation::implementation_list,
            commands::implementation::implementation_report,
            commands::implementation::implementation_new_inquiry,
            commands::implementation::implementation_rename,
            commands::implementation::implementation_set_auto_start,
            commands::implementation::implementation_set_stop_after_current,
            commands::implementation::implementation_start_station,
            commands::implementation::implementation_station_detail,
            commands::implementation::implementation_cancel_countdown,
            commands::implementation::implementation_set_station_plan,
            commands::implementation::implementation_cancel,
            commands::implementation::implementation_delete,
            commands::implementation::implementation_apply_cancel,
            commands::implementation::implementation_discard_cancel,
            commands::implementation::implementation_complete_station,
            commands::notes::note_read,
            commands::notes::note_write,
            commands::terminal::terminal_list,
            commands::terminal::terminal_open,
            commands::terminal::terminal_attach,
            commands::terminal::terminal_detach,
            commands::terminal::terminal_write,
            commands::terminal::terminal_resize,
            commands::terminal::terminal_close,
            commands::settings::settings_load,
            commands::settings::settings_update,
            commands::settings::settings_local_models,
            commands::environment::environment_status,
            commands::environment::environment_mirror,
            commands::vault::vault_status,
            commands::vault::vault_create_skeleton,
            commands::vault::vault_rescan,
            commands::vault::vault_find,
            commands::vault::vault_open,
            commands::vault::vault_tree,
            commands::vault::vault_read_text,
            commands::vault::vault_write_text,
            commands::vault::vault_delete_file,
            commands::vault::vault_restore_file,
            commands::vault::vault_preview_url,
            commands::vault::vault_example_url,
            commands::design::design_candidates_list,
            commands::design::design_candidate_get,
            commands::design::design_candidate_apply,
            commands::design::design_candidate_reject,
            commands::design::design_candidate_revert,
            commands::design::design_candidate_preview_url,
            commands::claude::claude_models,
            commands::agent_models::agent_models,
            commands::codex_account::codex_account_load,
            commands::codex_account::codex_account_login,
            commands::codex_update::codex_update_load,
            commands::codex_update::codex_update_run,
            commands::gemini_account::gemini_account_load,
            commands::gemini_account::gemini_account_login,
            commands::gemini_update::gemini_update_load,
            commands::gemini_update::gemini_update_run,
            commands::voice::voice_model_status,
            commands::voice::voice_model_download,
            commands::voice::voice_model_cancel_download,
            commands::voice::voice_start,
            commands::voice::voice_stop,
            commands::voice::voice_cancel,
        ])
        .build(tauri::generate_context!())
        .expect("Tauri-Laufzeit konnte nicht starten")
        .run(
            |app: &tauri::AppHandle, event: tauri::RunEvent| match event {
                // Der Neuaufbau zerstört das einzige Fenster; das darf die App nicht beenden.
                tauri::RunEvent::ExitRequested {
                    code: None, api, ..
                } if recovery::is_rebuilding(app) => {
                    api.prevent_exit();
                }
                tauri::RunEvent::Exit => {
                    diagnostics::log("start", "Verwalter beendet");
                    // Kein Shell-Prozess überlebt die App.
                    if let Some(terminals) = app.try_state::<TerminalService>() {
                        terminals.close_all();
                    }
                    if let Some(keep_awake) = app.try_state::<KeepAwake>() {
                        keep_awake.release();
                    }
                }
                _ => {}
            },
        );
}
