# Phase 1 — Speichermessung im Core

Rating: heikel (Win32-Aufrufe mit `unsafe`, Zuordnung von Prozessbäumen). Ergebnis: Modul `src-tauri/src/memory/` misst die Speicherzusage alle 5 s, liefert auf Abruf die Prozessliste (Sessions samt Hilfsprozessen, Waisen, Verwalter, fremde Programme) und meldet Änderungen per `memory://changed`.

## Kontext (vorher lesen)

- `README.md` dieses Plans: „Von mir gesetzt“ (Messgröße, Messtakt, Waisen-Regel, fremde Programme) und „Kontrakt“ (Typen, Befehle, Ereignis).
- Muster für einen Dienst mit Hintergrund-Thread und Ereignis: `src-tauri/src/usage/mod.rs` (`UsageService::new`, Thread über `thread::Builder` bei Zeile ~106, `app.emit(USAGE_CHANGED_EVENT, …)` bei ~200), registriert in `src-tauri/src/lib.rs` (`app.manage(UsageService::new())`, Befehle in `generate_handler!`), Befehle in `src-tauri/src/commands/usage.rs`.
- Typen über die Tauri-Grenze: `src-tauri/src/usage/model.rs` (Derive `Serialize, TS`, `rename_all = "camelCase"`), Liste der exportierten Typen in `src-tauri/examples/gen-bindings.rs`, Aufruf `pnpm bindings`.
- Prozesse der Sessions: `src-tauri/src/agents/claude/process.rs` (`ClaudeProcess`, Feld `pid` ~Zeile 85, Getter `pid()` ~136), gehalten in `SessionState.process` (`src-tauri/src/sessions/registry.rs`). `codex app-server` in `src-tauri/src/codex/rpc.rs` (~Zeile 44/58) hat **kein** PID-Feld.
- Plattform-Kapselung: `src-tauri/src/processes/mod.rs` (`hide_console`, `cfg(windows)`-Muster).
- `docs/conventions/rust.md`; Clippy verbietet `unwrap` (`[lints.clippy] unwrap_used = "deny"` in `Cargo.toml`).
- Vault: kein Fehlerklassen-Eintrag für Rust oder Windows vorhanden.

## AK dieser Phase

