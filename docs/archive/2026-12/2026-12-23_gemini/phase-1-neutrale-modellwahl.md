# Phase 1 — Modellwahl neutral machen

Reiner Umbau ohne neue Funktion. Danach gibt es kein Feld mehr, das `codex_model` heißt, und eine weitere Übersetzer-Betriebsart braucht keine neue Spalte.

## Kontext

- README dieses Plans, Abschnitt „Kontrakt“.
- [ADR 079](../../../decisions/079-betriebsart-je-session.md): Abschnitte „Betriebsart an der Session“, „Stationen“, „Oberfläche“.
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

- [x] Migration: `ALTER TABLE sessions RENAME COLUMN codex_model TO agent_model`, ebenso `implementation_stations`; danach die Bereinigung aus AK 3 für `sessions`; Schlüssel in der Einstellungstabelle umbenennen (Tabellenname aus `db/settings.rs` lesen).
- [x] `OperatingMode` um `translator()`, `has_effort()`, `is_local()` ergänzen; `TranslatorAgent` daneben, vorerst nur mit `Codex`.
- [x] `SpawnOptions`, `PrintProgram` und `SessionState` auf `translator: Option<TranslatorTarget>` bzw. `agent_model` umstellen. Vergleiche auf `OperatingMode::Codex` einzeln einordnen: „läuft über Übersetzer“ → `translator().is_some()`; wirklich nur Codex (Programm finden, Umgebungsvariablen, `CODEX_COMMANDS`, Familie der Stufe) bleibt.
- [x] `set_agent(session_id, operating_mode, agent_model)` in der Registry: prüft bei abweichender Betriebsart wie `set_operating_mode`, setzt beide Felder in einem `update`, schickt bei laufendem Übersetzer derselben Betriebsart `set_model`. `set_operating_mode` bleibt für Claude und die lokalen Betriebsarten und leert `agent_model`.
- [x] Einstellung: `SettingsChange::DefaultAgent` schreibt beide Schlüssel in einer Transaktion; `DefaultOperatingMode` leert `default_agent_model`. Der heutige Ablauf „erst Modell, dann Betriebsart“ in `DefaultModelRow.tsx` entfällt für Übersetzer-Betriebsarten.
- [x] `CodexModel(s)` → `AgentModel(s)`, nach `src-tauri/src/agents/models.rs` verschoben; `codex/models.rs` füllt sie weiter. Command `agent_models`.
- [x] Oberfläche: `src/features/codex/` → `src/features/agentmodels/` mit `agentModels.ts` und `useAgentModels(mode, enabled)`; `ModelPicker` zeichnet den Reiter einer Übersetzer-Betriebsart über eine gemeinsame Funktion statt `renderCodexRows`.
- [x] `stationState.ts` und `implementation/start.rs`: Erben nur bei gleicher Betriebsart (AK 4).
- [x] `pnpm bindings`, `scripts/check.ps1`; `implementation-probe` und `retro-probe` an der Datenbank-Kopie laufen lassen.
- [x] ADR 103 anlegen (Kontext, Optionen „drittes Feld“ gegen „neutrales Feld“, Entscheidung, Folgen); Nachtrag mit Verweis in ADR 031 und 079; Code-Map und Glossar.

## Report-Back

**Ergebnis:** `agent_model` ersetzt `codex_model` in Datenbank, Core und Oberfläche; Betriebsart und Modell einer Übersetzer-Betriebsart werden zusammen gesetzt. Migration 037, [ADR 103](../../../decisions/103-neutrales-agenten-modell.md).

**Abnahmekriterien**

1. Grep: `codex_model` steht nur noch in den Migrationen 011, 025 und 037 und im Dateinamen von Migration 011 in `migrations.rs`; `codexModel` nirgends.
2. Migration an einer Kopie der echten Datenbank (Schema 34 → 37), jede Zeile einzeln verglichen, keine falsch, keine fehlend:

| Tabelle | Betriebsart | Zeilen | mit Modell vorher | mit Modell nachher |
|---|---|---|---|---|
| `sessions` | codex | 112 | 112 | 112 (gleicher Wert) |
| `sessions` | claude | 697 | 120 | 0 |
| `implementation_stations` | codex | 36 | 36 | 36 (gleicher Wert) |
| `implementation_stations` | claude | 24 | 6 | 0 |
| `implementation_stations` | ohne | 394 | 0 | 0 |

   Im echten Bestand gibt es kein `default_codex_model` und keine lokale Betriebsart mit Codex-Modell. Beides ist an einer zweiten Kopie mit eingesetzten Werten belegt: Der Schlüssel heißt danach `default_agent_model` mit demselben Wert, lokale Zeilen sind geleert.
3. Wie die Tabelle; der Wert einer Station ohne Betriebsart blieb in der zweiten Kopie stehen.
4. Core `planned_agent_model` (`implementation/start.rs`), Vorschau `inheritedAgentModel` (`stationState.ts`): gleiche Reihenfolge, durch Lesen verglichen.
5. 85 Tests grün (`cargo test --lib`), Prüfkette Exit 0, `cargo check --release` ohne Fehler. `implementation-probe` (`show`, `report`) und `retro-probe` (Liste und eine Codex-Session) liefen an der Kopie mit Exit 0.

**Abweichungen vom Plan**

- Die Migration leert `agent_model` auch bei Stationen mit einer anderen Betriebsart (AK 3 verlangt es, die Checkliste nannte nur `sessions`).
- Hilfsläufe über den Übersetzer nehmen das Modell aus den Einstellungen nur noch, wenn es dort für dieselbe Betriebsart gilt; vorher galt es immer. Folgt aus dem Kontrakt.
- Wer vor dem ersten Start von Codex auf Claude und zurück stellt, bekommt das Standardmodell statt der alten Wahl (Kontrakt: der Wechsel leert das Feld).
- Gemeinsamer Start der Übersetzer liegt schon in `agents/translator.rs` (`TranslatorTarget`, `find_exe`, `leading_args`, `has_history`).

**Laufzeit ungeprüft:** Modellmenü, Standardmodell in den Einstellungen, Stationsstart mit geerbtem Codex-Modell und Modellwechsel in einer laufenden Codex-Session sind nicht in der App gelaufen.
