# Gemini als Betriebsart

Ziel: Sessions und Stationen laufen mit Gemini und dem Google-Konto des Benutzers so wie heute mit Claude oder Codex: Chat, Werkzeug-Anzeige, Freigaben, Rückfragen, Modell und Denkaufwand, Kontext, Kontingent, Anmeldung und Aktualisierung in den Einstellungen, dieselben Anweisungen, Skills, MCP-Server und Hooks.

**Weg:** Google bedient Privatkonten seit dem 18.06.2026 nicht mehr über die Gemini CLI, sondern über die Antigravity CLI (`agy`). Sie bietet mit `agy acp` eine Schnittstelle für fremde Oberflächen (Agent Client Protocol, JSON-RPC über stdio). Wie bei Codex ([ADR 031](../../../decisions/031-codex.md)) steht davor ein Übersetzer in `verwalter.exe`, der zum Verwalter hin das Zeilenprotokoll der Claude-Kommandozeile spricht. Vorher werden die Stellen, die heute fest „Codex“ sagen, neutral gemacht, damit Gemini kein drittes Feld neben `model`, `codex_model` und `local_model` braucht.

**Messgrundlage:** `agy` 1.6.3 unter Windows, 23.12.2026: [artifacts/agy-acp-messung.md](artifacts/agy-acp-messung.md). Was dort nicht steht, ist nicht gemessen.

## Phasen

| # | Phase | Datei | Rating | Status |
|---|---|---|---|---|
| 1 | Modellwahl neutral machen (Codex läuft danach unverändert) | [phase-1-neutrale-modellwahl.md](phase-1-neutrale-modellwahl.md) | heikel | complete |
| 2 | Gemeinsamer Rahmen der Übersetzer | [phase-2-uebersetzer-rahmen.md](phase-2-uebersetzer-rahmen.md) | standard | complete |
| 3 | Gemini-Übersetzer: Chat, Werkzeuge, Freigaben, Modi | [phase-3-gemini-uebersetzer.md](phase-3-gemini-uebersetzer.md) | heikel | complete |
| 4 | Anweisungen, Skills und MCP-Server | [phase-4-anweisungen-mcp.md](phase-4-anweisungen-mcp.md) | standard | complete |
| 5 | Hooks | [phase-5-hooks.md](phase-5-hooks.md) | heikel | complete |
| 6 | Konto, Modelle, Kontingent und Aktualisierung im Core | [phase-6-konto-kontingent-update.md](phase-6-konto-kontingent-update.md) | standard | complete |
| 7 | Oberfläche: Modellmenü, Einstellungen mit Update-Knöpfen, Kontingent | [phase-7-oberflaeche.md](phase-7-oberflaeche.md) | standard | complete |
| 8 | Stationen, Doku und Release | [phase-8-stationen-abschluss.md](phase-8-stationen-abschluss.md) | standard | complete |

Reihenfolge: 1 bis 8 nacheinander. Phase 1 beginnt erst, wenn der Plan [Pflicht-Werte, Fertigmeldung, Kennzahlen](../2026-12-22_pflicht-werte-fertigmeldung-kennzahlen/README.md) abgeschlossen ist: beide ändern `implementation/model.rs`, `implementation/tools.rs` und `db/implementations.rs`.

## Für jede Phase

