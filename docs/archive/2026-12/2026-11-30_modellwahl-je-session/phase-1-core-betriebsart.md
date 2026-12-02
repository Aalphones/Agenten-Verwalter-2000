# Phase 1 — Betriebsart je Session im Core

## Kontext

Lesen: [README.md](README.md) (Kontrakt „Datenbank“ und „Session“), `docs/decisions/016-betriebsarten-und-lokales-modell.md`, `docs/decisions/031-codex.md` (Abschnitt „Modell je Session“), `docs/conventions/rust.md`. Code: `src-tauri/src/sessions/registry.rs` (`agent_backend`, `create_project`, `create_fresh_in_project`, `send`, `set_codex_model` als Muster für neue Setter, `start_process`, `build_session`/Laden aus der Datenbank, `summarize`, `row_of`), `src-tauri/src/sessions/model.rs` (`SessionSummary`, `NewSession`), `src-tauri/src/db/sessions.rs` (Spalte `codex_model` als Muster), `src-tauri/src/db/migrations.rs` und `migrations/024_retention.sql`, `src-tauri/src/agents/claude/local.rs` (`resolve`), `src-tauri/src/agents/claude/print.rs` (`print_program` ruft `local::resolve`), `src-tauri/src/sessions/registry/side.rs` (ruft `agent_backend`), `src-tauri/src/commands/sessions.rs` (`session_set_codex_model` als Muster), `src/lib/sessions.ts`, `src/features/sessions/NewSession.tsx`.

Fehlerklassen geprüft (Vault: `systeme/sqlite`, `werkzeuge/claude-code`, `protokolle/mcp`): für diese Phase keine einschlägig.

**Was heute passiert (verstanden):** `agent_backend()` liest bei jedem Start `settings.operating_mode` und fragt bei lokalen Betriebsarten LM Studio. `start_process` bekommt Betriebsart und Backend als Eingabe und merkt sich beides in `process_mode`/`process_backend`; `send` startet neu, wenn die gewünschte Betriebsart vom laufenden Prozess abweicht und der Agent ruht. Diese Mechanik bleibt; nur die Quelle wechselt von der Einstellung zur Session.

## Akzeptanzkriterien

- Migration 025 nach Kontrakt; nach dem Start steht `PRAGMA user_version` auf 25, bestehende Sessions tragen die bisherige globale Betriebsart und das globale lokale Modell.
- `SessionState`, `SessionRow`, `SessionSummary` tragen `operating_mode` und `local_model`; Speichern und Laden (auch Wiederherstellen aus dem Archiv) behalten beide.
- `fn agent_backend(&self)` gibt es nicht mehr; alle Aufrufer nutzen `agent_backend_for(&session)`.
- `create_project` nimmt Betriebsart und lokales Modell aus `NewSession` und prüft `find_codex` bzw. `find_claude` nach der gewählten Betriebsart.
- `create_fresh_in_project` übernimmt `operating_mode` und `local_model` der Session mit der höchsten Nummer.
- `session_set_operating_mode` ändert und speichert die Betriebsart einer Session ohne Agenten-Verlauf und meldet `session://changed`; mit Verlauf kommt genau der Fehlersatz aus dem Kontrakt.
- `session_set_local_model` speichert; beim nächsten Senden startet ein ruhender Agent neu, wenn sich das Backend unterscheidet.
- `NewSession.tsx` schickt `operatingMode` und `localModel` aus den Einstellungen mit (Oberfläche sonst unverändert).
- `pnpm bindings` gelaufen, `pnpm check` grün, ADR 079 geschrieben.

## Checkliste

