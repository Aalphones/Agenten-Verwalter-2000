# Modellwahl je Session

Heute gilt die Betriebsart (Claude, Claude Code + LM Studio, Autark, Codex) für die ganze App und wird in den Einstellungen umgeschaltet. Künftig wählt jede Session — einzelne Session wie Station einer Umsetzung — ihre Betriebsart und ihr Modell selbst, in einem Modellmenü mit den Reitern Claude, Codex und Lokal. Alle Agenten bekommen dasselbe Anweisungspaket, dieselben Skills, dieselben MCP-Server und, soweit Codex es zulässt, dieselben Hooks. Grundlage: Analyse vom 30.11.2026 (Artefakt „Modellwahl je Session — Analyse und Vorschlag“), Entwurf [artifacts/entwurf-modellwahl.html](artifacts/entwurf-modellwahl.html), Probe gegen `codex app-server` (siehe Konfidenz).

## Overview

| Phase | Thema | Rating | Status |
|---|---|---|---|
| 1 | Betriebsart je Session im Core ([phase-1-core-betriebsart.md](phase-1-core-betriebsart.md)) | heikel | complete |
| 2 | Hilfsaufrufe, Kontingent, Verfügbarkeit im Core ([phase-2-hilfsaufrufe-kontingent.md](phase-2-hilfsaufrufe-kontingent.md)) | standard | complete |
| 3 | Anweisungspaket für Codex ([phase-3-codex-anweisungen.md](phase-3-codex-anweisungen.md)) | heikel | complete |
| 4 | MCP-Server für Codex ([phase-4-codex-mcp.md](phase-4-codex-mcp.md)) | heikel | complete |
| 5 | Hooks für Codex, Probe zuerst ([phase-5-codex-hooks.md](phase-5-codex-hooks.md)) | heikel | complete |
| 6 | Stationen mit Betriebsart ([phase-6-stationen.md](phase-6-stationen.md)) | standard | complete |
| 6b | Codex-Stationen nach dem Kontingent-Limit automatisch weiter ([phase-6b-codex-limit-weiter.md](phase-6b-codex-limit-weiter.md)) | standard | complete |
| 7 | Oberfläche: Modellmenü, Eingabeleiste, Neues Vorhaben ([phase-7-oberflaeche-menue.md](phase-7-oberflaeche-menue.md)) | standard | complete |
| 8 | Oberfläche: Station, Einstellungen, Kontingent ([phase-8-oberflaeche-station-einstellungen-kontingent.md](phase-8-oberflaeche-station-einstellungen-kontingent.md)) | standard | complete |
| 9 | Globale Betriebsart entfernen, Doku ([phase-9-alte-form-entfernen.md](phase-9-alte-form-entfernen.md)) | mechanisch | complete |
| 10 | Master-Ordner: Codex-Kopien entfernen, Planungs-Skill ([phase-10-master-ordner.md](phase-10-master-ordner.md)) | mechanisch | complete |

Schnitt nach „neue Form neben der alten, Nutzer umziehen, alte Form entfernen“: Phase 1 führt die Betriebsart der Session neben der Einstellung ein, Phasen 2 bis 8 ziehen alle Nutzer um, Phase 9 entfernt die globale Einstellung. Nach jeder Phase läuft die App.

## Entscheidungen des Benutzers (30.11.2026)

- Kein Umschalten der Betriebsart mehr in den Einstellungen; Betriebsart und Modell wählt jede Session, einzelne Session und Station gleichermaßen.
- Modellmenü mit Reitern Claude, Codex, Lokal; im Reiter Lokal ein Umschalter „Claude Code + LM Studio | Autark“, darunter die Modelle einmal (Entwurf Variante A, freigegeben).
- Der Reiter Codex erscheint nur, wenn Codex eingerichtet und nutzbar ist; der Reiter Lokal nur, wenn LM Studio tatsächlich läuft. Fehlt beides, sieht das Menü aus und arbeitet wie heute (keine Reiter).
- Die Betriebsart lässt sich nur vor dem Start ändern; danach nur das Modell innerhalb derselben Betriebsart.
- Der Plan schlägt Betriebsart und Modell je Station vor; der Benutzer korrigiert auf der Karte vor dem Start.
- Kontingent: die Schnellansicht unten zeigt nur Claude; geöffnet zeigt es Claude und Codex (Codex nur, wenn eingerichtet).
- Der Verwalter baut das Anweisungspaket für Codex selbst aus derselben Quelle wie für Claude. Die Kopierlösung für Codex in `setup.cmd` wird entfernt und die Ordner bereinigt — als letzte Phase, vollständig.
- „Nach Kontingent-Limit automatisch weiter“ gilt auch für Codex-Stationen (eigene Phase 6b).
- Bei Codex' `rateLimitExceeded` (kurze Drosselung) gibt es keine Reset-Zeit: neuer Versuch nach 15 min; nur `usageLimitExceeded` wartet bis zum Zurücksetzen (01.12.2026, Phase 6b).
- Plan freigegeben am 30.11.2026.
- Die vorgemerkte, nie committete Datei `docs/planning/developer-vault-konzept.md` wurde auf Wunsch des Benutzers aus dem Index entfernt (30.11.2026, vor diesem Plan).

