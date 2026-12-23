# Phase 2 — Gemeinsamer Rahmen der Übersetzer

Verschiebt aus `src-tauri/src/codex/`, was Gemini unverändert braucht, nach `src-tauri/src/translator/`. Codex verhält sich danach gleich.

## Kontext

- `codex/rpc.rs`, `codex/helper.rs`, `codex/instructions.rs`, `codex/mcp.rs`, `codex/input.rs`, `codex/session.rs` (`handle_line`, `handle_control`, `spawn_stdin_reader`, `write_thread_file`, `read_thread_file`, `scratchpad`), `codex/mod.rs`.
- [docs/conventions/rust.md](../../../conventions/rust.md).
- Bleibt bei Codex, weil es an dessen Protokoll hängt: `items`, `approvals`, `policy`, `limits`, `rate_limits`, `tokens`, `patch`, `hook_registration`, `print`, `review_instructions`, `turn/…`-Aufrufe.

## Abnahmekriterien

1. `codex/` enthält keine Kopie eines Bausteins aus `translator/`.
2. `codex-instructions-probe` druckt für denselben Arbeitsordner vor und nach der Phase byte-gleichen Text (Vergleich mit `fc /b` oder Hash).
3. Eine Codex-Session über den Unterbefehl `codex` (Zeilen von Hand auf stdin: eine Nachricht, `get_context_usage`, `interrupt`) liefert dieselben Zeilentypen wie vorher. Ist das Codex-Kontingent leer, steht das im Report-Back.

## Checkliste

- [x] `translator/rpc.rs`: `RpcClient::start(peer: &Peer, cwd, on_message)` mit `Peer { exe, args, name, sends_version, env }`. `name` ersetzt „Codex“ in Fehlersätzen und Thread-Namen; `sends_version` schreibt `"jsonrpc":"2.0"`. `notify` bekommt `params`. Neu: `send(method, params) -> u64` ohne Warten; die Antwort kommt als `Incoming::Response { id, result }` in die Hauptschleife. Nötig, weil `session/prompt` erst am Ende des Turns antwortet und die Hauptschleife solange Freigaben und Abbruch bearbeiten muss. `initialize` wandert zum jeweiligen Übersetzer.
- [x] `translator/helper.rs`: der Wachhund aus `codex/helper.rs` mit `Peer` und einer Begrüßungsfunktion.
- [x] `translator/control.rs`: `parse(line) -> Option<Line>` mit `Line::{ User(content), Control { id, control }, Answer { id, response } }` und `Control::{ Interrupt, SetMode, SetModel, SetEffort, ContextUsage, McpStatus, McpReconnect, McpAuthenticate, McpToggle, Unknown }`. Beide Hauptschleifen verzweigen darüber; Fehlersätze für unbekannte Werte bleiben im Wortlaut.
- [x] `translator/instructions.rs`: Ausgabestil, Skill-Liste, Anweisungsdateien und Zusatz des Verwalters als einzelne Funktionen; `codex/instructions.rs` setzt sie mit `AGENTS.md`-Abschnitt, `QUESTION_TOOL_NOTE` und `TOOLS_NOTE` zusammen.
- [x] `translator/mcp.rs`: Laden der Server, Aus-Listen, Zugang des Verwalters, Zustand je Server und die Antwort auf `/mcp`; die Schreibweise für `config.mcp_servers` bleibt bei Codex.
- [x] `translator/input.rs`: Zerlegen der Nachricht und `/name`-Auflösung zu Text; das Format der Einträge liefert der jeweilige Übersetzer.
- [x] `translator/files.rs`: Sitzungsdatei lesen und schreiben (Ordner je Agent), Scratchpad, Lese-Thread der Standardeingabe.
- [x] `scripts/check.ps1`; Code-Map: Zeile „Übersetzer-Rahmen“, Glossar „Übersetzer“ um den gemeinsamen Teil ergänzen.

## Report-Back

Umgesetzt am 23.12.2026. `src-tauri/src/translator/` enthält `rpc`, `helper`, `control`, `instructions`, `mcp`, `input` und `files`; `codex/rpc.rs` ist dorthin verschoben, neu ist `codex/app_server.rs` (Peer und Begrüßung). Prüfkette `exit 0`, `cargo test --lib` 85 bestanden.

- **AK 1 (keine Kopie):** durch Lesen geprüft; die ausgelagerten Funktionen sind in `codex/` entfernt.
- **AK 2 (Anweisungspaket):** byte-gleich (SHA-256 `aa23c5ec…`), gemessen mit altem und neuem Code unmittelbar nacheinander (alter Code per `git stash`). Die vor dem ersten Edit gesicherte Ausgabe wich in einer Zeile ab: die globale `CLAUDE.md` hatte sich zwischenzeitlich geändert.
- **AK 3 (Codex-Session):** 🟡 Das Codex-Kontingent ist leer (`usage limit`). Vorher und nachher gleich: `init`, alle Antworten auf Steueranfragen samt Fehlersätzen, je Nachricht `rate_limit_event` und `result`. **Laufzeit ungeprüft:** Antworttext und Werkzeuge eines Turns, `get_context_usage` mit Token-Stand, `interrupt` eines laufenden Turns, `/name`-Auflösung, Bilder, Fortsetzen (`--resume`), Druckmodus, Konto und Modellliste über `helper`.
- **Abweichung:** `RpcClient::send` gibt `io::Result<u64>` statt `u64` zurück, damit ein Schreibfehler nicht verloren geht. Codex nutzt `send` nicht; der Weg `Incoming::Response` ist bis Phase 3 ungelaufen.