- 🔴 **Die App nicht starten**, weder `pnpm tauri dev` noch die gebaute exe ohne Unterbefehl; sie arbeitet auf dem echten Datenordner. Erlaubt sind die Unterbefehle `codex`, `codex-hook`, `gemini`, `gemini-hook` und die Proben. Geprüft wird über `scripts/check.ps1`, Proben gegen eine Datenbank-Kopie im Scratchpad und durch Lesen gegen die Abnahmekriterien. Was sich nur im Betrieb zeigt, steht im Report-Back als „Laufzeit ungeprüft“.
- 🔴 **Google-Kontingent sparen:** 24 kurze Proben-Nachrichten haben 17 % des kostenlosen Wochenkontingents verbraucht. Je Phase höchstens zehn Nachrichten, immer mit dem Modell `gemini-helium` und Denkaufwand `low`; vorher `agy usage --json` lesen. Unter 20 % Rest keine Probe mehr, sondern „Laufzeit ungeprüft“.
- 🔴 **Das Anmelde-Token nie anfassen:** nichts aus `~/.gemini` lesen außer dem, was die Phasen ausdrücklich nennen; `agy.exe` unverändert starten. Googles Bedingungen erlauben genau das und verbieten die Nutzung der Zugangsdaten außerhalb von `agy`.
- Keine neuen automatisierten Tests (Profil des Projekts). Bestehende Tests müssen weiter übersetzen und grün sein.
- Kein `#[cfg(debug_assertions)]` in neuem Code (Fehlerklasse Rust: fehlt im Release-Bau, die Prüfkette baut nur Debug).
- React: kein synchrones `setState` im Effect-Körper (Lint-Regel `set-state-in-effect`); Folgewerte beim Rendern ableiten.
- Zeilennummern gibt es im Plan nicht; Fundstellen per Grep auf den genannten Namen suchen. Nach Änderungen an Typen über die Tauri-Grenze: `pnpm bindings`.
- Commits direkt auf `main`, gepusht; Code-Map, Glossar und betroffene Konventionen im selben Commit.
- ADR dieses Plans: 103 (102 vergibt der Plan „Pflicht-Werte“). Migrationen: die nächste freie Nummer zum Zeitpunkt der Umsetzung.

## Kontrakt

Namen sind verbindlich.

**Begriffe:** Die Betriebsart heißt in der Oberfläche „Gemini“, im Code `OperatingMode::Gemini` (JSON `gemini`). „Übersetzer-Betriebsart“ meint Codex und Gemini.

**Modell der Übersetzer-Betriebsart (Phase 1):** `codex_model` wird überall zu `agent_model` (TypeScript `agentModel`), Einstellung `default_codex_model` zu `default_agent_model`. Der Wert gilt immer nur für die danebenstehende Betriebsart. Betriebsart und Modell werden deshalb zusammen gesetzt:

- Command `session_set_agent { session_id, operating_mode, agent_model }` ersetzt `session_set_codex_model`.
- `SettingsChange::DefaultAgent { operating_mode, agent_model }` ersetzt `DefaultCodexModel`.
- Ein Wechsel nach Claude oder in eine lokale Betriebsart setzt `agent_model` auf `NULL`.
- Geerbt wird `agent_model` nur, wenn Quelle und Ziel dieselbe Betriebsart haben.

**Modelltypen (Phase 1):** `CodexModel` wird zu `AgentModel`, `CodexModels` zu `AgentModels`, Felder unverändert. Command `agent_models { operating_mode }` ersetzt `codex_models`.

**Eigenschaften einer Betriebsart (Phase 1):** Methoden an `OperatingMode`: `translator() -> Option<TranslatorAgent>` (`TranslatorAgent::{Codex, Gemini}`), `has_effort()`, `is_local()`. Abfragen auf `== OperatingMode::Codex`, die „läuft über einen Übersetzer“ meinen, nutzen `translator().is_some()`.

**Start (Phase 1):** `SpawnOptions` trägt statt `codex_exe`, `codex_model`, `codex_mcp_off` ein Feld `translator: Option<TranslatorTarget>` mit `agent`, `exe`, `model`, `mcp_off`.

**Übersetzer (Phasen 2 und 3):** `src-tauri/src/translator/` hält, was beide brauchen; `src-tauri/src/acp/` die Teile des Agent Client Protocol ohne Bezug zu `agy`; `src-tauri/src/gemini/` alles, was nur `agy` betrifft. Unterbefehle `gemini` und `gemini-hook`. Umgebungsvariablen `VERWALTER_GEMINI_EXE`, `VERWALTER_GEMINI_MCP_ACCESS`, `VERWALTER_GEMINI_MCP_OFF`; Pfad-Vorgabe des Benutzers `VERWALTER_GEMINI_PATH`. Sitzungsdatei `%USERPROFILE%\.verwalter\gemini\<session-id>.json` mit `{ "sessionId", "instructionsHash" }`.