## Von mir gesetzt

- **Begriff bleibt „Betriebsart“** (Glossar), Werte `claude`, `claudeCodeLocal`, `standalone`, `codex` wie heute (`OperatingMode`). Der Reiter Lokal fasst `claudeCodeLocal` und `standalone` zusammen.
- **„Vor dem Start“ heißt: die Session hat noch keinen Agenten-Verlauf** (`SessionState.has_agent_history == false`). Grund: genau dann geht beim Wechsel kein Verlauf verloren; Claude, Codex und Autark führen getrennte Verläufe (ADR 017, 031). Seit Phase 7 lehnt der Core den Wechsel auch ab, solange der Agent arbeitet: `has_agent_history` wird erst mit seiner Bereit-Meldung wahr.
- **Bestehende Sessions bekommen in Migration 025 die bisherige globale Betriebsart und das globale lokale Modell.** Grund: nichts ändert sich für laufende Arbeit.
- **Weitere Sessions eines Vorhabens und Stationen ohne Plan-Wert erben Betriebsart und Modelle der Session mit der höchsten Nummer**, wie heute Modell und Codex-Modell (`create_fresh_in_project`).
- **„Codex nutzbar“ heißt: `codex.exe` gefunden und ein ChatGPT-Konto angemeldet** (`account/read` liefert ein Konto). Geprüft beim App-Start im Hintergrund und nach jeder Änderung am Codex-Konto; Ergebnis im Zwischenspeicher.
- **„LM Studio läuft“ heißt: `GET /api/v0/models` antwortet mit Status 200 und lesbarer Liste** (`lmstudio::list` ohne Fehler). Geprüft, wenn ein Modellmenü öffnet, höchstens alle 30 s; ein geladenes Modell ist keine Voraussetzung für den Reiter, nur für die Wahl.
- **Fehlt die Betriebsart, die eine Session oder Station gewählt hat** (Codex abgemeldet, LM Studio aus): das Menü zeigt einen Hinweis über der Liste, der Chip der Station ist gelb, die Station startet erst nach einem Wechsel; eine gestartete Session meldet beim Senden den Fehlersatz wie heute.
- **Hilfsaufrufe** (TL;DR, Retro, Commit-Vorschlag, Haiku-Ordnung des Review-Berichts) laufen in der Betriebsart der Session, um die es geht; wo nur ein Vorhaben bekannt ist, in der Betriebsart seiner zuletzt aktiven Session. Nebenfragen bleiben wie heute nur für Claude und Claude Code + LM Studio.
- **Freigaben für MCP-Aufrufe unter Codex:** Werkzeuge des Verwalters ohne Rückfrage (wie die Regel `mcp__verwalter__*` bei Claude); andere Server im Modus Auto ohne Rückfrage, sonst als Rückfrage-Karte wie ein Befehl.
- **Einstellungen:** Die Zeilen „Betriebsart“ und „Lokales Modell“ entfallen. „Standardmodell“ bekommt das Modellmenü und gilt samt Betriebsart für neue Vorhaben. Die Schlüssel in der Tabelle `settings` bleiben (`operating_mode`, `local_model`, `default_codex_model`), nur die Felder in Rust heißen in Phase 9 `default_operating_mode` und `default_local_model`.
- **Konto-Anmeldung und Claude-Update** sind künftig in jeder Lage erlaubt (die Sperre in „Autark“ entfällt mit der globalen Betriebsart).
- **Hooks unter Codex:** nur, wenn die Probe in Phase 5 zeigt, dass Codex einen `preToolUse`-Hook für Shell-Befehle auslöst und blockieren kann; dann über einen Adapter, der die Eingabe von Codex in das Format der Claude-Hooks übersetzt. Sonst dokumentiert ADR 079 die Lücke.
- **Planungs-Skill:** `operating_mode` je Station setzt der Planer nur, wenn der Benutzer die Betriebsart für die Phase in der Planung genannt hat; sonst bleibt das Feld weg und die Station erbt.
- **ADR 079** (077 ist im geparkten Mermaid-Plan reserviert, 078 vergeben), **Migration 025**.

