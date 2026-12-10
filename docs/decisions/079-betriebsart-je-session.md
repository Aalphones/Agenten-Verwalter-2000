# 079 — Betriebsart je Session

**Status:** angenommen · **Datum:** 2026-11-30

## Kontext

Die Betriebsart (Claude, Claude Code + LM Studio, Autark, Codex) galt für die ganze App und wurde in den Einstellungen umgeschaltet (ADR 016, ADR 031). Damit konnten nicht zwei Sessions gleichzeitig mit verschiedenen Agenten arbeiten, und eine Umsetzung konnte nicht je Station ein anderes Konto nutzen. Die Analyse vom 30.11.2026 hat ergeben: Der Core merkt sich je laufendem Prozess schon Betriebsart und Backend; nur die Quelle der gewünschten Betriebsart ist global.

## Optionen

- **(a) Global in den Einstellungen wie bisher** — verworfen: zwei Agenten nebeneinander bleiben unmöglich.
- **(b) Je Session, die Einstellung bleibt als Notschalter für die ganze App** — verworfen: Zwei Quellen für dieselbe Frage; an der Session stünde etwas anderes, als tatsächlich startet.
- **(c) Je Session ohne App-weiten Schalter; die Einstellung ist nur noch die Vorgabe für neue Vorhaben** — gewählt.

## Entscheidung

Vorgaben des Benutzers:

- Kein Umschalten der Betriebsart mehr in den Einstellungen; Betriebsart und Modell wählt jede Session, einzelne Session und Station gleichermaßen.
- Modellmenü mit den Reitern Claude, Codex, Lokal; im Reiter Lokal ein Umschalter „Claude Code + LM Studio | Autark“, darunter die Modelle einmal.
- Der Reiter Codex erscheint nur, wenn Codex eingerichtet und nutzbar ist, der Reiter Lokal nur, wenn LM Studio tatsächlich läuft. Fehlt beides, gibt es keine Reiter.
- Die Betriebsart lässt sich nur vor dem Start ändern; danach nur das Modell innerhalb derselben Betriebsart.
- Der Plan schlägt Betriebsart und Modell je Station vor; der Benutzer korrigiert auf der Karte vor dem Start.
- Kontingent: die Schnellansicht zeigt nur Claude; geöffnet zeigt es Claude und, wenn eingerichtet, Codex.
- Der Verwalter baut das Anweisungspaket für Codex selbst aus derselben Quelle wie für Claude; die Kopierlösung in `setup.cmd` entfällt.
- „Nach Kontingent-Limit automatisch weiter“ gilt auch für Codex-Stationen.

Gesetzt in der Planung:

- **Der Begriff bleibt „Betriebsart“** mit den Werten `claude`, `claudeCodeLocal`, `standalone`, `codex` (`OperatingMode`). Der Reiter Lokal fasst die beiden LM-Studio-Betriebsarten zusammen.
- **„Vor dem Start“ heißt: die Session hat noch keinen Agenten-Verlauf** (`has_agent_history`). Genau dann geht beim Wechsel kein Verlauf verloren; Claude, Codex und Autark führen getrennte Verläufe (ADR 017, 031). Zusätzlich lehnt der Core den Wechsel ab, solange der Agent arbeitet: `has_agent_history` wird erst mit seiner Bereit-Meldung wahr, ein Wechsel dazwischen verlöre den entstehenden Verlauf.
- **Bestehende Sessions bekommen die bisherige globale Betriebsart und das globale lokale Modell** (Migration 025): Für laufende Arbeit ändert sich nichts.
- **Weitere Sessions eines Vorhabens und Stationen ohne Plan-Wert erben** Betriebsart und Modelle der Session mit der höchsten Nummer.
- **„Codex nutzbar“** heißt: `codex.exe` gefunden und ein ChatGPT-Konto angemeldet. Geprüft beim App-Start im Hintergrund und nach jeder Änderung am Codex-Konto, mit Zwischenspeicher.
- **„LM Studio läuft“** heißt: `GET /api/v0/models` antwortet mit einer lesbaren Liste. Geprüft, wenn ein Modellmenü öffnet, höchstens alle 30 s; ein geladenes Modell braucht nur die Wahl, nicht der Reiter.
- **Fehlt die gewählte Betriebsart** (Codex abgemeldet, LM Studio aus), zeigt das Menü einen Hinweis, der Chip der Station ist gelb, die Station startet erst nach einem Wechsel; eine gestartete Session meldet den Fehler beim Senden.
- **Hilfsaufrufe** (TL;DR, Retro, Commit-Vorschlag, Ordnung des Review-Berichts) laufen in der Betriebsart der Session, um die es geht; wo nur ein Vorhaben bekannt ist, in der seiner zuletzt aktiven Session. Nebenfragen gibt es weiter nur für Claude und Claude Code + LM Studio.
  - **Nachtrag 2026-12-10:** Hilfsaufrufe einer Codex-Session laufen über `claude.exe` (Haiku, Claude-Kontingent), nicht mehr über Codex; sie endeten am Codex-Limit der Session. Nur ohne gefundene `claude.exe` läuft der Hilfslauf über Codex wie bisher. Ist Claude gefunden, aber nicht angemeldet, gibt es keinen Rückfall auf Codex; der Fehlersatz der Kommandozeile erscheint wie bei jeder Claude-Session. Sessions in „Claude Code + LM Studio“ und „Autark“ bleiben lokal.
