# Phase 5 — Hooks

Die `PreToolUse`- und `PostToolUse`-Hooks des Benutzers aus den Claude-Einstellungen gelten auch in Gemini-Sessions.

## Kontext

- [artifacts/agy-acp-messung.md](artifacts/agy-acp-messung.md), Abschnitt „Anweisungen und Hooks“; Doku: `https://antigravity.google/docs/hooks?tab=cli`.
- ADR 079, Abschnitt „Hooks unter Codex“; `codex/hook_adapter.rs`, `codex/hook_registration.rs`, `standalone/hooks.rs` (`load_codex`, `shell_hooks`, `edit_hooks`, `run_edit`).
- Der Arbeitsordner einer Session ist der Workspace des Vorhabens, kein Repository. Dort darf der Verwalter `.agents/hooks.json` anlegen, ohne ein Repository zu verändern.

## Erster Schritt: Messung

Vor jedem weiteren Code: Release-Bau der exe (`pnpm tauri build --no-bundle`), dann `cmd.exe /d /s /c ""<verwalter.exe>" codex-hook <Base64 eines Hooks, der 2 s schläft und sperrt> 10 | findstr "^""` mit JSON auf stdin. Erwartet: Die Antwort kommt nach rund 2 s an. Kommt sie nicht an, die Phase anhalten und dem Benutzer die Wahl vorlegen: Hilfsprogramm mit Konsole oder Gemini ohne Hooks.

## Entscheidungen

- **Datei:** Der Übersetzer schreibt vor `session/new` und `session/resume` die Datei `<Workspace>\.agents\hooks.json` neu. Der Inhalt gehört ganz dem Verwalter, ein Schlüssel `verwalter`. Ohne passende Hooks wird die Datei entfernt. Mehrere Sessions eines Vorhabens teilen den Workspace und damit denselben Inhalt; geschrieben wird über eine Nachbardatei und Umbenennen.
- **Befehlszeile:** `"<verwalter.exe>" gemini-hook <Base64> <Sekunden> <Werkzeuge> | findstr "^"`. Der Hook-Befehl reist als Base64, die Antwort als reines ASCII-JSON.
- **Matcher:** `^run_command$` für Shell-Hooks, `^(write_file|edit_file)$` für Datei-Hooks. Zeitlimit wie `codex_timeout`.
- **Eingabe für den Claude-Hook:** `run_command` → `PowerShell` mit `command`; `write_file` → `Write` mit `file_path` und `content`; `edit_file` → `Edit` mit `file_path`, `old_string`, `new_string`; `session_id` = `conversationId`.
- **Antwort:** sperren mit `{"decision":"deny","reason":"…"}` und Exit 0; `ask` wird zur Sperre mit dem Satz aus `ASK_REASON`, „Codex“ durch „Gemini“ ersetzt. Zulassen: `{}`.
- **Eigener Fehler des Adapters sperrt**, bei Shell- wie bei Datei-Hooks: `agy` lässt einen gescheiterten Hook sonst durch.
- **`PostToolUse`:** Der Hook läuft, seine Wirkung auf Dateien gilt. Eine Rückmeldung an das Modell gibt es nur, wenn die Doku dafür ein Feld nennt; sonst steht die Grenze in ADR 103.
- **Freigabe von Projekt-Hooks** wie bei Codex über `~/.claude/verwalter-hook-freigaben.json`.
- **Greifen sie nicht** (Datei nicht schreibbar, Programm nicht gefunden), läuft die Session weiter und der „Hinweis des Verwalters“ erscheint einmal im Chat.

## Abnahmekriterien

1. Die Messung oben ist belegt.
2. Mit `gemini-probe` und dem Release-Bau: Ein Testhook mit Exit 2 sperrt einen Befehl, ein zweiter sperrt `edit_file` auf einen bestimmten Pfad, ein dritter Befehl läuft; Umlaute im Grund kommen an.
3. `guard-shell-grep.sh` aus den Einstellungen des Benutzers sperrt denselben Befehl wie unter Codex.
4. Ein ungültiges Base64-Argument sperrt mit Begründung.
5. Kein Repository enthält nach dem Lauf eine neue Datei (`git status`).

## Checkliste

- [x] Gemeinsamen Teil des Adapters nach `translator/hooks.rs` ziehen; `gemini/hook_adapter.rs`, `gemini/hook_file.rs`, Unterbefehl in `main.rs`.
- [x] `load_codex` in `load_translator` umbenennen.
- [x] ADR 103 „Hooks“, `docs/knowledge/agy-acp.md`, Code-Map.
- [x] `scripts/check.ps1`.