## Kontrakt

### Datenbank (Migration `025_session_operating_mode.sql`)

```sql
ALTER TABLE sessions ADD COLUMN operating_mode TEXT NOT NULL DEFAULT 'claude';
ALTER TABLE sessions ADD COLUMN local_model TEXT;
UPDATE sessions SET operating_mode = COALESCE((SELECT value FROM settings WHERE key = 'operating_mode'), 'claude');
UPDATE sessions SET local_model = (SELECT value FROM settings WHERE key = 'local_model');
ALTER TABLE implementation_stations ADD COLUMN operating_mode TEXT;
ALTER TABLE implementation_stations ADD COLUMN codex_model TEXT;
ALTER TABLE implementation_stations ADD COLUMN local_model TEXT;
```

Werte wie `enum_to_text` sie schreibt (`claude`, `claudeCodeLocal`, `standalone`, `codex`); die Einstellung `operating_mode` steht in genau diesem Format in `settings`. Station: `operating_mode` `NULL` = erbt; Modell je Betriebsart in `model` (Claude), `codex_model`, `local_model`.

### Session (Core)

| Stelle | Neu |
|---|---|
| `SessionState`, `SessionRow`, `SessionSummary` | `operating_mode: OperatingMode`, `local_model: Option<String>`; `SessionSummary` zusätzlich `has_agent_history: bool` |
| `SessionRegistry::agent_backend_for(&Session) -> Result<(OperatingMode, Option<LocalBackend>), CommandError>` | ersetzt `agent_backend()`; liest Betriebsart und lokales Modell unter kurzer Session-Sperre, fragt LM Studio danach ohne Sperre |
| `local::resolve(mode: OperatingMode, local_model: Option<&str>)` | ersetzt `resolve(&Settings)` |
| `NewSession` | zusätzlich `operating_mode: OperatingMode`, `local_model: Option<String>` |
| Command `session_set_operating_mode(session_id, operating_mode)` | Fehler `CommandError::Internal("Die Betriebsart lässt sich nach dem Start nicht mehr ändern.")`, wenn `has_agent_history` oder der Agent arbeitet (`!is_resting()`, seit Phase 7) |
| Command `session_set_local_model(session_id, local_model)` | speichert; der nächste Start nutzt es (Neustart beim Senden über den vorhandenen Vergleich `process_backend`) |

### Verfügbarkeit (Core, Phase 2)

`src-tauri/src/agents/availability.rs`: `AgentAvailability { codex: bool, local: bool }` (TS-Binding), `AvailabilityService` im Tauri-Zustand. Command `agents_availability(refresh: bool) -> AgentAvailability` in `src-tauri/src/commands/availability.rs`; Ereignis `availability://changed`. Wrapper `src/lib/availability.ts`, Hooks in `src/features/sessions/useAgentAvailability.ts` (Phase 7): `useAgentAvailability(currentMode)` fragt beim Einhängen eines Menüs mit `refresh: true`, `useAvailabilityPrimer()` hält den Stand ab dem App-Start bereit.

### Kontingent (Phase 2)

`UsageOverview { claude: UsageStatus, codex: Option<UsageStatus> }` (`codex` = `None`, wenn Codex nicht nutzbar). `usage_load() -> UsageOverview`; `usage_refresh(force: bool, provider: UsageProvider)` mit `UsageProvider = claude | codex`. Wrapper in `src/lib/usage.ts`.

### Hilfsaufrufe (Phase 2)

`print_program(app, session_id: &str) -> Result<PrintProgram, CommandError>`; neue Hilfe `SessionRegistry::latest_session_id(project_id) -> Option<String>` (aktive Session mit der jüngsten letzten Aktivität).

