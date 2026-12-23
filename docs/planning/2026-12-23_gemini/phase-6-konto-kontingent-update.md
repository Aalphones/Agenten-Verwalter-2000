# Phase 6 — Konto, Modelle, Kontingent und Aktualisierung im Core

## Kontext

- [artifacts/agy-acp-messung.md](artifacts/agy-acp-messung.md), Abschnitt „Programm“.
- Vorbilder: `account/mod.rs` (`run_login` mit `show_console`), `codex_account/mod.rs`, `cli_update/mod.rs` (`run_program`, `compare_versions`, `tail`), `codex_update/`, `usage/mod.rs`, `usage/model.rs`, `agents/availability.rs`, `codex/models.rs` (`CodexService` mit Zwischenspeicher), `codex/limits.rs`, `limit_resume/mod.rs`, ADR 063.

## Entscheidungen

- **Konto:** gelesen über `agy login --status`; die Adresse steht zwischen „Signed in as “ und „ (“. Einen Tarif nennt der Befehl nicht, `plan` bleibt leer. Anmelden startet `agy login` in einem eigenen Konsolenfenster wie bei Claude, höchstens 10 Minuten. „Konto wechseln“ ruft vorher `agy logout`; der ⓘ-Text in Phase 7 sagt das. Danach Verfügbarkeit, Modelle und Kontingent neu lesen.
- **Verfügbarkeit:** `gemini_installed` = `find_agy()` findet etwas; `gemini` = zusätzlich angemeldet. Beim App-Start im Hintergrund, wie bei Codex.
- **Modelle:** `agy models`, Endung abtrennen, je Modell ein `AgentModel` mit seinen Stufen; der erste Eintrag ist das Standardmodell. Zeilen ohne Tabulator überlesen. Zwischenspeicher zehn Minuten.
- **Empfehlung je Stufe:** Vor dem Einbau die Liste aus `agy models` lesen und dem Benutzer per Rückfrage je Stufe (`mechanisch`, `standard`, `heikel`) ein Modell samt Denkaufwand vorschlagen, mit Angabe, worauf sich der Vorschlag stützt. Die freigegebene Zuordnung füllt `recommended_for`; sie greift an Modellfamilien, nicht an festen Versionsnummern, wie bei Codex. Der zugeordnete Denkaufwand gilt nur für Stationen ohne eigene Angabe. Passt kein Modell, bleibt die Stufe ohne Empfehlung.
- **Kontingent:** `agy usage --json`; je Eintrag in `buckets` ein `UsageLimit` mit `percent = 100 − remaining_fraction · 100`, `resets_at = reset_time`, `kind = id`. `window_minutes`: `weekly` → 10 080, `5h`, `five_hour` und `5-hour` → 300, sonst `None`. Mehrere Gruppen: alle Einträge, `kind` mit dem Gruppennamen davor.
- **Limit erkennen:** Scheitert `session/prompt`, fragt der Übersetzer `agy usage --json`. Ist ein Fenster leer (`remaining_fraction` ≤ 0) und setzt sich in höchstens 24 Stunden zurück, folgt `rate_limit_event` mit `rejected` und der Fehlersatz „Gemini usage limit reached: …“; der Verwalter macht dann nach ADR 063 weiter. Bei mehr als 24 Stunden kommt nur der Satz „Das Gemini-Kontingent ist aufgebraucht und erst am <Datum, Uhrzeit> wieder frei.“ — ohne die Wörter, auf die `is_limit_stop` reagiert. Ist kein Fenster leer, bleibt der Fehlersatz von `agy`.
- **Version:** installiert aus `agy --version`, neueste aus dem Manifest der Messung (`windows_amd64`, auf ARM `windows_arm64`; Zeitlimit 10 s). `GeminiVersionStatus` hat die Felder von `CodexVersionStatus`. Der Verwalter lädt nichts selbst herunter: „Aktualisieren“ startet `agy update` (Zeitlimit `UPDATE_TIMEOUT`), ohne die Variable, die automatische Aktualisierungen abschaltet. Nach Erfolg den Modell-Zwischenspeicher leeren.
- **Beleg statt Exit-Code:** Nach `agy update` liest der Dienst die Version neu. Ist sie unverändert und gab es eine neuere, gilt die Aktualisierung als gescheitert, mit der Ausgabe von `agy` und dem Satz „Vielleicht hält eine laufende Gemini-Session die Datei fest.“

## Abnahmekriterien

1. Neue Probe `gemini-status-probe` druckt Konto (Adresse gekürzt), Modelle mit Stufen, Kontingent und beide Versionen; kein Modellaufruf.
2. Ohne `agy` (`VERWALTER_GEMINI_PATH` auf eine fehlende Datei, `PATH` ohne `agy`, `LOCALAPPDATA` umgebogen) meldet die Probe „nicht installiert“ und keinen Absturz.
3. Das Limit ist an drei festgehaltenen Antworten von `agy usage --json` belegt: leer mit Reset in 3 Stunden, leer mit Reset in 5 Tagen, nicht leer.
4. Ein neueres Manifest (Versionstext in der Probe ersetzt) ergibt `has_update`, ein gleiches nicht.
5. `UsageOverview.gemini` und die Verfügbarkeit ändern den Claude- und Codex-Teil nicht.
6. `gemini-status-probe` druckt je Modell die Stufen, für die es empfohlen wird; sie entsprechen der freigegebenen Zuordnung.

## Checkliste

- [ ] `gemini_account/`, `gemini_update/`, `gemini/{models,usage,limits}.rs`; Commands und Registrierung in `lib.rs`.
- [ ] `availability.rs`, `usage/`, `StationCheckContext`-Quelle vorbereiten.
- [ ] `pnpm bindings`, Probe und `docs/probes.md`, Code-Map, Glossar („Kontingent“, „Verfügbarkeit“, „Limit-Stopp“, „Hilfsprozess“).
- [ ] ADR 103 „Konto, Kontingent, Version“; `docs/knowledge/agy-acp.md`.
- [ ] `scripts/check.ps1`.

## Report-Back