## Report-Back

**Messung vor der Umsetzung.** `pnpm tauri build --no-bundle` erzeugte die fensterlose Release-exe. Über `cmd.exe /d /s /c`, `codex-hook` mit zehn Sekunden Zeitlimit, JSON auf stdin und `| findstr "^"` lieferte der Hook nach zwei Sekunden Schlaf und Exit 2 nach insgesamt 2 296 ms `permissionDecision: "deny"` mit `MESSUNG_GESPERRT`. Die Pipeline endete mit Exit 0. Ein Konsolenprogramm war nicht nötig.

**Wirkung.** Vor einem neuen und einem fortgesetzten Verlauf schreibt der Übersetzer die passenden Benutzer-Hooks und genehmigten Projektgruppen in den Workspace. Bei fehlenden Freigaben oder Einrichtungsfehlern erscheint ein gemeinsamer Hinweis. Der Adapter sperrt eigene Fehler über die JSON-Antwort. Rückmeldungen nach einem Aufruf ergänzt er über `overwriteResult` ([ADR 103](../../../decisions/103-neutrales-agenten-modell.md#hooks)).

**Release-Probe.** Vier Nachrichten mit `gemini-probe`, `agy` 1.6.3, `gemini-helium` und `low` bei 73,2 % Wochenrest vor der Probe. Der im Debug-Profil gebaute Probentreiber startete eine per Hash verglichene Kopie der Release-exe im Scratchpad. Nur dort lagen Prüfeinstellungen und Testdatei.

| Aufruf | Beobachtung |
|---|---|
| `Write-Output STOPP42` | Exit 2 des Hooks sperrte mit „Befehl gesperrt für Köln“. |
| `edit_file` für `geschuetzt.txt` | „Änderung für München gesperrt“. Der Hook bekam den absoluten Pfad, `vorher` und `nachher`. Die Datei enthielt danach weiter `vorher`. |
| `Write-Output FREI42` | Exit 0. Die Ausgabe enthielt `FREI42` und „Nachlauf geprüft“. Die vom Nachlauf geschriebene Datei enthielt genau diesen einen Aufruf. |
| `grep -r suchmarke geschuetzt.txt` | `guard-shell-grep.sh` sperrte. Der direkte Vergleich mit `codex-hook` ergab denselben Grund. |

Die Session-ID stimmte bei allen fünf protokollierten Hook-Aufrufen. Direkt am Release-Unterbefehl lieferten ungültiges Base64 für Shell und Datei, ein fehlendes Befehlsfeld und `ask` jeweils `deny` mit Grund und Exit 0. Ein reiner Edit-Hook ließ `write_file` durch, ein Write-Hook sperrte es.

**Ohne Modellnachricht.** Die Steueranfrage gelang bei einer blockierten Anlage von `.agents` und bei nicht genehmigter Projektgruppe mit je einem Hinweis. Ohne passende Hooks verschwand die alte Datei. Nach Freigabe und Fortsetzen war der Datei-Matcher mit 22 Sekunden für einen Hook mit sieben Sekunden Zeitlimit registriert. Anschließend wurde die Prüfung des Zielordners ergänzt. Mit und ohne konfigurierte Hooks blieb die Datei hinter einer Junction unverändert, die Session lief mit einem Hinweis weiter. Beim Fortsetzen im normalen Ordner blieb der freigegebene Hook registriert.

**Finaler Release-Bau.** Nach der Prüfung des Zielordners erzeugte `gemini-probe` mit einer Steueranfrage die Hook-Datei neu. Die darin registrierten Befehle lieferten bei lokaler Wiederholung der fünf Aufrufe über `cmd.exe` wieder beide Sperrgründe mit Umlauten, die Freigabe, die um den Nachlauf ergänzte Ausgabe und die Sperre des grep-Aufrufs. Insgesamt vier Modellnachrichten, danach 70,1 % Wochenrest.

**Prüfkette.** `scripts/check.ps1 -SkipFormat` endete mit `exit 0`. `cargo test --lib` meldete 85 bestanden und 0 fehlgeschlagen. `git status --untracked-files=all` zeigte als neue Dateien ausschließlich die beiden vorgesehenen Gemini-Module. Keine Einstellungsdatei und keine Probendatei landete im Repository.

**Grenzen.** 🟡 App nicht gestartet. Das Chatbild, die Ausführung unter anderen Betriebssystemen und gleichzeitige Starts im selben Workspace sind ungeprüft. Scheitert der Start des Adapters erst nach der Einrichtung, kann `agy` die Aktion durchlassen.