- **Freigaben für MCP-Aufrufe unter Codex:** Werkzeuge des Verwalters ohne Rückfrage; andere Server im Modus Auto ohne Rückfrage, sonst als Rückfrage-Karte.
- **Einstellungen:** „Betriebsart“ und „Lokales Modell“ entfallen als Zeilen. „Standardmodell“ bekommt das Modellmenü und gilt samt Betriebsart für neue Vorhaben. Die Schlüssel in der Tabelle `settings` bleiben.
- **Konto-Anmeldung und Claude-Update** sind in jeder Lage erlaubt; die Sperre in „Autark“ entfällt mit der globalen Betriebsart.
- **Hooks unter Codex** nur, wenn eine Probe zeigt, dass Codex einen Hook vor Shell-Befehlen auslöst und blockieren kann; sonst hält diese Entscheidung die Lücke fest.
- **Planungs-Skill:** Die Betriebsart einer Station setzt der Planer nur, wenn der Benutzer sie in der Planung genannt hat; sonst erbt die Station.

## Betriebsart an der Session

- Betriebsart und lokales Modell sind Felder der Session (`sessions.operating_mode`, `sessions.local_model`). Jeder Agent-Start liest sie von dort (`agent_backend_for`); LM Studio wird weiter ohne Session-Sperre gefragt.
- Der Neustart-Vergleich bleibt: Ein ruhender Agent startet beim nächsten Senden neu, wenn Betriebsart oder Backend vom laufenden Prozess abweichen.
- Der Core lehnt den Wechsel der Betriebsart ab, sobald die Session einen Verlauf hat. Das lokale Modell lässt sich immer ändern.
- Ein unbekannter gespeicherter Wert wird als `claude` gelesen, damit die Session ladbar bleibt.

## Hilfsaufrufe, Kontingent, Verfügbarkeit

- **Ein Einmal-Aufruf gehört immer zu einer Session** (`print_program(app, session_id)`): Sie bestimmt Betriebsart, Codex-Modell und lokales Modell. Wo ein Lauf mehrere Sessions bearbeitet (Retro, fehlende Session-TL;DRs vor dem Vorhaben-TL;DR), bekommt jede Session ihr eigenes Programm. So geht der Verlauf einer autarken Session nicht allein deshalb an Anthropic, weil nebenan eine Claude-Session zuletzt aktiv war.
- **Die Ordnung des Review-Berichts** läuft in der Betriebsart der letzten Station der Phase, deren Session noch geladen ist, sonst der zuletzt aktiven Session des Vorhabens.
- **Zwei Kontingente mit je eigenem Zwischenspeicher.** Weil beide nebeneinander gelten, wird beim Wechsel einer Betriebsart nichts mehr geleert. Abgerufen wird immer nur das verlangte; das `rate_limit_event` einer Claude-Antwort ändert nur das Claude-Kontingent. Das Codex-Kontingent steht nur in der Übersicht, solange Codex nutzbar ist.
- **Verfügbarkeit liegt in einem eigenen Zwischenspeicher** (`agents/availability.rs`), weil ein Modellmenü beim Öffnen nicht auf einen `codex app-server` warten soll. Jeder gelesene Codex-Kontostand wird direkt übernommen, statt dafür einen zweiten Hilfsprozess zu starten. LM Studio wird ohne Sperre gefragt; als laufend zählt nur eine Antwort mit Status 200 und lesbarer Liste.

