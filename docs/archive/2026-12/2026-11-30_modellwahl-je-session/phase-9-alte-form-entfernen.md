# Phase 9 — Globale Betriebsart entfernen, Doku

## Kontext

Lesen: [README.md](README.md) („Von mir gesetzt“: Einstellungen), ADR 079. Code: `src-tauri/src/settings/model.rs` (`Settings.operating_mode`, `Settings.local_model`, `SettingsChange::OperatingMode`, `SettingsChange::LocalModel`), `src-tauri/src/settings/mod.rs` (`KEY_OPERATING_MODE`, `KEY_LOCAL_MODEL`, `DEFAULT_SETTINGS`, `load`, `update`), alle Leser (Suche nach `operating_mode`, `local_model`, `operatingMode`, `localModel`, `OperatingMode {`, `LocalModel {`), `src/lib/labels.ts` (`OPERATING_MODE_OPTIONS`, `isLocalOperatingMode`), `docs/code-map.md`, `docs/glossary.md`, `docs/decisions/016-…`, `031-…`, `046-…`, `docs/knowledge/codex-app-server.md`, `AGENTS.md`.

Fehlerklassen geprüft: keine einschlägig.

**Was bleibt (verstanden):** Die Schlüssel `operating_mode` und `local_model` in der Tabelle `settings` tragen ab jetzt nur den Standard für neue Vorhaben; sie werden nicht umbenannt, damit keine Migration der Tabelle nötig ist.

## Akzeptanzkriterien

- `Settings` heißt `default_operating_mode` und `default_local_model`; `SettingsChange` heißt `DefaultOperatingMode { value }` und `DefaultLocalModel { value }`; die Konstanten tragen Kommentare „Schlüssel in `settings` bleibt `operating_mode` (ADR 079)“.
- Suche nach `operating_mode`/`operatingMode` findet nur Session-, Station-, Prozess- und Standard-Stellen; keine Stelle wählt das Programm eines Agenten nach einer Einstellung.
- `OPERATING_MODE_OPTIONS` und `isLocalOperatingMode` ohne Aufrufer sind entfernt.
- Doku: Code-Map (Zeile „Betriebsart und lokales Modell“ neu: Betriebsart je Session, `agent_backend_for`, `ModelPicker`, Verfügbarkeit; Zeile Codex mit `instructions`, `mcp`, ggf. `hook_adapter`), Glossar („Betriebsart“, „Modellmenü“, „Verfügbarkeit“), ADR 016 und 031 je eine Zeile „Geltungsbereich ersetzt durch ADR 079“, ADR 046 „Codex-Lücke geschlossen (ADR 079)“, `docs/knowledge/codex-app-server.md` Stand auf `codex-cli 0.169.0-alpha.11.1` samt neuer Methoden, ADR 079 vollständig (alle Abschnitte der Phasen 1–8).
- `pnpm check` grün.

## Checkliste

- [x] Umbenennen in `settings/model.rs` und `settings/mod.rs` nach AK; alle Aufrufer nachziehen (Rust und nach `pnpm bindings` TypeScript: `SettingsView.tsx`, `NewSession.tsx`, `src/lib/settings.ts`).
- [x] Ungenutzte Hilfen in `src/lib/labels.ts` entfernen (Suche nach Importen).
- [x] Suche nach AK ausführen, Treffer im Report-Back auflisten.
- [x] Doku nach AK.
- [x] `pnpm check` grün.

## Report-Back

**Status:** complete.

- **Umbenannt:** `Settings.default_operating_mode`/`default_local_model`, `SettingsChange::DefaultOperatingMode`/`DefaultLocalModel` (TypeScript `defaultOperatingMode`, `defaultLocalModel`, `kind: 'defaultOperatingMode' | 'defaultLocalModel'`). Die Konstanten `KEY_DEFAULT_OPERATING_MODE`/`KEY_DEFAULT_LOCAL_MODEL` tragen den Kommentar, dass der Schlüssel in `settings` `operating_mode` bzw. `local_model` bleibt (ADR 079). Aufrufer: `DefaultModelRow.tsx`, `SettingsView.tsx` (zwei Stellen), `NewSession.tsx` (`startChoice`); Bindings neu erzeugt (`Settings.ts`, `SettingsChange.ts`). `src/lib/settings.ts` brauchte keine Änderung.
- **Suche nach `operating_mode`/`operatingMode`:** Treffer nur an Session-, Station-, Prozess- und Standard-Stellen. Rust: `sessions/` (Feld der Session, `agent_backend_for`, `process_backend`, `process_mode`), `implementation/` und `db/implementations.rs` (Station), `db/migrations.rs` (Migration 025), `agents/`, `side.rs`, `report/mod.rs`, `print.rs`, `commands/skills.rs`, `lib.rs`; Standard: `settings/mod.rs:358` (`DefaultOperatingMode`). TypeScript: `agentChoice.ts`, `sessions.ts`, `ModelPicker`, `StationModelChip`/`stationState`, `Composer`, `NewSession`, `DefaultModelRow` und `SettingsView` (beide nur `defaultOperatingMode`). Alte Namen (`settings.operatingMode`, `settings.localModel`, `SettingsChange::OperatingMode`/`LocalModel`, `KEY_OPERATING_MODE`) kommen nirgends mehr vor. Keine Stelle wählt das Programm eines Agenten nach einer Einstellung.
- **`OPERATING_MODE_OPTIONS` und `isLocalOperatingMode`** waren schon in Phase 7 und 8 entfernt (ersetzt durch `isLocalMode` und das Modellmenü); in Phase 9 gab es nichts mehr zu löschen. Der Verweis darauf stand nur noch in der Code-Map und ist dort gestrichen.
- **Mitgenommen aus `FINDINGS.md` (🟡):** Das `/`-Menü zeigt bei Codex-Sessions nur die Stufen des Codex-Modells der Session (`CommandMenu` bekommt `efforts`, `Composer` reicht `codexEfforts(sessionCodexModel)` durch). Das ist eine kleine Verhaltensänderung und liegt in einem eigenen Commit.
- **Doku:** Code-Map (Zeilen Betriebsart/Modellmenü, Einstellungen), Glossar (neuer Eintrag „Verfügbarkeit“; „Betriebsart“ und „Modellmenü“ standen seit Phase 7/8 richtig), ADR 016 und 031 (Nachtrag „Geltungsbereich ersetzt durch ADR 079“), ADR 046 (Nachtrag stand seit Phase 4), `docs/knowledge/codex-app-server.md` (Stand `0.169.0-alpha.11.1` samt der neuen Methoden), ADR 079 (Konsequenzen: der Satz „Die Umstellung läuft in Schritten“ ist ersetzt durch die Beschreibung des Endstands; alle Abschnitte der Phasen 1 bis 8 stehen drin).
- **Geprüft:** `pnpm check` (über `scripts/check.ps1`) grün, Exit 0. Nicht in der laufenden App ausprobiert: das Speichern des Standardmodells in den Einstellungen und der Start eines neuen Vorhabens mit dem gespeicherten Standard.
- **Chesterton's Fence:** keine unerklärte Stelle gefunden.
