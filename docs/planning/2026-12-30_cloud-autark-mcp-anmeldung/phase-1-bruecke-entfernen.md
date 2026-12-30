# Phase 1 — Cloud nur noch über Autark

Komplexität: standard

## Kontext

Die Brücke ist ein Unterbefehl der App (`claude-cloud`), über den `claude.exe` mit einem Cloud-Anbieter spricht (ADR 107, `docs/archive/2026-12/2026-12-29_cloud-ueber-claude-code.md`). Sie übersetzt zwischen der Schnittstelle von Claude Code und der des Anbieters. Sie entfällt ersatzlos: Autark spricht den Anbieter selbst an. LM Studio über Claude Code (`claudeCodeLocal` ohne Cloud-Wahl) bleibt unverändert, ebenso `LocalProgram`, `Destination::Cloud`, `claude_environment()` und `CLOUD_TARGET_OPTION`, die Autark bzw. LM Studio brauchen.

Lesen: `src-tauri/src/agents/claude/local.rs`, `src-tauri/src/sessions/target.rs`, `src-tauri/src/commands/implementation.rs` (Ableitung von `operating_mode` bei gesetzter Cloud-Wahl), `src-tauri/src/db/migrations.rs`, `src-tauri/src/db/migrations/042_cloud_claude_code.sql`, `src/components/ModelPickerCloudPanel.tsx`, `src/components/ModelPicker.tsx` (`cloudAgentOf`), `docs/conventions/rust.md`, `docs/conventions/react.md`.

## Abnahmekriterien

1. `src-tauri/src/claude_cloud/` ist gelöscht; `lib.rs` und `main.rs` kennen es nicht mehr. Die Suche nach `claude_cloud|claude-cloud` findet in `src/` und `src-tauri/src/` nichts.
2. `LocalBackend::resolve` liefert für `ClaudeCodeLocal` mit Cloud-Wahl `LocalModelUnavailable("Cloud-Modelle laufen nur über Autark. Starte eine neue Session.")`.
3. `SessionTarget::resolve` lehnt eine Cloud-Wahl mit jeder anderen Betriebsart als `Standalone` mit „Cloud-Modelle laufen nur über Autark.“ ab; ohne Angabe gilt `Standalone`.
4. Stationen und Befehle leiten bei gesetzter Cloud-Wahl immer `standalone` ab.
5. Migration 043 stellt ungestartete Cloud-Ziele von `claudeCodeLocal` auf `standalone` um.
6. Im Cloud-Reiter gibt es keine Unterreiter „Claude Code | Autark“ mehr; `onPick` gibt immer `standalone` mit.

## Checkliste

- [x] `src-tauri/src/claude_cloud/{mod,server,request,reply}.rs` löschen, `pub mod claude_cloud;` in `lib.rs` und den Unterbefehl in `main.rs` entfernen.
- [x] `agents/claude/local.rs`: den Cloud-Zweig in `launcher()` entfernen; `resolve()` nimmt Cloud nur noch für `Standalone` (Fehlertext aus AK 2 für `ClaudeCodeLocal`, sonst „Cloud-Modelle laufen nur über Autark.“).
- [x] `sessions/target.rs` `resolve()`: AK 3.
- [x] `commands/implementation.rs` und die Treffer von `cloud` in `implementation/{model,start}.rs` prüfen: keine Stelle wählt `ClaudeCodeLocal` für ein Cloud-Ziel. Die Doku-Kommentare an `StationInput` (erzeugt `src/lib/bindings/StationInput.ts`) und die Werkzeug-Beschreibung von `implementation_create`/`set_phases`, die `claudeCodeLocal` für Cloud nennt, anpassen (Grep nach `claudeCodeLocal` in `src-tauri/src`).
- [x] Neue Datei `db/migrations/043_cloud_only_standalone.sql` und in `db/migrations.rs` nach 042 eintragen. Inhalt: `UPDATE implementation_stations SET operating_mode = 'standalone' WHERE operating_mode = 'claudeCodeLocal' AND cloud_provider_id IS NOT NULL AND session_id IS NULL;` und `UPDATE sessions SET operating_mode = 'standalone' WHERE operating_mode = 'claudeCodeLocal' AND cloud_provider_id IS NOT NULL AND has_agent_history = 0 AND target_locked = 0;` (Spaltennamen gegen `db/sessions.rs` prüfen). Die CHECK-Regel aus 042 bleibt: alte Sessions mit Verlauf behalten ihren Wert.
- [x] `ModelPickerCloudPanel.tsx`: `AGENT_TABS`, `AGENT_NOTES`, `pickedAgent`, `shownAgent` und die Prop `agent` entfernen; `ModelPicker.tsx`: `cloudAgentOf` entfernen. `LocalAgentMode` bleibt für den LM-Studio-Reiter.
- [x] `pnpm bindings`, `scripts/check.ps1` grün, `cargo check --release` (Release-only-Fehler).
- [x] `docs/decisions/108-cloud-nur-autark.md` schreiben (10 Zeilen: Kontext, Optionen, Entscheidung, Konsequenzen), ADR 107 als „ersetzt durch 108“ markieren.
- [x] `docs/code-map.md` (Zeile mit `claude_cloud`), `docs/conventions/rust.md` (Erwähnung von `claude_cloud`), `docs/glossary.md` falls die Brücke dort steht.
- [x] Commit, `scripts/phase-done.ps1 -PlanDir docs/planning/2026-12-30_cloud-autark-mcp-anmeldung -Phase 1`, Plan-Stand committen.

## Report-Back

Commit `785d6897`. Alle sechs Abnahmekriterien sind am Code abgeglichen. `scripts/check.ps1` (exit 0), `cargo check --release` und 85 vorhandene Tests (`cargo test --lib`) grün; Migration 043 gegen Testzeilen in einer Speicher-Datenbank mit Schema 042 geprüft (7 Fälle, 0 Abweichungen). Nicht in der laufenden App angesehen.

Über die Checkliste hinaus:

- Auch die übrigen Änderungen des Brücken-Commits `4ccc2f11` sind zurückgenommen, die nur ihr dienten: `tool_choice` in `standalone::llm::ChatRequest`, die freie Körpergrenze und Kopfzeilenliste in `mcp_access/http.rs`, die Prüfregel in `standalone/llm/cloud.rs`, Texte in Einstellungen, Glossar und Konventionen.
- `SessionTarget::for_successor()` und `StationView::plan()` setzen bei einer Cloud-Wahl `standalone`. Sonst hätten Folge-Sessions und Folgestationen einer alten Vorlage `claudeCodeLocal` geerbt und wären nicht gestartet.

Bekannt: In einer alten Session „Claude Code mit Cloud-Modell“ lässt sich im Menü noch „Cloud-Modell übernehmen“ klicken; es endet mit der Meldung, dass die Betriebsart fest ist.