## Anweisungspaket für Codex

- **Eine Quelle für beide Agenten.** Der Übersetzer baut `developerInstructions` mit den Bausteinen des autarken Agenten, bei `thread/start` und bei `thread/resume` neu. Reihenfolge: Ausgabestil, Skill-Liste, Anweisungsdateien (`CLAUDE.md` samt `@`-Einbindungen, `standalone::memory::collect`), `AGENTS.md` der Repositories (über 32 KiB nur der Hinweis, sie zu lesen), Hinweis zum Fragewerkzeug, Hinweis zu den Werkzeugen, Zusatz des Verwalters. Grundregeln und Umgebung des autarken Agenten gehen nicht mit: die bringt Codex selbst mit.
- **Die Skill-Liste nennt je Skill den Pfad seiner Datei.** Codex hat kein Werkzeug `Skill`; das Modell liest die Datei selbst.
- **Ein getipptes `/name` geht immer als gerenderter Text**, Skill wie Befehl. Der Übersetzer schickt keinen `skill`-Eintrag mehr und hängt damit nicht mehr an einer Kopie der Skills unter `~/.codex/skills`.
- **Stationen bekommen den Ausgabestil `station` wie bei Claude.** Der Verwalter hängt `--settings {"outputStyle":"station"}` an, sobald der Stil installiert ist; der Übersetzer liest `outputStyle` daraus, und der genannte Stil ersetzt den aus den Einstellungsdateien. Unlesbares JSON gilt als nicht angegeben.
- **Der Verwalter kürzt das Paket nicht.** Probe vom 30.11.2026 (`codex-cli 0.169.0-alpha.11.1`, `gpt-6-luna`): 61 648 Bytes stehen im gespeicherten Verlauf des Threads byte-genau und vollständig in einer `developer`-Nachricht; fünf über die Länge verteilte Prüfmarken nannte das Modell alle. Größere Pakete sind nicht geprüft.
- **Codex legt eigene Vorgaben dahinter:** seinen Skill-Katalog aus `~/.codex/skills` und `~/.codex/AGENTS.md`. Solange die Kopien aus `setup.cmd` dort liegen, stehen Skills doppelt in den Vorgaben, und die Datei verlangt auch in Stationen den Stil des Benutzers.
- **Nachtrag 2026-12-10: Hinweis zu den Werkzeugen** (`TOOLS_NOTE`, Abschnitt „Tools in this environment“, direkt hinter dem Hinweis zum Fragewerkzeug). Anlass: Codex-Sessions des Vorhabens Tresor folgten Anweisungen, die Read, Grep und Hooks von Claude nennen, und fielen auf `rg` (nicht installiert), ganze Dateien in der Shell und falsche `vault_get`-Pfade herein. Der Hinweis übersetzt die Claude-Werkzeuge in PowerShell und `apply_patch`, nennt die Kürzung langer Ausgaben, die Reichweite der Hooks und die Grenzen von Wissensordner und Git.
  - **Gemessen, nicht geschätzt:** Codex kürzt Shell-Ausgaben selbst bei 10 000 Tokens (Rollouts: Originale mit 26 551, 12 651 und 19 688 Tokens behielten genau 10 000), mit der Warnung `truncated output (original token count: N)` und der Marke `…N tokens truncated…` in der Mitte. Die 30 000 Zeichen aus der Retro gehören der Anzeige des Verwalters (`standalone::tools::shortened`), nicht Codex; der Hinweis nennt deshalb die 10 000 Tokens.
  - **Probe mit `codex exec` (`codex-cli 0.173.0-alpha.4.1`, Sandbox `workspace-write`):** Ein Lesezugriff auf zwei Dateien des Wissensordners des Benutzers scheiterte bei beiden mit „Zugriff verweigert“, danach „Pfad nicht gefunden“. Wahrscheinliche Ursache: der Unterordner `topics` ist eine Junction auf ein Cloud-Laufwerk, das die Sandbox nicht durchlässt; nur die Verknüpfung ist belegt, die Ursache im Sandbox-Code nicht. Der Hinweis nennt deshalb den Wissensordner als möglicherweise unlesbar und verbietet Wiederholungen und Umwege. Skills unter dem Skill-Ordner sind einfache Ordner und gelten als lesbar (nicht in der Sandbox gelesen).
  - **Schreibende Git-Befehle scheitern** im Test-Repository mit `Unable to create '…/.git/index.lock': Permission denied` (`git add`; `.git` ist in der Sandbox schreibgeschützt). `codex exec` erzwingt `approval: never`, die Rückfrage-Möglichkeit ist dort also nicht prüfbar; die Sessions des Verwalters laufen mit `untrusted` bzw. `on-request` (`codex/policy.rs`), der Hinweis rät deshalb zur Freigabe-Anfrage. 🟡 In einer Verwalter-Session nicht erprobt.

