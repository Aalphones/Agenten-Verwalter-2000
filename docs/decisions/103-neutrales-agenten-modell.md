# ADR 103 — Ein neutrales Modell-Feld für alle Übersetzer-Betriebsarten

**Status:** angenommen · **Datum:** 2026-12-23 · ändert in [ADR 031](031-codex.md) „Modell je Session“ und „Druckmodus“, in [ADR 079](079-betriebsart-je-session.md) „Stationen“

## Kontext

Neben dem Claude-Modell (`model`) und dem Modell in LM Studio (`local_model`) trug jede Session und jede Station ein `codex_model`, dazu gab es die Einstellung `default_codex_model`. Mit Gemini kommt eine zweite Betriebsart dazu, vor der wie bei Codex ein Übersetzer in `verwalter.exe` steht. Der Name steckte in 49 Dateien, und viele Vergleiche auf „Codex“ meinten nur „läuft über einen Übersetzer“.

## Optionen

- **(a) Drittes Feld `gemini_model` neben `codex_model`** — verworfen: Jede weitere Betriebsart brauchte neue Spalten in zwei Tabellen, eine Einstellung, einen Befehl und einen Zweig in jeder Ansicht. Vorteil gewesen wäre, dass sich jede Betriebsart ihr zuletzt gewähltes Modell merkt.
- **(b) Ein neutrales Feld `agent_model`, das nur für die Betriebsart daneben gilt** — gewählt.

## Entscheidung

- **`agent_model` ersetzt `codex_model`** in `sessions`, `implementation_stations`, den Typen und der Oberfläche, `default_agent_model` die Einstellung `default_codex_model` (Migration 037). `NULL` bzw. leer heißt: Standardmodell des Agenten. Die Kennung bedeutet nur in der Betriebsart derselben Zeile etwas.
- **Betriebsart und Agenten-Modell werden zusammen gesetzt**, damit nie eine Kennung neben der falschen Betriebsart steht: `session_set_agent { session_id, operating_mode, agent_model }` und `SettingsChange::DefaultAgent { operating_mode, agent_model }`. Ein Wechsel zu Claude oder einer lokalen Betriebsart leert das Feld.
- **Eine Station erbt das Agenten-Modell nur von einer Session derselben Betriebsart.** Reihenfolge beim Start: geplantes Modell, Empfehlung der Stufe, geerbtes Modell, Standardmodell des Agenten. Core (`implementation/start.rs`) und Vorschau des Chips (`stationState.ts`) rechnen gleich.
- **Was eine Betriebsart kann, sagt sie selbst:** `OperatingMode::translator()`, `has_effort()`, `is_local()`. Wo es nur um Codex geht (Programm finden, Umgebungsvariablen, mitgelieferte Befehle, Modellfamilie einer Stufe), steht ein vollständiges `match` ohne Auffangzweig; eine neue Betriebsart übersetzt erst, wenn jede dieser Stellen entschieden ist. Ausgenommen sind die Verfügbarkeits- und Modelllisten-Prüfungen geplanter Stationen in `implementation/model.rs` und `implementation/tools.rs`, die Codex und Gemini einzeln nennen.
- **Ein Prozessstart trägt sein Ziel als Ganzes:** `SpawnOptions.translator: Option<TranslatorTarget>` (`agent`, `exe`, `model`, `mcp_off`) statt dreier einzelner Codex-Felder.
- **Eine Modellliste für alle:** Command `agent_models { operating_mode }` mit den Typen `AgentModel` und `AgentModels`.

## Migration 037

Beide Spalten werden umbenannt. Zeilen mit einer anderen Betriebsart als `codex` verlieren ihr Agenten-Modell; bei Stationen ohne eigene Betriebsart bleibt es stehen, weil sie die Betriebsart erst beim Start erben. Der Schlüssel der Einstellung wird umbenannt; `settings::load` liefert den Wert nur, wenn die Standard-Betriebsart eine Übersetzer-Betriebsart ist.

## Folgen

- Eine weitere Übersetzer-Betriebsart braucht keine Spalte, keine Einstellung und keinen eigenen Befehl zum Setzen.
- Eine Session merkt sich ihr Codex-Modell nicht mehr, wenn sie vor dem ersten Start auf Claude und zurück gestellt wird; dann gilt das Standardmodell. Dasselbe gilt für den Standard in den Einstellungen.
- Ein Hilfslauf über den Übersetzer greift nur noch auf das Modell aus den Einstellungen zurück, wenn es dort für dieselbe Betriebsart gilt; sonst nimmt er das Standardmodell des Agenten.
- Nach Migration 037 öffnet eine ältere App die Datenbank nicht mehr (wie nach jeder Migration).

## Anweisungen und MCP

- **Gemini bekommt das Paket als Zusatz zum Systemprompt** (`_meta.antigravity.systemPrompt.append`): Ausgabestil, Skill-Liste, `CLAUDE.md` samt Einbindungen, Hinweis zu den Werkzeugen, Zusatz des Verwalters (ADR 079). Die `AGENTS.md` fehlt, weil `agy` sie selbst lädt; über 24 000 Bytes nennt das Paket den Pfad zum Nachlesen.
- **Der Hash des Pakets steht in der Sitzungsdatei.** Gleich: Fortsetzen ohne Zusatz. Anders: das neue Paket mit dem Satz, dass es die früheren ersetzt, denn `agy` behält den alten Text. Gemerkt wird der Hash erst nach einem beantworteten Turn; im Zweifel geht das Paket doppelt hinaus statt gar nicht.
- **MCP-Server verbindet `agy`**, aus derselben Quelle wie bei Codex. Nur der Zugang des Verwalters steht in `eagerMcpServers`. `agy` meldet keinen Stand: eingeschaltete Server stehen auf `pending`, nach dem ersten erfolgreichen Aufruf auf `connected`. Neu verbinden, Anmelden und Umschalten zur Laufzeit gibt es nicht; Schalten wirkt über die Aus-Liste mit dem Neustart bei der nächsten Nachricht.
- **Fehlersätze von `session/new` und `session/resume`** werden vor der Weitergabe von den Werten aus `env` und Headern befreit.

