# Phase 6b — Codex-Stationen nach dem Kontingent-Limit automatisch weiter

## Kontext

Lesen: [README.md](README.md), `docs/decisions/063-weiter-nach-kontingent.md` (Mechanik, Bremse, nur im Speicher), ADR 079, `docs/knowledge/codex-app-server.md`. Code: `src-tauri/src/limit_resume/mod.rs` (`is_limit_stop`, `resume_at_ms`, `consider`), `src-tauri/src/sessions/registry.rs` (Zweig `AgentEvent::RateLimit` um Zeile ~3344 mit `is_claude_process`, Ende einer Antwort um Zeile ~3849–3868 mit `limit_reset_at` und `LimitStop`), `src-tauri/src/agents/claude/translate.rs` (`rate_limit`: Format der Zeile `rate_limit_event` mit `rate_limit_info.status`, `resetsAt`, `rateLimitType`), `src-tauri/src/codex/session.rs` (`turn_completed`, `fail_turn`, `result_error`, `handle_notification` — `account/rateLimits/updated` wird heute still überlesen), `src-tauri/src/codex/rate_limits.rs` (Felder `primary`/`secondary`, `usedPercent`, `resetsAt` und deren Einheit). Schema der installierten Codex-Version: `v2/TurnCompletedNotification.json` → `turn.error.codexErrorInfo` mit u. a. `usageLimitExceeded`, `rateLimitExceeded`.

Fehlerklassen geprüft: keine einschlägig. Prüfpunkt aus ADR 063: die Bremse `MAX_ATTEMPTS` gilt unverändert auch für Codex.

**Was heute passiert (verstanden):** Der Verwalter erkennt einen Limit-Stopp nur bei der Claude-Kommandozeile: an einem `rate_limit_event` mit Status `rejected` (samt Reset-Zeit) oder am Fehlertext. Beide Stellen in der Registry sind auf `is_claude_process()` beschränkt. Codex meldet das Limit als fehlgeschlagenen Turn mit `codexErrorInfo`; der Übersetzer macht daraus nur eine Fehlerzeile.

## Akzeptanzkriterien

- Der Übersetzer merkt sich die Fenster aus `account/rateLimits/updated`. Endet ein Turn mit `codexErrorInfo` `usageLimitExceeded` oder `rateLimitExceeded`, schreibt er vor der Fehlerzeile eine Zeile `{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":<Unix-Sekunden>,"rateLimitType":"codex"}}` — `resetsAt` aus dem Fenster mit dem höchsten `usedPercent` (Einheit nach `rate_limits.rs` in Sekunden umgerechnet), ohne bekannte Fenster ohne `resetsAt`. Der Text der Fehlerzeile beginnt mit „Codex usage limit reached:“ und der Meldung von Codex.
- Registry: `limit_reset_at` und der Limit-Stopp gelten für Claude (ohne lokales Backend) **und** Codex; `outbox.rate_limit` (Kontingent-Warnung, Claude-Zwischenspeicher) bleibt nur für Claude.
- Eine Codex-Station, deren Turn am Limit endet, wartet wie eine Claude-Station bis Reset plus Puffer (ohne Reset 15 min) und bekommt dann `RESUME_TEXT`; Bremse und Anzeige wie ADR 063.
- `cargo run --example codex-limit-probe -- <JSON-Datei mit turn/completed> [<JSON-Datei mit account/rateLimits/updated>]` druckt die Zeilen, die der Übersetzer daraus schreibt; Probe mit einem nachgebauten `usageLimitExceeded` und einem `serverOverloaded` (darf keine Limit-Zeile ergeben), Ausdruck im Report-Back.
- `pnpm check` grün.

## Checkliste

- [ ] `src-tauri/src/codex/limits.rs` (neu): `pub struct LimitWindows` (letzter Stand aus `account/rateLimits/updated`), `pub fn update(&mut self, params: &Value)`, `pub fn limit_line(turn: &Value, windows: &LimitWindows) -> Option<Value>` (reine Funktion nach AK).
- [ ] `codex/session.rs`: `account/rateLimits/updated` in `LimitWindows` schreiben (aus der still überlesenen Liste nehmen); in `turn_completed` bei Status `failed` `limit_line` prüfen und vor der Fehlerzeile ausgeben; Fehlertext nach AK.
- [ ] `sessions/registry.rs`: Hilfe `fn has_limit_resume(&self) -> bool { self.is_claude_process() || self.process_mode == OperatingMode::Codex }`; im Zweig `AgentEvent::RateLimit` `limit_reset_at` mit `has_limit_resume`, `outbox.rate_limit` weiter nur mit `is_claude_process`; am Antwort-Ende die Bedingung `self.is_claude_process() && limit_resume::is_limit_stop(…)` auf `has_limit_resume()` umstellen.
- [ ] `src-tauri/examples/codex-limit-probe.rs` nach AK; Eintrag in der Befehlstabelle von `AGENTS.md`.
- [ ] ADR 063 Zeile „gilt auch für Codex (ADR 079)“; ADR 079 Abschnitt „Weiter nach dem Kontingent-Limit unter Codex“; `docs/knowledge/codex-app-server.md`: `codexErrorInfo`, `account/rateLimits/updated`; `docs/code-map.md` Zeile Codex um `limits`.
- [ ] `pnpm check` grün.

## Report-Back
