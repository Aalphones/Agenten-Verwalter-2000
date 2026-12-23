//! Was die Übersetzer-Betriebsarten gemeinsam haben (ADR 103): der JSON-RPC-Weg zum Kindprozess,
//! die Zeilen des Verwalters, Anweisungen, MCP-Server, Nachrichten und Dateien der Session. Was am
//! Protokoll eines Agenten hängt, liegt in dessen Modul (`codex/`).
pub mod control;
pub mod files;
pub mod helper;
pub mod hooks;
pub mod input;
pub mod instructions;
pub mod limits;
pub mod mcp;
pub mod rpc;