### Station (Phase 6)

`StationInput` (Werkzeuge `implementation_create`, `implementation_set_phases`): neues Feld `operating_mode` (`"claude" | "codex" | "claudeCodeLocal" | "standalone"`, optional); `model` bleibt Text und wird je Betriebsart geprüft. `StationView`: `operating_mode: Option<OperatingMode>`, `codex_model: Option<String>`, `local_model: Option<String>`. Command `implementation_set_station_plan` bekommt dieselben drei Felder.

### Oberfläche (Phase 7)

`src/components/ModelPicker.tsx` (+ `ModelPicker.css`): ein Menü für alle vier Orte. Props: `place: 'session' | 'new' | 'station' | 'settings'`, `value: AgentChoice`, `lockedMode: OperatingMode | null`, `availability: AgentAvailability`, `onChange(choice: AgentChoice)`, `onClose`, `placement`, `align`, `note`, `leading?`, `warning?` (Cache-Warnung vor einem Modellwechsel). `AgentChoice = { operatingMode, model: ModelId, codexModel: string | null, localModel: string | null }` in `src/lib/agentChoice.ts` samt `choiceLabel(choice, codexModels)` („Claude · Sonnet 5.5“, „Codex · GPT-6-Luna“, „LM Studio · gemma-4-12b-qat“, „Autark · gemma-4-12b-qat“), `choiceOf(session)`, `lockedModeOf(session)` (fest bei Agenten-Verlauf oder arbeitendem Agenten) und den Fußnoten `NOTE_BEFORE_START`/`NOTE_AFTER_START`. `CodexModel` trägt zusätzlich `description: String`. Fertige Bausteine in `src/features/sessions/`: `LiveModelPicker` (`ModelPicker` ohne `availability`) und `SessionModelPicker` (`session`, `place: 'session' | 'station'`, `onChange`, `onClose`, `placement`, `align`, `leading?`); übertragen wird eine Wahl mit `applyAgentChoice(session, choice)` aus `src/lib/sessions.ts`.

## Finale Akzeptanzkriterien

