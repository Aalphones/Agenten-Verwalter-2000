# Phase 1 — Modellwahl neutral machen

Reiner Umbau ohne neue Funktion. Danach gibt es kein Feld mehr, das `codex_model` heißt, und eine weitere Übersetzer-Betriebsart braucht keine neue Spalte.

## Kontext

- README dieses Plans, Abschnitt „Kontrakt“.
- [ADR 079](../../decisions/079-betriebsart-je-session.md): Abschnitte „Betriebsart an der Session“, „Stationen“, „Oberfläche“.
- Zweck des heutigen Felds: `codex_model` hält neben dem Claude-Modell die Codex-Kennung, damit ein Wechsel der Betriebsart die Wahl der anderen nicht überschreibt. Das Claude-Modell (`model`) und `local_model` bleiben deshalb eigene Felder.
- Core: `settings/model.rs`, `settings/mod.rs` (`KEY_DEFAULT_CODEX_MODEL`), `sessions/registry.rs` (`set_codex_model`, `set_operating_mode`, `create_project`, `start_process`), `sessions/registry/{mcp,retro,side}.rs`, `sessions/model.rs`, `agents/claude/{process,print}.rs`, `db/sessions.rs`, `db/implementations.rs`, `implementation/{mod,model,start,tools,tests}.rs`, `retro/model.rs`, `codex/models.rs`, `commands/{codex,sessions,projects,implementation}.rs`, `lib.rs`.
- Oberfläche: `src/lib/{agentChoice,sessions,projects,implementation,codex}.ts`, `src/components/ModelPicker.tsx`, `src/features/codex/`, `src/features/settings/DefaultModelRow.tsx`, `src/features/sessions/NewSession.tsx`, `src/features/chat/Composer.tsx`, `src/features/implementation/{StationCard,StationModelChip}.tsx`, `stationState.ts`, `implementationTexts.ts`, `src/features/sessions-overview/SessionCard.tsx`.
- Vault-Fehlerklassen: `sprachen/rust.md`, `frameworks/react.md`.

## Abnahmekriterien

1. Grep auf `codex_model` und `codexModel` findet unter `src/` und `src-tauri/` nur noch Migrationen.
2. Nach der Migration trägt jede Zeile in `sessions` und `implementation_stations`, die vorher ein `codex_model` hatte, denselben Wert in `agent_model`; `default_codex_model` steht als `default_agent_model`. Belegt an einer Datenbank-Kopie mit Zählung vorher und nachher.
3. Zeilen mit einem Codex-Modell, deren Betriebsart nicht `codex` ist, haben danach `agent_model = NULL`. Bei Stationen ohne eigene Betriebsart bleibt der Wert stehen, wenn einer da ist.
4. Eine Station erbt `agent_model` nur von einer Session derselben Betriebsart; das gilt im Core und in der Vorschau des Chips gleich.
5. Die vorhandenen Tests sind grün.

## Checkliste

- [ ] Migration: `ALTER TABLE sessions RENAME COLUMN codex_model TO agent_model`, ebenso `implementation_stations`; danach die Bereinigung aus AK 3 für `sessions`; Schlüssel in der Einstellungstabelle umbenennen (Tabellenname aus `db/settings.rs` lesen).
- [ ] `OperatingMode` um `translator()`, `has_effort()`, `is_local()` ergänzen; `TranslatorAgent` daneben, vorerst nur mit `Codex`.
- [ ] `SpawnOptions`, `PrintProgram` und `SessionState` auf `translator: Option<TranslatorTarget>` bzw. `agent_model` umstellen. Vergleiche auf `OperatingMode::Codex` einzeln einordnen: „läuft über Übersetzer“ → `translator().is_some()`; wirklich nur Codex (Programm finden, Umgebungsvariablen, `CODEX_COMMANDS`, Familie der Stufe) bleibt.
- [ ] `set_agent(session_id, operating_mode, agent_model)` in der Registry: prüft bei abweichender Betriebsart wie `set_operating_mode`, setzt beide Felder in einem `update`, schickt bei laufendem Übersetzer derselben Betriebsart `set_model`. `set_operating_mode` bleibt für Claude und die lokalen Betriebsarten und leert `agent_model`.
- [ ] Einstellung: `SettingsChange::DefaultAgent` schreibt beide Schlüssel in einer Transaktion; `DefaultOperatingMode` leert `default_agent_model`. Der heutige Ablauf „erst Modell, dann Betriebsart“ in `DefaultModelRow.tsx` entfällt für Übersetzer-Betriebsarten.
- [ ] `CodexModel(s)` → `AgentModel(s)`, nach `src-tauri/src/agents/models.rs` verschoben; `codex/models.rs` füllt sie weiter. Command `agent_models`.
- [ ] Oberfläche: `src/features/codex/` → `src/features/agentmodels/` mit `agentModels.ts` und `useAgentModels(mode, enabled)`; `ModelPicker` zeichnet den Reiter einer Übersetzer-Betriebsart über eine gemeinsame Funktion statt `renderCodexRows`.
- [ ] `stationState.ts` und `implementation/start.rs`: Erben nur bei gleicher Betriebsart (AK 4).
- [ ] `pnpm bindings`, `scripts/check.ps1`; `implementation-probe` und `retro-probe` an der Datenbank-Kopie laufen lassen.
- [ ] ADR 103 anlegen (Kontext, Optionen „drittes Feld“ gegen „neutrales Feld“, Entscheidung, Folgen); Nachtrag mit Verweis in ADR 031 und 079; Code-Map und Glossar.

## Report-Back
