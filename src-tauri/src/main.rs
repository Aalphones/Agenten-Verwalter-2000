// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Vor jedem Kindprozess: Startfehler zeigen kein Windows-Fenster (ADR 097).
    verwalter_lib::processes::suppress_error_dialogs();
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some(verwalter_lib::standalone::SUBCOMMAND) {
        std::process::exit(verwalter_lib::standalone::run(args[2..].to_vec()));
    }
    if args.get(1).map(String::as_str) == Some(verwalter_lib::claude_cloud::SUBCOMMAND) {
        std::process::exit(verwalter_lib::claude_cloud::run(args[2..].to_vec()));
    }
    if args.get(1).map(String::as_str) == Some(verwalter_lib::gemini::SUBCOMMAND) {
        std::process::exit(verwalter_lib::gemini::run(args[2..].to_vec()));
    }
    if args.get(1).map(String::as_str) == Some(verwalter_lib::gemini::hook_adapter::SUBCOMMAND) {
        std::process::exit(verwalter_lib::gemini::hook_adapter::run(args[2..].to_vec()));
    }
    if args.get(1).map(String::as_str) == Some(verwalter_lib::codex::SUBCOMMAND) {
        std::process::exit(verwalter_lib::codex::run(args[2..].to_vec()));
    }
    if args.get(1).map(String::as_str) == Some(verwalter_lib::codex::hook_adapter::SUBCOMMAND) {
        std::process::exit(verwalter_lib::codex::hook_adapter::run(args[2..].to_vec()));
    }
    verwalter_lib::run()
}
