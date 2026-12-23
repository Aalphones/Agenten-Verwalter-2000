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

- [x] `gemini_account/`, `gemini_update/`, `gemini/{models,usage,limits}.rs`; Commands und Registrierung in `lib.rs`.
- [x] `availability.rs`, `usage/`, `StationCheckContext`-Quelle vorbereiten.
- [x] `pnpm bindings`, Probe und `docs/probes.md`, Code-Map, Glossar („Kontingent“, „Verfügbarkeit“, „Limit-Stopp“, „Hilfsprozess“).
- [x] ADR 103 „Konto, Kontingent, Version“; `docs/knowledge/agy-acp.md`.
- [x] `scripts/check.ps1`.

## Report-Back

**Gebaut:** `gemini/{cli,models,usage,limits}.rs`, `gemini_account/`, `gemini_update/`, je zwei Commands, Verfügbarkeit (`gemini`, `gemini_installed`), Kontingent (`UsageOverview.gemini`), Prüfung und Start von Gemini-Stationen, Limit-Erkennung im Übersetzer, Probe `gemini-status-probe`. Vorher als eigener Refactor: Modell-Zwischenspeicher, Prozessstart und Limit-Zeile für Codex und Gemini geteilt. Den Ersatzwert in `useAgentAvailability.ts` um die zwei Felder ergänzt; die Oberfläche zeigt Gemini weiter nicht.

**Empfehlung je Stufe (vom Benutzer freigegeben):** `helium` für alle drei Stufen, Denkaufwand `low` / `medium` / `high`.

**Geprüft:** `scripts/check.ps1` Exit 0, 85 Tests (`cargo test --lib`) grün, `cargo check --release` Exit 0. Die App wurde nicht gestartet.

**Belegt ohne Modellaufruf** (`agy` 1.6.3, `gemini-status-probe`):

1. Konto (Adresse gekürzt), `gemini-helium` (Standardmodell) und `gemini-4-hydrogen` mit `low`–`xhigh`, Wochenfenster 29 % verbraucht, installiert und neueste 1.6.3.
2. Mit fehlender `VERWALTER_GEMINI_PATH`-Datei, gekürztem `PATH` und umgebogenem `LOCALAPPDATA`: „Gemini: nicht installiert“, Exit 0.
3. Leer mit Reset in 3 Stunden: `rate_limit_event` `rejected` und „Gemini usage limit reached: …“. Reset in 5 Tagen: keine Limit-Zeile, Satz mit Datum. Nicht leer: Satz von `agy` unverändert.
4. Manifest-Version 9.9.9: `has_update` wahr; 1.6.3: falsch.
5. Am Code gelesen: Claude- und Codex-Zweig in Verfügbarkeit und Kontingent sind unverändert, die neuen Felder kommen dazu.
6. Die Probe nennt `gemini-helium` für mechanisch (low), standard (medium), heikel (high), `gemini-4-hydrogen` für keine Stufe.

**Abweichungen:** Die voreingestellte Stufe eines Modells ist die erste Zeile aus `agy models` (beide: `high`). Google nennt für Hydrogen `medium` als Voreinstellung; `agy` gibt das in der Liste nicht aus.

**Laufzeit ungeprüft:** Anmelden, Kontowechsel und `agy update` (nicht ausgeführt, sie ändern Konto und Installation), die neuen Commands und Ereignisse in der laufenden App, Start einer Gemini-Station, Limit-Erkennung in einer echten Session.

🟡 **Risiko:** Wie `agy usage --json` ein leeres Fenster meldet, ist nicht gemessen. Fehlt dort `remaining_fraction` statt `0` zu sein, erkennt der Übersetzer das Limit nicht und zeigt den Fehlersatz von `agy`. Dagegen spricht, dass die Ausgabe andere leere Werte mitschreibt.