- [x] `src-tauri/src/db/migrations/025_session_operating_mode.sql` mit dem SQL aus dem Kontrakt; Eintrag in der Liste in `migrations.rs`.
- [x] `src-tauri/src/db/sessions.rs`: Felder `operating_mode: OperatingMode` (gespeichert mit `enum_to_text`, gelesen mit `enum_from_text`, unbekannter Text → `OperatingMode::Claude`) und `local_model: Option<String>` in `SessionRow`, in `upsert` und in jedem `SELECT`, das eine `SessionRow` baut (Muster: `codex_model`).
- [x] `src-tauri/src/sessions/model.rs`: beide Felder in `SessionSummary` (Doc-Kommentar „Betriebsart dieser Session (ADR 079)“) und in `NewSession`; dazu `has_agent_history: bool` in `SessionSummary` (aus `SessionState.has_agent_history`, in `summarize` gesetzt) — die Oberfläche sperrt damit ab Phase 7 die übrigen Betriebsarten.
- [x] `src-tauri/src/sessions/registry.rs`: beide Felder in `SessionState` (Standard `OperatingMode::Claude`, `None`), in `summarize`, `row_of` und beim Laden (Stelle, an der heute `state.codex_model = row.codex_model.clone()` steht).
- [x] `agent_backend()` ersetzen durch `pub(crate) fn agent_backend_for(&self, session: &Session) -> Result<(OperatingMode, Option<LocalBackend>), CommandError>`: `let (mode, local_model) = { let state = session.lock(); (state.operating_mode, state.local_model.clone()) };` dann `Ok((mode, local::resolve(mode, local_model.as_deref())?))`. Kommentar wie bisher: nie unter einer Session- oder Vorhaben-Sperre aufrufen (die kurze Sperre oben ist vor dem LM-Studio-Aufruf wieder frei).
- [x] Aufrufer umstellen: `create_project` (Betriebsart aus `NewSession`; `local::resolve(operating_mode, local_model.as_deref())` direkt, weil es noch keine Session gibt), `send` (vor `update`, `self.agent_backend_for(&session)`), die dritte Stelle um Zeile 1643 (`agent_backend_for`), `registry/side.rs` (`agent_backend_for(&session)`; dafür die Session vorher holen — Verhalten sonst unverändert).
- [x] `src-tauri/src/agents/claude/local.rs`: `pub fn resolve(mode: OperatingMode, local_model: Option<&str>) -> Result<Option<LocalBackend>, CommandError>`; der Fehlertext ohne Modell lautet „Kein lokales Modell gewählt — wähle eins im Modellmenü unter „Lokal“.“ `print.rs` ruft bis Phase 2 `local::resolve(settings.operating_mode, settings.local_model.as_deref())`.
- [x] `create_fresh_in_project`: `operating_mode` und `local_model` der neuesten Session in das Tupel aufnehmen und setzen (wie `codex_model`).
- [x] Neue Methoden `set_operating_mode(app, session_id, mode)` und `set_local_model(app, session_id, model: Option<String>)` nach dem Muster `set_codex_model`: unter `update`, `outbox.summary_dirty = true`, Zeile speichern. `set_operating_mode` prüft zuerst `state.has_agent_history` und gibt dann `CommandError::Internal("Die Betriebsart lässt sich nach dem Start nicht mehr ändern.".to_owned())` zurück.
- [x] `src-tauri/src/commands/sessions.rs`: Commands `session_set_operating_mode` und `session_set_local_model`, registriert wie `session_set_codex_model`; Wrapper `setOperatingMode(sessionId, operatingMode)` und `setLocalModel(sessionId, localModel)` in `src/lib/sessions.ts`.
- [x] Anlegen eines Vorhabens: der Wrapper, den `NewSession.tsx` aufruft, schickt `operatingMode: settings.operatingMode` und `localModel: settings.localModel` mit.
- [x] `pnpm bindings`; jede Stelle im Frontend, die ein `SessionSummary` von Hand baut (Suche nach `codexModel:` in `src/`), bekommt `operatingMode: 'claude', localModel: null`.
- [x] `docs/decisions/079-betriebsart-je-session.md`: Kontext (Analyse 30.11.), Optionen (global wie bisher · je Session mit Einstellung als Notschalter · je Session ohne Einstellung), Entscheidung (Abschnitte „Entscheidungen des Benutzers“ und „Von mir gesetzt“ des README), Konsequenzen (kein App-weiter Schalter „nichts geht an Anthropic“ mehr; Wechsel nur vor dem Start; ersetzt die Abschnitte „Global in den Einstellungen“ von ADR 016 und „Betriebsart global“ von ADR 031). Folgephasen ergänzen ihre Abschnitte.
- [x] `docs/code-map.md`: Zeile „Persistenz“ um Migration 25; Zeile „Betriebsart und lokales Modell“: Betriebsart liegt an der Session (`agent_backend_for`). `docs/glossary.md`: „Betriebsart“ gilt je Session.
- [x] `pnpm check` grün (`powershell -File scripts/check.ps1`).

## Report-Back

**Status:** complete (30.11.2026). `pnpm check` grün.

- Migration 025 an einer Datenbank-Kopie geprüft: `user_version` 24 → 25, 484 Sessions mit `claude` wie die Einstellung, kein abweichendes lokales Modell, die drei Stations-Spalten sind da. Eine Ausgangslage mit anderer Betriebsart gab es in den Daten nicht.
- `NewSession` liegt in `sessions/registry.rs`, nicht in `sessions/model.rs`; die Felder stehen dort.
- In `src/` baut keine Stelle ein `SessionSummary` von Hand; nichts zu ergänzen.
- `scripts/db-copy.ps1` lief nicht, weil Python auf diesem Rechner fehlt; die Kopie entstand über `node:sqlite` (`backup`, Original nur lesend).
- ADR 016 und 031 sind unverändert; ADR 079 nennt die ersetzten Punkte.