## MCP unter Codex

- **Codex verbindet die Server selbst.** Der Übersetzer gibt ihm bei `thread/start` und `thread/resume` als `config.mcp_servers`, was der autarke Agent für denselben Arbeitsordner liest: `~/.claude.json`, die Dateien aus `--mcp-config` (darin die `.mcp.json` der Repositories) samt den Einstellungsdateien. stdio geht als `{ command, args, env }`, HTTP als `{ url, http_headers }`; was Codex so nicht ausdrücken kann, fehlt und steht in `/mcp` als fehlgeschlagen. Codex schreibt `config` nicht in den gespeicherten Verlauf des Threads, die Zugangsdaten aus `env` und Headern bleiben dort also nicht liegen.
- **Der Zugang des Verwalters ([ADR 046](046-mcp-zugang.md)) kommt mit.** Seine Datei nennt der Verwalter dem Übersetzer in der Umgebung (`VERWALTER_CODEX_MCP_ACCESS`). Sie wird vor allen anderen gelesen: Ein Server `verwalter` aus der `.mcp.json` eines Repositories kann den Zugang so nicht ersetzen — er liefe sonst wie dieser ohne Rückfrage.
- **Abgeschaltet ist, was eine von drei Listen nennt:** die eigene des autarken Agenten, `disabledMcpServers` des Arbeitsordners in `~/.claude.json` (dorthin schreibt das Umschalten ohne laufenden Agenten) und „überall aus“. Die letzte gibt der Verwalter als Umgebungsvariable mit (`VERWALTER_CODEX_MCP_OFF`); für einen Codex-Start schreibt er nichts in `~/.claude.json`.
- **Freigaben.** Codex fragt je Aufruf über `mcpServer/elicitation/request`. Werkzeuge des Zugangs (nur wenn der Verwalter ihn mitgegeben hat) und im Modus Auto alle MCP-Werkzeuge laufen ohne Rückfrage, sonst kommt eine Rückfrage-Karte mit dem Werkzeugnamen `mcp__<Server>__<Werkzeug>`. Jede andere Elicitation lehnt der Übersetzer ab. Mit `approvalPolicy: never` lehnte Codex MCP-Aufrufe selbst ab; der Übersetzer setzt nur `untrusted` oder `on-request`.
- **`/mcp`** zeigt Name, Konfiguration ohne Zugangsdaten und den Stand aus `mcpServer/startupStatus/updated`. Schalten, neu Verbinden und Anmelden antworten „In Codex nicht verfügbar.“ Codex meldet beim Start keine Werkzeugnamen, ein verbundener Server steht deshalb mit „0 Werkzeuge“ da.
- **Wie bei Claude:** Codex-Sessions haben einen MCP-Fingerabdruck, eine geänderte Konfiguration startet einen ruhenden Agenten neu. Codex-Stationen bekommen den Hinweis auf die Werkzeuge des Verwalters und, bei eingeschaltetem Review-Bericht, dessen Anleitung. Die schlanke Werkzeugliste bleibt Claude-Stationen.
- **Grenze beim Review-Bericht:** `report_note` ohne `at` findet den letzten Edit nur in `fileChange`-Elementen. Codex ändert Dateien meist über Shell-Befehle ([Schnittstelle](../knowledge/codex-app-server.md#eigenheiten)); in Codex-Stationen kann die Notiz dann an einer älteren Stelle landen oder `at` verlangen.
- **Probe vom 30.11.2026** (`codex-cli 0.169.0-alpha.11.1`, Skript `codex-probe.cjs` bei den Artefakten des Plans „Modellwahl je Session“): Der Zugang (HTTP) und ein stdio-Server aus `~/.claude.json` kamen auf `ready`; stdio wird deshalb übergeben. `artifact_list` und das Werkzeug eines stdio-Testservers liefen nach angenommener Freigabe durch. Ein fehlendes Programm oder eine unerreichbare Adresse lassen den Thread starten, nur der Server steht auf `failed`. Namen außerhalb von `^[a-zA-Z0-9_:@/.-]+$` (Leerzeichen, Umlaut) meldet Codex ebenfalls als `failed`, ohne die Session zu stören; der Übersetzer filtert sie deshalb nicht. Aus der App ist noch keine Codex-Session mit MCP-Servern gelaufen.

## Hooks unter Codex

Die Probe vom 01.12.2026 (`codex-cli 0.169.0-alpha.11.1`) hat alle drei Bedingungen der Abbruchregel erfüllt: Ein über `thread/start.config` gesetzter Hook feuert für einen Shell-Befehl, seine Eingabe enthält den Befehl, und sein Ergebnis verhindert ihn. Format, Vertrauen und Fallen stehen in der [Schnittstelle](../knowledge/codex-app-server.md#hooks).

- **Je Claude-Hook ein Codex-Hook.** Angemeldet wird jeder `PreToolUse`-Hook aus den Benutzer-Einstellungen oder einer freigegebenen Projekt-Gruppe, dessen Matcher `Bash` oder `PowerShell` trifft (auch `*`, leer, `.*`); ein Befehl, der in mehreren Gruppen steht, zählt einmal. Codex ruft dafür `verwalter.exe codex-hook <Befehl in Base64> <Zeitlimit>` auf. Der Aufruf gibt dem Claude-Hook die Eingabe im Claude-Format und führt ihn wie der autarke Agent mit Git Bash aus. `tool_name` ist unter Windows `PowerShell` (die Shell, in der der Befehl läuft), obwohl Codex selbst `Bash` meldet.
- **Vertrauen nur für den Thread.** Codex führt unbestätigte Hooks nicht aus. Der Übersetzer holt die Hashes über einen kurzlebigen Hilfs-Thread (`hooks/list`) und gibt dem echten Thread `config.hooks.state` mit, nur für die selbst erzeugten Befehlszeilen. Verworfen: das Vertrauen in `config.toml` schreiben (dauerhafte Änderung an der Konfiguration des Benutzers) und `--dangerously-bypass-hook-trust` (gäbe auch Hooks aus Repositories und Plugins frei).
- **Greifen die Hooks nicht, läuft die Session trotzdem** (gesetzt in der Umsetzung, wie bei einem kaputten Hook unter Claude). Scheitert die Anmeldung, führt Codex nicht alle Hooks (z. B. `[features] hooks = false`) oder meldet es einen davon als gescheitert, steht ein „Hinweis des Verwalters“ im Chat. Mit abgeschalteten Hooks (`features.hooks=false`) ist der Hinweis an einem Probelauf belegt; die gescheiterte Anmeldung und der gemeldete Fehlschlag sind nur am Code belegt.
- **Antworten vor dem Aufruf.** Bei `deny`, `decision: "block"`, Exit 2 oder `ask` sperrt der Übersetzer über JSON mit Exit 0. Antworten mit `updatedInput` und `additionalContext` verwirft er wie der autarke Agent.
- **Dateiänderungen.** Vor und nach `apply_patch` erhalten passende Hooks je Datei den absoluten Pfad und die Eingabe für `Write`, `Edit` oder `MultiEdit`. Bei einer Verschiebung zählt der Zielpfad als `Write`. Ein unlesbarer Patch, ein ausgeschöpftes Zeitlimit oder eine Sperre vor der Änderung blockiert den ganzen Patch. Alle Dateien teilen das Zeitlimit. Nach der Änderung erreicht `systemMessage` den Chat und Exit 2 das Modell.
- **Abweichungen im Verhalten.** `guard-master-git.sh` warnt unter Claude bei Bash nur und sperrt sonst; unter Codex sieht er `PowerShell` und sperrt bei beschädigtem Master-Repo jeden Befehl, der es nennt, auch einen zur Reparatur. `nudge-claim-evidence.sh` bleibt ohne Wirkung (reagiert auf `Bash`, antwortet mit `additionalContext`). Der Umschreiber hinter `guard-shell-grep.sh` (`updatedInput`) ändert nichts. `session_id` ist die Thread-ID von Codex, `transcript_path` dessen Verlaufsdatei in eigenem Format.
- **Freigabe für Projekt-Hooks.** Für Codex gelten Gruppen aus `~/.claude/settings.json` und `settings.local.json` automatisch. Eine Projektgruppe genehmigt der Benutzer in `~/.claude/verwalter-hook-freigaben.json`. Die Datei enthält ein JSON-Array. Je Eintrag enthält `file` den absoluten Pfad der Projekt-Einstellungsdatei, `event` den Ereignisnamen und `group` eine vollständige Kopie des Gruppenobjekts mit `matcher` und `hooks`. Beim Start und Fortsetzen vergleicht der Verwalter die Werte. Jede Änderung der Gruppe erfordert eine neue Freigabe. Die Freigabe gilt für den Befehl einschließlich der von ihm aufgerufenen Skripte. Zum Widerrufen den Eintrag entfernen und die Session neu starten.
- **Reichweite.** Shell-Aufrufe und Dateiänderungen über `apply_patch` lösen Hooks aus. MCP, Websuche, `Skill`, Lesezugriffe und `write_stdin` bleiben außerhalb dieser Prüfung.
- **Weitere Grenzen:** Der Druckmodus (Hilfsaufrufe) bekommt keine Hooks. Ein gesperrter Befehl erscheint nicht als Zeile im Chat, nur das Modell nennt die Sperre. Geprobt ist nur Windows; die Befehlszeile für macOS und Linux ist ungeprüft. Mit den fünf Hooks oben dauert jeder Shell-Befehl rund 1,1 s länger (gemessen, sie laufen nebeneinander).
- **Probe des Übersetzers** (Entwicklungs-Bau, im PE-Kopf wie der Release-Bau auf „GUI“ gestellt, neuer und fortgesetzter Thread): Ein Testhook mit Exit 2 sperrte `git --version`, `guard-shell-grep.sh` sperrte `echo eins && echo zwei`, `Get-Date` lief; Umlaute im Sperrgrund kamen unverändert an; `config.toml` blieb unverändert. Aus der App ist noch keine Codex-Session mit Hooks gelaufen.

## Stationen

- **Eine Station kann ihre Betriebsart planen** (`operating_mode`, in den Werkzeugen optional; erweitert [ADR 057](057-modell-und-aufwand-der-station.md)). `model` gilt für diese Betriebsart und liegt in ihrer Spalte (`model`, `codex_model`, `local_model`). Ohne `operating_mode` ist `model` ein Claude-Name, und die Station erbt die Betriebsart der Session mit der höchsten Nummer. Erbt sie so Codex oder eine lokale Betriebsart, wirkt das Claude-Modell nicht.
- **Geprüft wird beim Schreiben.** `codex` wird abgewiesen, wenn Codex nicht nutzbar ist. Eine Codex-Kennung muss in der Modellliste von Codex stehen; ist die Liste nicht abrufbar, gilt jede nicht leere. Eine Kennung für LM Studio muss nur nicht leer sein: das Modell darf erst vor dem Start geladen werden.
- **Geprüft wird noch einmal vor dem Start, und zwar die wirksame Betriebsart** (die eigene, sonst die geerbte): Codex nutzbar bzw. LM Studio erreichbar und Modell geladen. Sonst startet nichts, die Station bleibt bereit, und es entsteht keine leere Session. „Codex nutzbar“ ist der zwischengespeicherte Stand; direkt nach dem App-Start kann er noch fehlen.
- **Reihenfolge auf der frischen Session, vor der ersten Nachricht:** Betriebsart, Modelle, Denkaufwand (nur Claude und Codex). Fix-Runden erben alle Plan-Werte wie bisher das Modell.
- **`implementation_set_station_plan` setzt alle Plan-Werte zusammen** (`operating_mode`, `model`, `codex_model`, `local_model`, `effort`); die Regeln aus ADR 057 gelten unverändert.
- **Nachtrag 2026-12-10: Der Planer setzt für Codex-Stationen `model` und `effort` ausdrücklich.** Der Planer-Skill des Benutzers verlangt beide Felder, sobald eine Station `operating_mode: codex` trägt (`model`: genannte Kennung, sonst die der letzten Codex-Station, sonst Rückfrage; `effort`: genannter Wert, sonst aus dem Rating `mechanisch` → `low`, `standard` → `medium`, `heikel` → `high`). Ohne beide läuft die Station mit dem Standardmodell von Codex, und Retro und Verbrauch können sie nicht benennen. Das Planer-Werkzeug `implementation_create` kennt dafür nur `model`; `codex_model` ist die Spalte dahinter.

## Weiter nach dem Kontingent-Limit unter Codex

- **[ADR 063](063-weiter-nach-kontingent.md) gilt auch für Codex**, mit derselben Einstellung, Wartezeit, Bremse und Anzeige. Der Verwalter bekommt dafür keinen zweiten Weg: der Übersetzer schreibt vor die Fehlerzeile eines am Limit gescheiterten Turns dieselbe Zeile `rate_limit_event` (Status `rejected`) wie die Claude-Kommandozeile und beginnt den Fehlersatz mit „Codex usage limit reached:“. Die Kontingent-Warnung und der Zwischenspeicher des Claude-Kontingents bleiben Claude vorbehalten.
- **Erkannt wird am Fehlercode des Turns** (`turn.error.codexErrorInfo`): `usageLimitExceeded` und `rateLimitExceeded`. Jeder andere Fehler bleibt „Fehler vom Agenten“.
- **Eine Reset-Zeit gibt es nur beim aufgebrauchten Kontingent** (`usageLimitExceeded`): die des vollsten Fensters aus `account/rateLimits/updated`, bei gleich vollen die spätere. `rateLimitExceeded` ist laut Codex-Quelltext (`rust-v0.169.0-alpha.11`) eine kurze Drosselung innerhalb des Antwortstroms (`rate_limit_exceeded`, `slow_down`); die Fenster sagen nichts darüber, wann sie endet, und ein Fenster läuft bis zu 30 Tage. Deshalb wartet die Session dort 15 Minuten (Entscheidung des Benutzers vom 01.12.2026; der Plan hatte auch hier das vollste Fenster vorgesehen). Ohne Reset-Zeit erkennt der Verwalter den Stopp nur am Wortlaut des Fehlersatzes.
- **Grenzen:** `usageLimitExceeded` meldet Codex auch, wenn Warten nichts ändert (Kontingent eines API-Kontos aufgebraucht, Codex nicht im Tarif). Dort greift nur die Bremse nach 8 Versuchen. Nachgestellt ist der Weg mit `codex-limit-probe` und dem Zeilen-Übersetzer des Verwalters; an einem echten Codex-Limit ist er nicht gelaufen.

## Oberfläche

Verbindlicher Entwurf: [entwurf-modellwahl.html](../archive/2026-12/2026-11-30_modellwahl-je-session/artifacts/entwurf-modellwahl.html). Ein Modellmenü (`ModelPicker`) dient Eingabeleiste, „Neues Vorhaben“, Station und Standardmodell.

- **Der Chip der Station** zeigt Betriebsart, Modell und Aufwand; gestrichelt steht er für den Plan. Vor dem Start ändert das Menü den Plan der Station, danach nur das Modell der Session (mit „Auf Plan zurücksetzen“, solange die Betriebsart dafür erreichbar ist). Eine Station ohne Plan-Werte zeigt das Erbe, also die Werte der Session mit der höchsten Nummer; gibt es noch keine Session, hat sie keinen Chip. Eine fertige Station zeigt ihn neutral.
- **Fehlt die geplante Betriebsart**, nennt die ungestartete Station das statt ihres Zustands in einem Warnsatz, die Karte und der Chip sind gelb und „Jetzt starten“ ist gesperrt. Das gilt nur für Stationen im Zustand wartet, bereit oder Countdown, die der Benutzer nicht selbst erledigt.
- **Einstellungen:** Die Zeile „Standardmodell“ zeigt „Betriebsart · Modell“ und öffnet dasselbe Menü. Das Menü speichert zuerst das Modell, dann die Betriebsart. Zeilen, die vorher an der Betriebsart hingen (Claude-Konto, Claude-Version, „Automatisch zusammenfassen“), sind immer sichtbar. Die Auswahl hat in der schmalsten Fensterbreite wenig Platz: der Wert kann abgeschnitten sein, der Tooltip nennt ihn voll.
- **Kontingent:** Der Knopf in der Seitenleiste steht immer und zeigt wie bisher das Claude-Fenster. Das geöffnete Fenster hat je einen Abschnitt für Claude und, wenn Codex nutzbar ist, für Codex, jeweils mit eigenem „Aktualisieren“. „Stand“ nennt den älteren der beiden Abrufe.
- **Denkaufwand:** Lokale Modelle haben keinen; das Menü und das `/`-Menü zeigen dann die Zeile „entfällt bei lokalen Modellen“ statt der Punkte.
- **Schmale Fläche:** Ist die Hauptfläche höchstens 520 px breit, füllt das Menü der Station die Karte, statt nach links aus dem Fenster zu ragen.

## Konsequenzen

- **Es gibt keinen App-weiten Schalter „nichts geht an Anthropic“ mehr.** Wer das will, achtet darauf je Session.
- **Das Vorhaben-TL;DR läuft in der Betriebsart der zuletzt aktiven Session und bekommt die Zusammenfassungen aller Sessions.** Ist das eine Claude- oder Codex-Session, gehen so auch die Zusammenfassungen lokaler Sessions an deren Anbieter.
- **Nachtrag 2026-12-10: Hilfsläufe einer Codex-Session gehen an Anthropic** (Haiku, zählt aufs Claude-Kontingent), solange eine `claude.exe` gefunden wird; der Verlauf einer Codex-Session verlässt damit die Codex-Seite. Lokale Sessions bleiben lokal.
- Der Wechsel der Betriebsart geht nur vor dem Start; der frühere Wechsel mitten in einer Claude-Session auf LM Studio (ADR 016) entfällt.
- Ersetzt den Punkt „Global in den Einstellungen, nicht je Session“ von [ADR 016](016-betriebsarten-und-lokales-modell.md) und den Punkt „Betriebsart global“ von [ADR 031](031-codex.md).
- **Die Einstellung ist nur noch der Standard für neue Vorhaben.** Nichts im Core und in der Oberfläche wählt das Programm eines Agenten danach; gelesen wird sie nur beim Anlegen eines Vorhabens (`NewSession`). `Settings` und `SettingsChange` heißen deshalb `default_operating_mode`/`default_local_model` bzw. `DefaultOperatingMode`/`DefaultLocalModel`; die Schlüssel in der Tabelle `settings` heißen weiter `operating_mode` und `local_model`, damit keine Migration nötig ist.
- Das `/`-Menü zeigt beim Denkaufwand unter Codex nur die Stufen, die das Codex-Modell der Session anbietet (wie das Modellmenü).
