# Phase 2 — Hilfsaufrufe, Kontingent, Verfügbarkeit im Core

## Kontext

Lesen: [README.md](README.md) (Kontrakt „Verfügbarkeit“, „Kontingent“, „Hilfsaufrufe“; „Von mir gesetzt“), ADR 079 aus Phase 1, `docs/decisions/031-codex.md` (Abschnitte „Konto“, „Kontingent“, „Druckmodus“). Code: `src-tauri/src/agents/claude/print.rs` (`print_program`) und seine Aufrufer `commands/git.rs`, `commands/tldr.rs`, `report/mod.rs`, `sessions/registry/retro.rs`, `sessions/registry/tldr.rs`; `src-tauri/src/skills/builtin.rs` (`names_for`, `menu_entries`) und `commands/skills.rs`; `src-tauri/src/usage/mod.rs`, `usage/model.rs`, `commands/usage.rs`; `src-tauri/src/account/mod.rs` und `codex_account/mod.rs` (je `refresh_usage`); `commands/account.rs`, `commands/cli_update.rs` (`is_standalone`); `commands/settings.rs` (`settings_update`, `usage.restart`); `src-tauri/src/lmstudio/mod.rs` (`list`); `src-tauri/src/agents/codex.rs` (`find_codex`); `src/lib/usage.ts`, `src/features/usage/useUsage.ts`, `UsageButton.tsx`, `UsagePopover.tsx`; `src/lib/skills.ts`.

Fehlerklassen geprüft (Vault: `sprachen/typescript` „`fetch` wirft nicht bei HTTP-Fehlerstatus“ → Prüfpunkt unten für die LM-Studio-Abfrage; `systeme/sqlite`: keine einschlägig).

**Was heute passiert (verstanden):** Alle Einmal-Aufrufe (`print_program`), das `/`-Menü (`menu_entries`), die Nebenfrage und das Kontingent lesen die globale Betriebsart. Das Kontingent hat genau einen Zwischenspeicher, den `restart` bei jedem Wechsel der Betriebsart leert; Konto-Anmeldung und Claude-Update sind in „Autark“ gesperrt, damit dort nichts an Anthropic geht.

## Akzeptanzkriterien

- Kein Code außerhalb von `settings/` liest `settings.operating_mode` oder `settings.local_model` — außer `NewSession.tsx` (Standard für neue Vorhaben). Beleg: Suche nach `operating_mode` in `src-tauri/src` zeigt nur `settings/`, `sessions/`, `db/` und Typdefinitionen.
- `print_program(app, session_id)` nutzt Betriebsart, Codex-Modell und lokales Modell der Session; jede Aufrufstelle reicht die Session, um die es geht, sonst `latest_session_id` des Vorhabens.
- `skill_list_for_session` nutzt die Betriebsart der Session; `skill_list_for_repositories` bekommt die Betriebsart als Parameter.
- `usage_load` liefert `UsageOverview`; `usage_refresh(force, provider)` ruft nur das gewünschte Kontingent ab; `codex` ist `None`, solange Codex nicht nutzbar ist. Ein `rate_limit_event` einer Claude-Antwort ändert nur das Claude-Kontingent.
- `agents_availability(refresh)` liefert `{ codex, local }` nach „Von mir gesetzt“; `codex` wird beim App-Start im Hintergrund und nach jeder Änderung am Codex-Konto neu bestimmt, `local` höchstens alle 30 s (mit `refresh: true` sofort). Änderungen melden `availability://changed`.
- Die LM-Studio-Prüfung zählt nur eine Antwort mit Status 200 und lesbarer Liste als „läuft“ (Prüfpunkt Fehlerklasse: kein `true` bei 4xx/5xx).
- Konto-Anmeldung und `claude update` sind ohne Betriebsart-Sperre; `settings_update` ruft `usage.restart` nicht mehr.
- Die Oberfläche läuft weiter: Schnellansicht und Popover zeigen das Claude-Kontingent wie heute (Codex-Abschnitt folgt in Phase 8). `pnpm check` grün.

## Checkliste

