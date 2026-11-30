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

- [ ] Umbenennen in `settings/model.rs` und `settings/mod.rs` nach AK; alle Aufrufer nachziehen (Rust und nach `pnpm bindings` TypeScript: `SettingsView.tsx`, `NewSession.tsx`, `src/lib/settings.ts`).
- [ ] Ungenutzte Hilfen in `src/lib/labels.ts` entfernen (Suche nach Importen).
- [ ] Suche nach AK ausführen, Treffer im Report-Back auflisten.
- [ ] Doku nach AK.
- [ ] `pnpm check` grün.

## Report-Back
