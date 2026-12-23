# Phase 2 — Gemeinsamer Rahmen der Übersetzer

Verschiebt aus `src-tauri/src/codex/`, was Gemini unverändert braucht, nach `src-tauri/src/translator/`. Codex verhält sich danach gleich.

## Kontext

- `codex/rpc.rs`, `codex/helper.rs`, `codex/instructions.rs`, `codex/mcp.rs`, `codex/input.rs`, `codex/session.rs` (`handle_line`, `handle_control`, `spawn_stdin_reader`, `write_thread_file`, `read_thread_file`, `scratchpad`), `codex/mod.rs`.
- [docs/conventions/rust.md](../../conventions/rust.md).
- Bleibt bei Codex, weil es an dessen Protokoll hängt: `items`, `approvals`, `policy`, `limits`, `rate_limits`, `tokens`, `patch`, `hook_registration`, `print`, `review_instructions`, `turn/…`-Aufrufe.

## Abnahmekriterien

1. `codex/` enthält keine Kopie eines Bausteins aus `translator/`.
2. `codex-instructions-probe` druckt für denselben Arbeitsordner vor und nach der Phase byte-gleichen Text (Vergleich mit `fc /b` oder Hash).
3. Eine Codex-Session über den Unterbefehl `codex` (Zeilen von Hand auf stdin: eine Nachricht, `get_context_usage`, `interrupt`) liefert dieselben Zeilentypen wie vorher. Ist das Codex-Kontingent leer, steht das im Report-Back.

## Checkliste

- [ ] `translator/rpc.rs`: `RpcClient::start(peer: &Peer, cwd, on_message)` mit `Peer { exe, args, name, sends_version, env }`. `name` ersetzt „Codex“ in Fehlersätzen und Thread-Namen; `sends_version` schreibt `"jsonrpc":"2.0"`. `notify` bekommt `params`. Neu: `send(method, params) -> u64` ohne Warten; die Antwort kommt als `Incoming::Response { id, result }` in die Hauptschleife. Nötig, weil `session/prompt` erst am Ende des Turns antwortet und die Hauptschleife solange Freigaben und Abbruch bearbeiten muss. `initialize` wandert zum jeweiligen Übersetzer.
- [ ] `translator/helper.rs`: der Wachhund aus `codex/helper.rs` mit `Peer` und einer Begrüßungsfunktion.
- [ ] `translator/control.rs`: `parse(line) -> Option<Line>` mit `Line::{ User(content), Control { id, control }, Answer { id, response } }` und `Control::{ Interrupt, SetMode, SetModel, SetEffort, ContextUsage, McpStatus, McpReconnect, McpAuthenticate, McpToggle, Unknown }`. Beide Hauptschleifen verzweigen darüber; Fehlersätze für unbekannte Werte bleiben im Wortlaut.
- [ ] `translator/instructions.rs`: Ausgabestil, Skill-Liste, Anweisungsdateien und Zusatz des Verwalters als einzelne Funktionen; `codex/instructions.rs` setzt sie mit `AGENTS.md`-Abschnitt, `QUESTION_TOOL_NOTE` und `TOOLS_NOTE` zusammen.
- [ ] `translator/mcp.rs`: Laden der Server, Aus-Listen, Zugang des Verwalters, Zustand je Server und die Antwort auf `/mcp`; die Schreibweise für `config.mcp_servers` bleibt bei Codex.
- [ ] `translator/input.rs`: Zerlegen der Nachricht und `/name`-Auflösung zu Text; das Format der Einträge liefert der jeweilige Übersetzer.
- [ ] `translator/files.rs`: Sitzungsdatei lesen und schreiben (Ordner je Agent), Scratchpad, Lese-Thread der Standardeingabe.
- [ ] `scripts/check.ps1`; Code-Map: Zeile „Übersetzer-Rahmen“, Glossar „Übersetzer“ um den gemeinsamen Teil ergänzen.

## Report-Back