**Core-Dienste (Phase 6):** `gemini_account/` (`gemini_account_load`, `gemini_account_login`, Ereignis `gemini-account://changed`), `gemini_update/` (`gemini_update_load`, `gemini_update_run`, Ereignis `gemini-update://changed`, Typ `GeminiVersionStatus`), `gemini/usage.rs`, `UsageProvider::Gemini`, `UsageOverview.gemini`, `AgentAvailability.gemini` und `AgentAvailability.gemini_installed`.

**Katalog-Ids der Einstellungen (Phase 7):** `geminiAccount`, `geminiVersion`.

## Von mir gesetzt

- **Alles nur, wenn auf dem System vorhanden (Vorgabe des Benutzers, 23.12.2026):** wie bei Codex. Modellmenü, Modell-Empfehlung, Kontingent-Abschnitt und Konto-Funktionen für Gemini erscheinen nur, wenn `agy` installiert und angemeldet ist. Ausnahme wie bei Codex: die Einstellungszeilen „Gemini-Konto“ (zum Anmelden) und „Gemini-Version“ (sobald `agy` installiert ist).
- **`agy` statt Gemini CLI:** Die Gemini CLI bedient das Google-Konto nicht mehr. Ein API-Schlüssel ist nicht Teil dieses Plans. Weil die ACP-Teile getrennt liegen, bleibt der Weg offen.
- **Kein allgemeiner Übersetzer für beide:** Codex und ACP melden Werkzeuge, Freigaben und Kontingent verschieden. Gemeinsam wird nur, was heute schon gleich ist.
- **Hilfsläufe** (TL;DR, Retro, Commit-Vorschlag) einer Gemini-Session laufen über Claude (Haiku), wie bei Codex; sie zählen auf das Claude-Kontingent, und der Verlauf geht dafür an Anthropic. Ohne gefundene `claude.exe` gibt es für Gemini keinen Rückfall, sondern den vorhandenen Fehlersatz.
- **Nebenfragen** gibt es in Gemini-Sessions nicht, wie bei Codex.
- **Automatische Aktualisierung von `agy` aus** für Prozesse des Verwalters (`AGY_CLI_DISABLE_AUTO_UPDATE=1`): Der Knopf in den Einstellungen bestimmt den Zeitpunkt, und keine Station wechselt mitten im Lauf die Version.
- **Kein automatisches Weiter bei mehr als 24 Stunden Wartezeit:** Das Wochenkontingent setzt sich bis zu sieben Tage später zurück; so lange hielte der Verwalter den Rechner wach.
- **Modell-Empfehlung je Stationsstufe (Entscheidung des Benutzers, 23.12.2026):** Wie bei Claude und Codex wird je Stufe ein Gemini-Modell vorgeschlagen und gilt für Stationen ohne eigene Angabe. Die Zuordnung samt Denkaufwand legt Phase 6 dem Benutzer vor; eingebaut wird nur die freigegebene.
- **Kontingent in der Seitenleiste (Entscheidung des Benutzers, 23.12.2026):** keine eigene Kachel für Gemini, nur der Abschnitt im Kontingent-Fenster.
- **Mitgelieferter Befehl:** nur `/compact`. Die übrigen Befehle von `agy` erscheinen nicht im Menü.

## Risiken