1. Zwei Sessions eines Vorhabens laufen gleichzeitig in verschiedenen Betriebsarten (z. B. Claude und Codex); jede startet ihr eigenes Programm.
2. Eine Umsetzung mit einer Claude-Station und einer Codex-Station läuft durch: die Codex-Station meldet sich über `implementation_complete_station` fertig.
3. Codex-Sessions bekommen CLAUDE.md samt Einbindungen, Ausgabestil, Skill-Liste, AGENTS.md der Repositories und den Zusatz des Verwalters aus derselben Quelle wie der autarke Agent; ein `/skill`-Aufruf kommt als Text an.
4. Codex-Sessions haben die MCP-Server aus `~/.claude.json` und den `.mcp.json` der Repositories sowie den Zugang des Verwalters; `/mcp` zeigt sie.
5. Hooks: entweder greift ein Claude-`PreToolUse`-Hook für Shell-Befehle auch unter Codex, oder ADR 079 nennt die Lücke mit dem Probenergebnis.
6. Modellmenü nach Entwurf an vier Orten; Codex-Reiter nur, wenn Codex nutzbar; Lokal-Reiter nur, wenn LM Studio läuft; ohne beide keine Reiter.
7. Nach dem Start sind die übrigen Reiter gesperrt (Schloss, Tooltip); das Modell der eigenen Betriebsart bleibt wählbar.
8. Kontingent: Schnellansicht nur Claude; geöffnet Claude und, wenn nutzbar, Codex, jeweils mit eigenem Abo und eigenen Fenstern.
9. Die Einstellungen zeigen weder „Betriebsart“ noch „Lokales Modell“; „Standardmodell“ öffnet das Modellmenü.
10. Kein Lesezugriff auf eine globale Betriebsart mehr außer dem Standard für neue Vorhaben (Suche nach `operating_mode`/`operatingMode` belegt es).
11. Eine Codex-Station, deren Antwort am Codex-Kontingent endet, läuft nach dem Zurücksetzen von selbst weiter (ADR 063 gilt auch für Codex).
12. `setup.cmd` kopiert nichts mehr für Codex; Master-Ordner `codex\` und die Kopien unter `%USERPROFILE%\.codex` sind weg, Codex' eigene Dateien (`auth.json`, `config.toml`, `skills\.system`, Sitzungen) unberührt.
13. `pnpm check` grün; ADR 079, Code-Map, Glossar und `docs/knowledge/codex-app-server.md` nachgezogen.

## Konfidenz

- Belegt am 30.11.2026 gegen `codex-cli 0.169.0-alpha.11.1`: `thread/start` nimmt `config.mcp_servers` an; der Zugang des Verwalters (HTTP mit `Authorization`-Kopf) kam auf „ready“, `artifact_list` lief durch. Die Freigabe kommt als `mcpServer/elicitation/request` mit `_meta.codex_approval_kind = "mcp_tool_call"`; Antwort `{ "action": "accept", "content": {} }`. Mit `approvalPolicy: "never"` lehnt Codex den Aufruf ab. `thread/resume` hat ebenfalls ein Feld `config`. Werkzeug: [artifacts/codex-probe.cjs](artifacts/codex-probe.cjs).
- Belegt am 30.11.2026 (Phase 4): ein stdio-Server aus `~/.claude.json` kommt über `config.mcp_servers` auf „ready“ ([Report-Back](phase-4-codex-mcp.md#report-back)).
- Belegt am 30.11.2026 (Phase 3): 61 648 Bytes `developerInstructions` stehen byte-genau und vollständig im gespeicherten Verlauf des Threads; Codex kürzt in dieser Größe nicht. Beleg ist der Verlauf, nicht die vorgesehene Frage an das Modell ([Report-Back](phase-3-codex-anweisungen.md#report-back)).
- Belegt am 01.12.2026 (Phase 5): Ein über `thread/start.config` gesetzter `PreToolUse`-Hook feuert für Shell-Befehle, bekommt den Befehl und kann ihn sperren — erst nach bestätigtem Hash. Die Sperr-Probe lief mit dem Übersetzer selbst, nicht aus der App ([Report-Back](phase-5-codex-hooks.md#report-back)).

## Summary

Alle elf Phasen sind umgesetzt (Abschluss am 02.12.2026). Jede Session und jede Station wählt ihre Betriebsart (Claude, Claude Code + LM Studio, Autark, Codex) und ihr Modell selbst; die globale Betriebsart ist bis auf den Standard für neue Vorhaben entfernt. Codex bekommt dasselbe Anweisungspaket, dieselben Skills und MCP-Server und, für Shell-Befehle, dieselben `PreToolUse`-Hooks (per Übersetzer); Codex-Stationen laufen nach dem Kontingent-Limit von selbst weiter. Das Modellmenü (Reiter Claude, Codex, Lokal) steht an vier Orten, das Kontingent zeigt Claude und Codex getrennt. Der Master-Ordner liefert nichts mehr für Codex; die Kopien dort und unter `%USERPROFILE%\.codex` sind auf diesem Rechner gelöscht, der Planungs-Skill kennt `operating_mode` je Station. Belegt nur per Prüfkette, Proben gegen `codex app-server` und Prüfseiten; nichts davon ist in der laufenden App gelaufen.

## Files touched

- Core (`src-tauri/src/`): `sessions/` (Betriebsart und lokales Modell je Session), `db/` (Migration 025), `agents/` (`availability.rs`, Hilfsaufrufe je Session), `codex/` (Übersetzer: Anweisungen, MCP, Hooks, Limit-Stopp), `standalone/` (Anweisungspaket als gemeinsame Quelle, abgeschaltete MCP-Server), `implementation/` (Stationen mit Betriebsart), `skills/`, `usage/`, `settings/`, `commands/`.
- Oberfläche (`src/`): `components/ModelPicker*.tsx` und `ModelMenu*.tsx`, `lib/agentChoice.ts`, `lib/availability.ts`, `features/sessions/`, `features/settings/`, `features/implementation/`, `features/usage/`, `features/chat/`, `features/promptcache/`; Bindings in `src/lib/bindings/`.
- Doku: ADR 079, Code-Map, Glossar, `docs/knowledge/codex-app-server.md`.
- Außerhalb des Repositorys (Phase 10): `setup.cmd`, `SETUP.md`, `memory/reference_claude_config_sync.md`, `skills/mode-planning/` und `skill-evolution-log.md` im Master-Ordner; Master-Ordner `codex\` und Kopien unter `%USERPROFILE%\.codex` gelöscht ([Report-Back](phase-10-master-ordner.md#report-back)).

## Commits

`aaf5c39` (Plan), `78c7bcf` (1), `599d856` (2), `141c4e3` (3), `af1f6cb`, `2df6354` (4), `8ceead1` (5), `ae6d44e` (6), `fbc06a9` (6b), `fcdf5a3` (7), `7ba4fd8` (8), `c5f1a2f`, `fa19ffe` (9). Phase 10 hat keinen Code-Commit; ihre Änderungen im Master-Ordner stehen dort als `config: …`-Commits, im Repository nur diese Dokumente.

## Deviations from plan

- Phase 10 lief, bevor die Phasen 3 und 4 im Release waren (installiert ist v0.79.0). Bis zum nächsten Release hat Codex in der installierten App deshalb keine Anweisungen und Skills; der Benutzer hat das ausdrücklich so entschieden.
- `~/.codex/knowledge` war ein Ordner mit zwölf Junctions, nicht selbst eine Junction; `~/.codex/sync` zeigte auf einen nicht vorhandenen Ordner (Details im Report-Back der Phase 10).
- Weitere Abweichungen je Phase stehen in deren Report-Back.

## Follow-ups

- Andere Rechner (z. B. Arbeitslaptop) behalten ihre alten Codex-Kopien unter `~/.codex` (`AGENTS.md`, Skill-Ordner, `knowledge`, `sync`), bis dort jemand dieselben Löschschritte ausführt; Junctions nur mit `cmd /c rmdir`. [ADR 079](../../../decisions/079-betriebsart-je-session.md) nennt dazu den Satz „solange die Kopien aus `setup.cmd` dort liegen“, der für diese Rechner weiter gilt.
- Der Planungs-Skill setzt `operating_mode` je Station erst, wenn das Schema von `implementation_create` das Feld kennt; in der installierten App v0.79.0 kennt es das nicht (erst mit dem Release dieses Plans).

- „Überall wieder ein“ räumt in anderen Vorhaben nur `disabledMcpServers`, nicht die eigene Liste des autarken Agenten: ein dort bei laufendem Agenten abgeschalteter Server bleibt für Autark und Codex aus, bis er in diesem Vorhaben ohne laufenden Agenten eingeschaltet wird (`update_disabled_everywhere`, nur am Code belegt).
- `/mcp` zeigt unter Codex bei verbundenen Servern „0 Werkzeuge“; `mcpServerStatus/list` könnte die Namen liefern (Phase 4).
- Ein von einem Hook gesperrter Befehl erscheint unter Codex nicht als Zeile im Chat, nur das Modell nennt die Sperre; `hook/completed` mit `blocked` trägt den Grund (Phase 5).
- Dateiänderungen über `apply_patch` und MCP-Aufrufe laufen unter Codex ohne Hook; `guard-skill-edit.sh` und `guard-project-skill.sh` wirken dort nicht (Phase 5, [ADR 079](../../../decisions/079-betriebsart-je-session.md#hooks-unter-codex)).
- Mit den fünf Benutzer-Hooks dauert jeder Shell-Befehl unter Codex rund 1,1 s länger (Phase 5).
- Beim Fortsetzen eines Threads meldet der Übersetzer `thread/goal/cleared` auf stderr als noch nicht übersetzt (Nebenbefund Phase 5).
- Der Limit-Stopp unter Codex ist an keinem echten Limit gelaufen; bei einer Drosselung sprechen Verlauf, Hinweis-Leiste und Weiter-Nachricht trotzdem vom „Kontingent“ (Phase 6b, [ADR 079](../../../decisions/079-betriebsart-je-session.md#weiter-nach-dem-kontingent-limit-unter-codex)).
- `report_note` ohne `at` sucht den letzten Edit nur in Write-/Edit-Zeilen (`report/anchor.rs`, `last_edit_anchor`); Codex ändert Dateien meist über Shell-Befehle. Ob die Berichts-Anleitung für Codex-Stationen `at` verlangen muss, ist an keiner echten Codex-Station geprüft ([ADR 079](../../../decisions/079-betriebsart-je-session.md#mcp-unter-codex); offen aus Phase 4, in Phase 6 nicht prüfbar).
