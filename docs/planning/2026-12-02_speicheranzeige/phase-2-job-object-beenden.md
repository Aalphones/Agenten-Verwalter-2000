# Phase 2 — Job Object, Agent beenden, Waise beenden, Ruhefrist ab Gelb

Rating: heikel (Prozess-Lebenszyklus, Wettlauf zwischen Start und Job-Zuordnung, Abschuss fremder PIDs). Ergebnis: Agenten sterben mit dem Verwalter, lassen sich samt Hilfsprozessen beenden, und ab 85 % Speicher gilt die halbe Ruhefrist.

## Kontext (vorher lesen)

- `README.md` dieses Plans: „Von mir gesetzt“ (Job Object je Kind, Agent beenden, Waise beenden, Ruhefrist) und „Kontrakt“ (`session_retire_agent`, `memory_kill_orphan`).
- Verstanden und unverändert in der Absicht (Chesterton): `retire_idle_process` (`registry.rs` ~4697) erhöht `generation`, damit das folgende `Exited` nicht als Absturz gilt, gibt den Prozess an `outbox.retire`, vergisst MCP, unterbricht Hintergrund-Aufgaben und löscht `idle_since`. `retire_process` (~4710) schließt stdin und schießt nach `KILL_GRACE` nur die Wurzel ab (`ClaudeProcess::kill`, `process.rs` ~132) — Kinder überleben das heute; genau daraus entstehen Waisen.
- Reaper: `reap_idle` (~2369) und `start_reaper` (~2407) in `registry.rs`; Frist aus `VERWALTER_IDLE_SECONDS`, Standard `DEFAULT_IDLE_SECONDS = 1800`, Takt `IDLE_CHECK_INTERVAL = 15 s`.
- Baum-Abschuss vorhanden: `standalone/tasks.rs` `kill_process_tree(pid)` (~300, `taskkill /PID … /T /F`).
- Updater, der das Ende des Verwalters überleben muss: `src-tauri/src/app_update/swap.rs` (~82/95) — darf **nie** in den Job.
- Prozessstarts: Claude `agents/claude/process.rs` (~96 `spawn`), Codex `codex/rpc.rs` (~58).
- Phase 1: `MemoryService::level()`, `memory::processes` (Waisen mit `started_at`).

## AK dieser Phase

1. `memory::job` (Windows): ein Job Object je App-Lauf, erzeugt beim ersten Gebrauch (`CreateJobObjectW`, `SetInformationJobObject` mit `JOBOBJECT_EXTENDED_LIMIT_INFORMATION.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`), das Handle lebt bis zum Prozessende (nie schließen). Funktion `adopt(child: &std::process::Child)` → `AssignProcessToJobObject` über `child.as_raw_handle()`; ein Fehler wird ins Session-Log geschrieben, der Start läuft weiter.
2. `adopt` wird direkt nach `spawn` in `process.rs` und `rpc.rs` aufgerufen, sonst nirgends. Updater, Terminal (`terminal/mod.rs`), kurzlebige Hilfsaufrufe und autarke Werkzeuge bleiben außerhalb.
3. Neuer Weg „Agent beenden“: `SessionRegistry::retire_agent(app, session_id)` ruft unter `update` dieselbe Folge wie `retire_idle_process`; vorher, wenn eine Antwort läuft, deren Abbruch wie `session_cancel`. Danach `retire_process` mit Baum-Abschuss: `retire_process` merkt sich die PID und ruft nach `KILL_GRACE` `kill_process_tree(pid)` statt nur `killer.kill()` — das gilt damit auch für Ruhefrist und alle anderen Aufrufer (gewollt: dort entstehen sonst dieselben Waisen). `kill_process_tree` wandert dafür von `standalone/tasks.rs` nach `processes/mod.rs`; `standalone` importiert es von dort.
4. Befehl `session_retire_agent(session_id)` in `commands/sessions.rs`; Fehlersatz „Kein laufender Agent“, wenn die Session keinen Prozess hat.
5. Befehl `memory_kill_orphan(pid, started_at)` in `commands/memory.rs`: frischer Schnappschuss, Abschuss nur wenn die PID existiert, `started_at` auf die Millisekunde passt und die Waisen-Regel weiter gilt; sonst Fehlersatz „Prozess ist keine Waise mehr — Liste neu laden“. Abschuss über `kill_process_tree`.
6. Reaper: `start_reaper` übergibt Grundfrist; `reap_idle` rechnet bei jedem Durchlauf `effektiv = if app.state::<MemoryService>().level() >= Caution { grund / 2 } else { grund }`. `MemorySnapshot.idle_minutes` zeigt die effektive Frist.
7. ADR `docs/decisions/081-speicheranzeige-und-waisenschutz.md` (Kontext Absturz vom 2026-12-02, Optionen: Job um den eigenen Prozess / je Kind / nur Baum-Abschuss; Entscheidung je Kind plus Baum-Abschuss; Konsequenz Updater frei, kleines Wettlauf-Fenster).

## Checkliste

- [x] `src-tauri/src/memory/job.rs` mit `adopt` (Windows), leere Fassung für andere Systeme.
- [x] `agents/claude/process.rs`, `codex/rpc.rs`: `adopt` nach `spawn`.
- [x] `processes/mod.rs`: `kill_process_tree` (verschoben), `standalone/tasks.rs` und `standalone/tools/shell.rs` auf den neuen Ort.
- [x] `sessions/registry.rs`: `retire_process` mit Baum-Abschuss, `retire_agent`, effektive Ruhefrist in `reap_idle`.
- [x] `commands/sessions.rs` `session_retire_agent`, `commands/memory.rs` `memory_kill_orphan`, beide in `lib.rs`; Bindings und `src/lib/memory.ts`/`src/lib/sessions.ts` ergänzen.
- [ ] Nach dem Start einer Session im Process Explorer prüfen, dass die Kinder im Job liegen; Befund in `FINDINGS.md` (offen: nicht in der laufenden App geprüft).
- [x] ADR 081, `docs/decisions/README.md` bzw. Index ergänzen, falls vorhanden; `docs/glossary.md`: „Waise“.
- [x] `powershell -File scripts/check.ps1` ohne Fehler.