- 🟡 **Kontingent:** Das kostenlose Kontingent reicht nicht für Stationen (siehe oben). Für die Nutzung wie Claude oder Codex braucht das Konto einen bezahlten Tarif.
- 🟡 **Bedingungen:** Googles Text (Abschnitt 6 der Zusatzbedingungen, FAQ) erlaubt eine fremde Oberfläche über das Agent Client Protocol. Eine Forenantwort vom 19.10.2026 behauptet das Gegenteil; die Seiten tragen kein Datum. Angedrohte Folge ist die Sperre des Zugangs zu Antigravity, nicht des Google-Kontos.
- 🟡 **Umbau an Codex:** Phasen 1 und 2 ändern Datenbankspalten und den laufenden Codex-Weg, ohne dass die App gestartet wird. Nach dem Umbau lässt sich die Datenbank nicht mehr mit einer älteren Version öffnen.
- 🟡 **Schnittstelle in Bewegung:** `agy` erscheint in kurzen Abständen neu, und mehrere genutzte Felder (`_meta.antigravity.*`) stehen nur im Änderungsprotokoll oder in der Antwort auf `initialize`.

## Konfidenz: hier bin ich am unsichersten

1. **Hängende Antworten:** Von fünf gleichzeitig laufenden Proben kam bei zweien 60 s lang nichts; einzeln wiederholt waren sie nach 6 bis 8 s fertig. Check: Phase 3, dieselbe Nachricht dreimal gleichzeitig mit 180 s Zeitlimit.
2. **Hooks über die fensterlose `verwalter.exe`:** [Phase 5](phase-5-hooks.md#report-back) bestätigte unter Windows die Sperrantwort über `cmd.exe` und `findstr` nach 2 296 ms sowie die Wirkung im Release-Bau mit `agy acp`.
3. **Fehlermeldung bei leerem Kontingent:** nicht auslösbar, ohne es zu verbrauchen. Der Übersetzer fragt deshalb nach jedem Fehler `agy usage --json`, statt den Text zu deuten.

## Finale Abnahmekriterien

1. Eine neue Session lässt sich mit „Gemini · <Modell>“ anlegen, führt Befehle und Dateiänderungen mit Freigabe je Modus aus, stellt Rückfragen als Karte, lässt sich abbrechen und nach einem Neustart des Agenten mit ihrem Verlauf fortsetzen.
2. Die Session kennt Ausgabestil, `CLAUDE.md`, Skills und `AGENTS.md` der Repositories, erreicht die MCP-Server samt Werkzeugen des Verwalters, und ein `PreToolUse`-Hook des Benutzers sperrt einen Befehl.
3. Die Einstellungen zeigen „Gemini-Konto“ mit Anmelden bzw. Konto wechseln und „Gemini-Version“ mit „Nach Updates suchen“ und, bei neuer Version, „Aktualisieren“; beide Zeilen haben einen ⓘ-Text.
4. Das Kontingent-Fenster zeigt einen Abschnitt „Gemini“ mit Prozent und Zeitpunkt des Zurücksetzens.
5. Eine Station mit `operating_mode: gemini` lässt sich planen, startet mit Modell und Denkaufwand des Plans und meldet sich über `implementation_complete_station` fertig.
6. Codex-Sessions verhalten sich wie vorher; bestehende Sessions, Stationen und Einstellungen behalten ihr Codex-Modell.
7. `scripts/check.ps1` endet mit `exit 0`, ebenso `cargo check --release`.

## Summary

Abgeschlossen am 23.12.2026, Release `v1.7.0`. Gemini ist eine eigene Betriebsart für Sessions und Stationen: Übersetzer für `agy acp` in `verwalter.exe`, Anweisungen, Skills, MCP-Server und Hooks wie bei Claude, Konto, Kontingent und Aktualisierung in den Einstellungen. Die Modellwahl ist neutral (`agent_model`, Migration 037, [ADR 103](../../../decisions/103-neutrales-agenten-modell.md)). Die App wurde in keiner Phase gestartet.

Finale Abnahmekriterien am Code:

| AK | Stand | Beleg |
|---|---|---|
| 1 Session: Freigaben, Rückfragen, Abbrechen, Fortsetzen | im Code, Protokollweg mit `gemini-probe` belegt | [Phase 3](phase-3-gemini-uebersetzer.md#report-back); in der App ungeprüft |
| 2 Stil, `CLAUDE.md`, Skills, `AGENTS.md`, MCP, sperrender Hook | mit Proben belegt | [Phase 4](phase-4-anweisungen-mcp.md#report-back), [Phase 5](phase-5-hooks.md#report-back) |
| 3 Einstellungen „Gemini-Konto“ und „Gemini-Version“ mit ⓘ | im Code | in der App ungeprüft |
| 4 Kontingent-Abschnitt „Gemini“ | im Code | in der App ungeprüft |
| 5 Station planen, starten, fertigmelden | Planen mit `implementation-probe` belegt, Start und Meldung im Code | [Phase 8](phase-8-stationen-abschluss.md#report-back); Lauf ungeprüft |
| 6 Codex wie vorher, Codex-Modelle bleiben | Migration an einer Datenbank-Kopie belegt | voller Codex-Turn ungeprüft (Kontingent leer) |
| 7 Prüfkette und `cargo check --release` | erfüllt | `exit 0` |

## Files touched

`src-tauri/src/{acp,gemini,gemini_account,gemini_update,translator,codex,agents,implementation,sessions,settings,db}/`, `src/` (Modellmenü, Einstellungen, Kontingent, Stationskarte), `docs/`. Rund 160 Dateien unter `src/` und `src-tauri/` seit `v1.6.0`.

## Commits

`16c5f427`, `f2dc005b`, `4c8889b9`, `3b9e4bc0`, `28448bf0`, `bb146d4a`, `ef6e1cf7`, `6225f773`, `6299c005`, `2ff57576`, `9bec1c2b`, `fe5a05e3`.

## Deviations from plan

Je Phase im Report-Back. Phase 8: Der Core liefert den Denkaufwand der Stufe als `StationView.recommended_gemini_effort`, damit die Vorschau die Zuordnung nicht doppelt führt.

## Follow-ups

**Laufzeit ungeprüft** (zeigt erst der Betrieb):

- Session in der App: Chat, Werkzeug-Anzeige, Freigaben je Modus, Rückfrage-Karte, Abbrechen, Fortsetzen nach Neustart; Ticket-Worktrees, Plan- und Auto-Modus, PDF, `/compact`, mehrere Änderungen je Aufruf.
- `/mcp`, Aus-Liste samt Neustart, Notiz zu einer `AGENTS.md` über 24 000 Bytes, MCP-Server mit `command` wie `npx`, Zusatz nach einem Zusammenfassen.
- Einstellungen: Anmelden, Kontowechsel, `agy update`, gesperrter Zustand ohne `agy`; Breite der vier Reiter im Modellmenü bei 340 px.
- Kontingent-Fenster mit echten Werten, Limit-Erkennung in einer echten Session.
- Gemini-Station: Start mit Modell und Denkaufwand, Review-Bericht, `implementation_complete_station`; Vorschau auf Stationskarte und Chip.
- Codex nach dem Umbau: Antworttext und Werkzeuge eines Turns, Token-Stand, Abbrechen, Bilder, Fortsetzen, Druckmodus, Konto und Modellliste.
- Hooks: Chatbild, gleichzeitige Starts im selben Workspace, andere Betriebssysteme.

**Risiken:**

- 🟡 Wie `agy usage --json` ein leeres Fenster meldet, ist nicht gemessen; fehlt `remaining_fraction`, wird das Limit nicht erkannt ([Phase 6](phase-6-konto-kontingent-update.md#report-back)).
- 🟡 Scheitert der Hook-Adapter erst nach der Einrichtung, kann `agy` die Aktion durchlassen ([Phase 5](phase-5-hooks.md#report-back)).
- 🟡 Das kostenlose Google-Kontingent reicht nicht für Stationen.