## Stationen

- **Planen:** `operating_mode: gemini`, `model` aus der Liste von `agy` (nicht abrufbar: jede nicht leere Kennung), `effort` wie bei Codex. Ohne nutzbares Gemini wird die Station beim Anlegen und vor dem Start abgelehnt.
- **Ausstattung:** Stil `station`, Werkzeuge des Verwalters und bei eingeschaltetem Review-Bericht dessen Anleitung. Automatisches Zusammenfassen und die schlanke Werkzeugliste bleiben Claude vorbehalten.
- **Denkaufwand der Stufe:** Der Core liefert ihn in `StationView.recommended_gemini_effort`; Start und Vorschau des Chips lesen denselben Wert.

## Konto, Kontingent, Version

- **Alles über `agy` selbst:** `login --status`, `models`, `usage --json`, `--version`, `login`, `logout`, `update`. Keiner davon ist ein Modellaufruf, und der Verwalter liest keine Zugangsdaten. Außer bei `update` läuft `agy` mit `AGY_CLI_DISABLE_AUTO_UPDATE=1`.
- **Konto wechseln meldet erst ab:** was `agy login` bei bestehender Anmeldung tut, ist nicht gemessen. Bricht die Anmeldung danach ab, ist niemand angemeldet.
- **Limit-Stopp aus dem Kontingent:** Den Fehlertext von `agy` bei leerem Kontingent kennt niemand. Nach jedem gescheiterten Turn entscheidet deshalb `agy usage --json`. Nur ein Reset binnen 24 Stunden führt zum automatischen Weitermachen ([ADR 063](063-weiter-nach-kontingent.md)); ein Wochenfenster hielte den Rechner sonst tagelang wach. Bei mehreren leeren Fenstern zählt der späteste Reset.
- **Empfehlung je Stufe** (vom Benutzer freigegeben, 23.12.2026): Familie `helium` für alle drei Stufen, Denkaufwand `low` (mechanisch), `medium` (standard), `high` (heikel). Der Aufwand gilt nur für Stationen ohne eigene Angabe. Grundlage: Google nennt Helium das Modell für häufige Coding-Arbeit, das Hydrogens Spitzenwert mit weniger Ausgabe-Tokens erreicht; Verbrauchsfaktoren je Modell nennt Google nicht.
- **Version ohne eigenen Download:** die neueste steht im Manifest des Installers, installiert wird mit `agy update`. Der Exit-Code zählt nicht als Beleg: war die Version veraltet, gilt die Aktualisierung nur bei geänderter Version als gelungen.

## Hooks

- **Eine Datei pro Vorhaben.** Vor dem Start von `agy acp` ersetzt der Übersetzer `.agents/hooks.json` im Workspace über eine eigene Nachbardatei. Alle Sessions teilen die Datei. Ihr gesamter Inhalt gehört dem Verwalter. Ohne passende Hooks entfernt er sie. Ein umgeleiteter Ordner `.agents` bleibt unangetastet. Repositories unter `--add-dir` liefern nur Einstellungen. Für Projektgruppen gilt dieselbe [Freigabe wie bei Codex](079-betriebsart-je-session.md#hooks-unter-codex).
- **Aufrufe vor und nach dem Werkzeug.** Für `run_command` gelten die Shell-Hooks, für `write_file` und `edit_file` die passenden Datei-Hooks. Jeder passende Befehl läuft je Ereignis und Werkzeug einmal, bei einem `edit_file` mit mehreren Änderungen (`Edits`) je Änderung einmal; eine Sperre sperrt den ganzen Aufruf. Der Unterbefehl `gemini-hook` setzt den Aufruf ins Claude-Format um und startet den Befehl mit Git Bash. MCP und andere Werkzeuge bleiben außen vor.
- **Sperren.** Bei Exit 2, einer Sperre des Hooks, `ask` oder einem eigenen Eingabefehler liefert der Adapter vor dem Werkzeug `deny` mit Grund und Exit 0. [Antigravity ignoriert gescheiterte Hooks](https://antigravity.google/docs/hooks?tab=cli). Sein Zeitlimit liegt deshalb 15 Sekunden über dem des Hooks. Bei einem Fehler beim Einrichten oder fehlenden Freigaben startet die Session mit einem zusammengefassten Hinweis. Ein späterer Ausfall des Adapters kann eine Aktion ungeschützt lassen.
- **Nach dem Aufruf** bleiben Dateiänderungen bestehen. Für eine Meldung des Hooks nutzt der Adapter [`overwriteResult`](https://antigravity.google/docs/hooks?tab=cli) und hängt die Rückmeldung an die bisherige Werkzeugausgabe an. So bleiben auch die Ergebnisse früherer Hooks erhalten. Der Text geht an Gemini.