1. `Cargo.toml` bekommt unter `[target.'cfg(windows)'.dependencies]` `windows-sys` mit genau den Features `Win32_Foundation`, `Win32_System_ProcessStatus`, `Win32_System_Diagnostics_ToolHelp`, `Win32_System_Threading`, `Win32_System_Performance`, `Win32_System_JobObjects` (letzteres für Phase 2). Version: die aktuelle 0.59 oder neuer, die `cargo add` wählt.
2. `memory::system::snapshot()` liefert `MemorySnapshot` aus `GetPerformanceInfo` (`CommitTotal`, `CommitLimit`, `PhysicalTotal`, `PhysicalAvailable`, alle × `PageSize`) plus Auslagerung über PDH: `PdhOpenQueryW`, `PdhAddEnglishCounterW("\\Paging File(_Total)\\% Usage")`, zwei `PdhCollectQueryData` im Abstand des Messtakts, `PdhGetFormattedCounterValue(PDH_FMT_DOUBLE)`; belegt = Prozent × (`CommitLimit − PhysicalTotal`). Die PDH-Abfrage wird einmal geöffnet und im Dienst gehalten. Scheitert PDH, ist `swap_used_bytes = 0` und `swap_measured = false`.
3. `level`: `percent >= 92` → `Critical`, `>= 85` → `Caution`, sonst `Ok` — Konstanten `CAUTION_PERCENT = 85`, `CRITICAL_PERCENT = 92` in `memory/mod.rs`.
4. `memory::processes::list()` macht einen Toolhelp-Schnappschuss (`CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS)`, `Process32FirstW/NextW`) und liefert je Prozess PID, Eltern-PID, Programmname; Speicher je Prozess über `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` + `GetProcessMemoryInfo` mit `PROCESS_MEMORY_COUNTERS_EX.PrivateUsage`, Startzeit über `GetProcessTimes`. Prozesse ohne Zugriff zählen mit 0 Bytes und landen im Rest. Jedes geöffnete Handle wird geschlossen (eigener RAII-Wächter `OwnedHandle` mit `Drop` → `CloseHandle`).
5. Session-Bäume: Wurzeln sind die PIDs aller Sessions mit laufendem Prozess (`ClaudeProcess::pid()`, neu `CodexRpc::pid()` — Feld `pid: u32` aus `child.id()` beim Start ergänzen). Baum = Wurzel plus alle Nachfahren über Eltern-PID; Eltern-PID-Wiederverwendung abfangen: ein Kind zählt nur, wenn seine Startzeit nach der des Elternprozesses liegt. `helpers` = Zahl der Nachfahren.
6. Waisen nach der Regel in „Von mir gesetzt“; Befehlszeile für `node.exe` über `NtQueryInformationProcess` ist zu aufwendig — stattdessen zählt `node.exe` nur, wenn ein Kind oder Elternteil im selben Baum `claude.exe` heißt. Die Waise trägt `started_at` (für den Abgleich beim Beenden in Phase 2).
7. Verwalter-Fenster = eigener Prozess (`std::process::id()`) samt Nachfahren außer den Session-Bäumen (WebView2-Prozesse). Fremde Programme = alle übrigen nach Programmname gruppiert, größte 5. `rest_bytes = commit − Summe aller gemessenen Bytes`, nie negativ (`saturating_sub`).
8. `MemoryService` (in `memory/mod.rs`): Thread „memory-sampler“ misst alle 5 s den Snapshot, hält ihn in einem `Mutex<Option<MemorySnapshot>>` und eine `AtomicU8` mit der Stufe (für den Reaper in Phase 2, Getter `level()`); sendet `memory://changed` bei Änderung ≥ 1 Prozentpunkt oder Stufenwechsel. Auf Nicht-Windows liefert `snapshot()` `None`, der Thread startet nicht.
9. Befehle `memory_load` und `memory_details` in `src-tauri/src/commands/memory.rs`, registriert in `lib.rs`. `memory_details` braucht die Session-Wurzeln: Methode `SessionRegistry::agent_roots() -> Vec<(session_id, project_id, pid, busy, background)>` in `registry.rs` (busy = Antwort läuft, background = `has_running_background()`).
10. Messdauer von `memory_details` unter 100 ms bei 300 Prozessen (einmal mit `Instant` gemessen, Wert in `FINDINGS.md`).

## Checkliste

- [x] `windows-sys` in `Cargo.toml` (AK 1).
- [x] `src-tauri/src/memory/mod.rs` (Dienst, Konstanten, Ereignis), `model.rs` (Typen laut Kontrakt), `system.rs` (Snapshot, PDH), `processes.rs` (Schnappschuss, Bäume, Waisen, Gruppen) — alle Win32-Teile in `#[cfg(windows)]`, jede `unsafe`-Stelle mit `// SAFETY:`-Kommentar.
- [x] Prozesswurzel über `ClaudeProcess::pid()` in `sessions/registry.rs`: Codex läuft als Kind darunter, siehe `FINDINGS.md`.
- [x] `sessions/registry.rs`: `agent_roots()`.
- [x] `commands/memory.rs`, `commands/mod.rs`, `lib.rs` (`app.manage(MemoryService::start(app.handle().clone()))`, zwei Befehle).
- [x] `examples/gen-bindings.rs` um die neuen Typen, `pnpm bindings`; `src/lib/memory.ts` mit `loadMemory`, `loadMemoryDetails`, `onMemoryChanged` analog `src/lib/usage.ts`.
- [x] Wert „ausgelagert“ einmal gegen `Get-Counter '\Auslagerungsdatei(_Total)\Belegung (%)'` halten; Abstand Summe der Prozesse zu Zusage und Messdauer mit 300 Prozessen in `FINDINGS.md`.
- [x] `docs/code-map.md`: Zeile „Speicher“ (`src-tauri/src/memory/`).
- [x] `powershell -File scripts/check.ps1` ohne Fehler.