- [x] `sessions/registry.rs`: `pub fn latest_session_id(&self, project_id: &str) -> Option<String>` — aktive Session des Vorhabens mit der jüngsten letzten Aktivität (Feld wie in `touch_activity`).
- [x] `print.rs`: `pub fn print_program(app: &AppHandle, session_id: &str)`; holt die Session aus `SessionRegistry`, nimmt `agent_backend_for` (Betriebsart + lokales Backend) und `codex_model` der Session; in Codex `CodexTarget.model` = Codex-Modell der Session, leer → `default_codex_model` der Einstellungen. Doc-Kommentar „samt der Betriebsart der Session (ADR 079)“.
- [x] Aufrufer: `commands/git.rs`, `commands/tldr.rs`, `report/mod.rs`, `registry/retro.rs`, `registry/tldr.rs` (drei Stellen) übergeben die Session, die sie bearbeiten; hat eine Stelle nur die Vorhaben-ID, nimmt sie `registry.latest_session_id(project_id)` und überspringt den Aufruf ohne Session wie heute bei einem Fehler von `print_program`.
- [x] `skills/builtin.rs`: `menu_entries(database, home, roots, mode: OperatingMode)`; `commands/skills.rs`: `skill_list_for_session` liest die Betriebsart der Session (neue Hilfe `SessionRegistry::operating_mode_of(session_id)`), `skill_list_for_repositories` bekommt `operating_mode: OperatingMode`; Wrapper in `src/lib/skills.ts` und der Aufrufer in `NewSession.tsx` reichen bis Phase 7 `settings.operatingMode` durch.
- [x] `src-tauri/src/agents/availability.rs` (Kontrakt): `AvailabilityService { state: Mutex<…> }` mit `codex: bool`, `local: bool`, `local_checked: Option<Instant>`; `pub fn snapshot(&self, app, refresh: bool) -> AgentAvailability`; `pub fn refresh_codex(&self, app)` startet einen Thread: `find_codex().is_some()` und `app.state::<CodexAccountService>().load().info.is_some()` (Feldnamen in `codex_account` prüfen), meldet bei Änderung `availability://changed`. Lokal: `lmstudio::list()` ohne `error` und mit Liste = läuft; höchstens alle 30 s (Konstante `LOCAL_CHECK_INTERVAL`). In `lib.rs` verwalten, beim Start `refresh_codex` aufrufen; `codex_account` ruft es nach Anmeldung/Abmeldung (Stelle von `refresh_usage`).
- [x] `commands/availability.rs`: `agents_availability(refresh: bool)`, registrieren; `src/lib/availability.ts` (`loadAvailability(refresh)`, Abo auf `availability://changed`).
- [x] `usage/mod.rs`: zwei Zwischenspeicher `claude` und `codex` (je `Mutex<UsageCache>`); `status()` → `UsageOverview` (Kontrakt), `codex` nur, wenn `AvailabilityService` Codex meldet; `refresh(app, provider, force)`; `fetch` je Provider (`fetch_claude` bzw. `rate_limits::fetch`); `apply_rate_limit` schreibt nur `claude`; `restart` entfällt samt `epoch`-Zählung, wenn sie nur dafür da war (prüfen: `epoch` wird nur in `restart` erhöht — dann entfernen).
- [x] `commands/usage.rs`: `usage_load() -> UsageOverview`, `usage_refresh(force, provider)` ohne Betriebsart-Prüfung; `UsageProvider` als TS-Binding.
- [x] `account/mod.rs` und `codex_account/mod.rs`: `refresh_usage` ruft immer das eigene Kontingent ab (`UsageProvider::Claude` bzw. `Codex`). `commands/account.rs` und `commands/cli_update.rs`: `is_standalone` und die Sperre entfernen. `commands/settings.rs`: Zweig `changes_operating_mode`/`usage.restart` entfernen.
- [x] Frontend, damit es baut: `src/lib/usage.ts` (`loadUsage(): UsageOverview`, `refreshUsage(force, provider = 'claude')`), `useUsage.ts` liefert die Übersicht, `UsageButton.tsx` und `UsagePopover.tsx` nehmen `overview.claude` (Anzeige unverändert).
- [x] `pnpm bindings`; `docs/code-map.md`: neue Querschnitts-Zeile `agents/availability.rs` (Verfügbarkeit von Codex und LM Studio), Zeile Kontingent; ADR 079 Abschnitt „Hilfsaufrufe, Kontingent, Verfügbarkeit“.
- [x] `pnpm check` grün.

## Report-Back

**Stand:** umgesetzt am 30.11.2026. `scripts/check.ps1` (Formatter + `pnpm check`) endet mit Exit 0. Nicht gegen eine laufende App, ein Codex-Konto oder LM Studio ausprobiert.

**Beleg erstes Akzeptanzkriterium:** Die Suche nach `operating_mode` und `.local_model` in `src-tauri/src` zeigt außerhalb von `settings/` nur Parameter, Befehlsnamen, die Migration und Zugriffe auf Session bzw. Datenbankzeile; keine Stelle liest die Einstellung. In der Oberfläche liest außer `NewSession.tsx` noch eine Reihe weiterer Stellen die globale Betriebsart (FINDINGS, Phase 7 und 8).

**Abweichungen und Auslegungen:**

- Retro und die fehlenden Session-TL;DRs vor dem Vorhaben-TL;DR holen je Session ein eigenes Programm statt eines je Lauf. Sonst ginge der Verlauf einer autarken Session an den Anbieter der zuletzt aktiven.
- „Codex nutzbar“ prüft `logged_in`, nicht nur `info.is_some()`: Auch ohne Anmeldung kommt ein Kontostand zurück.
- Nach der Codex-Anmeldung und bei `codex_account_load` übernimmt `apply_codex_account` den gerade gelesenen Kontostand, statt mit `refresh_codex` einen zweiten Hilfsprozess zu starten.
- `usage://changed` wird auch gemeldet, wenn sich die Codex-Verfügbarkeit ändert.
- `menu_entries` liefert kein `Result` mehr. Dazugekommen sind `PrintTarget`/`print_target_of` (Registry) und `order_session_id` (Review-Bericht: letzte Station der Phase mit geladener Session, sonst `latest_session_id`).
- Der Leertext für Codex im Kontingent-Fenster ist entfallen: Bis Phase 8 zeigt das Fenster das Claude-Kontingent, auch wenn in den Einstellungen Codex steht.
- Den im README-Kontrakt genannten Hook `useAgentAvailability.ts` gibt es noch nicht; diese Checkliste verlangt nur `src/lib/availability.ts`.
