# Phase 2 — Aufgabenliste einschalten

## Kontext

`src-tauri/src/codex/session.rs` (`add_config`, gilt für `thread/start` und `thread/resume`; dort steht schon `features.default_mode_request_user_input`). `turn/plan/updated` übersetzt der Verwalter bereits zu `TodoWrite` (`session.rs::plan_updated`, `items.rs::plan_update`), in der App ist das nie gelaufen.

## AK

- `config.tools.update_plan` ist `{ "enabled": true }` bei neuem und fortgesetztem Thread; andere `tools`-Einstellungen aus `config.toml` bleiben wirksam (per Probe mit gebautem Übersetzer prüfen: Websuche geht weiter).
- Probe mit gebautem Übersetzer: die Bitte um einen Plan mit zwei Schritten liefert eine `TodoWrite`-Zeile, neu und fortgesetzt.

## Checkliste

- [ ] `add_config`: Schlüssel `tools` ergänzen.
- [ ] Probe nach AK (`verwalter.exe codex --session-id <uuid> --model ""`, `VERWALTER_CODEX_EXE`); eigene Thread-Datei unter `~/.verwalter/codex` danach löschen.
- [ ] Doku: `codex-app-server.md` (Schalter und der abgewiesene Wert `true`), ADR 031 „Nicht live geprüft“ (`turn/plan/updated` streichen).
- [ ] `pnpm check` grün.

## Report-Back
