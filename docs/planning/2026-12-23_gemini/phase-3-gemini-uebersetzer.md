# Phase 3 — Gemini-Übersetzer

`verwalter.exe gemini …` nimmt die Argumente der Claude-Kommandozeile entgegen, startet `agy acp` und übersetzt in beide Richtungen.

## Kontext

- [artifacts/agy-acp-messung.md](artifacts/agy-acp-messung.md) ganz lesen: Methoden, Felder, Werkzeugtabelle, Rechte.
- Vorbild: `codex/session.rs`, `codex/items.rs`, `codex/approvals.rs`, `agents/codex.rs`; Zeilen über `standalone::output`.
- `standalone::paths::existing_ticket_worktrees`, `memory/process_list.rs` (`is_orphan_image`), `memory/process_list_linux.rs` (`AGENT_NAMES`), `retention/purge.rs`, `error.rs` (`CodexNotFound`), `skills/builtin.rs`.
- Bis Phase 6 meldet niemand Gemini als nutzbar; die Oberfläche bietet es deshalb noch nicht an.

## Entscheidungen

- **Programm finden** (`agents/gemini.rs`, `find_agy`): `VERWALTER_GEMINI_PATH`, `agy.exe` im `PATH`, `%LOCALAPPDATA%\agy\bin\agy.exe`. Nichts gefunden → `CommandError::GeminiNotFound`: „Gemini nicht gefunden — installiere die Antigravity CLI (agy) oder setze VERWALTER_GEMINI_PATH.“
- **Start:** `agy acp` mit `AGY_CLI_DISABLE_AUTO_UPDATE=1`. Neue Session: `session/new`, sonst `session/resume` mit der gemerkten ID. `additionalDirectories` sind die `--add-dir`-Ordner. Danach Modell, Denkaufwand, Modus in dieser Reihenfolge setzen, das Modell bestimmt die möglichen Stufen.
- **Denkaufwand:** gleichnamig; bietet das Modell die Stufe nicht an, gilt die nächstniedrigere angebotene (`max` → `xhigh`).
- **Modi:** Manuell → `default`, Automatisch bearbeiten → `accept-edits`, Auto → `auto`, Planen → `plan`; `set_permission_mode` geht sofort als `session/set_mode` hinaus.
- **Freigaben ohne Karte:** erlaubt werden Werkzeuge des Servers `verwalter`; in `accept-edits` und `auto` außerdem `kind` `edit` und `read`, wenn der Pfad in einem vorhandenen Ticket-Worktree liegt. Im Modus Planen wird `kind` `edit` abgelehnt. Alles andere wird zur Karte, auch in `auto`: dort hat `agy` selbst entschieden, dass es fragt. Den Pfad vor dem Vergleich mit `paths::resolve` auflösen, damit `..` nicht aus dem Worktree herausführt.
- **Karten:** `execute` → `Bash` mit `command` und `description`; `edit` → `Edit` bzw. `Write`; MCP → `mcp__<Server>__<Werkzeug>`. Erlauben → `allow`, Ablehnen → `deny`.
- **Rückfragen:** `elicitation/create` mit `mode: "form"` → `AskUserQuestion`; Antwort `{ action: "accept", content: { q1: "<const>" } }`, freier Text in `q1_other`, abgelehnt → `{ action: "cancel" }`. Jede andere Elicitation → `cancel`.
- **Werkzeug-Zeilen:** Der Aufruf erscheint beim ersten Auftreten der `toolCallId`, das Ergebnis bei `completed` oder `failed`. Zuordnung nach der Tabelle der Messung: `run_command` → `Bash`, `write_file` → `Write`, `edit_file` → `Edit` (mehrere Stellen: je `diff`-Eintrag ein `Edit`), `read_file` → `Read`, `invoke_subagent` → `Agent`, `call_mcp_tool` und `mcp_<Server>_<Werkzeug>` → `mcp__…` (Server über die bekannten Namen, längster Treffer), `ask_question` bleibt still, jedes andere behält Namen und `rawInput`. Bei Befehlen fällt die Vorzeile von `agy` weg; `exit_code` ungleich 0 → `Exit code <n>` vorn und Fehler. Pfade `/C:/…` → `C:\…`.
- **Text:** Stücke sammeln und als ganzen Block ausgeben, sobald ein Werkzeug, ein Gedanke oder das Ende des Turns folgt.
- **Planen:** Schreibt `write_file` mit `ArtifactMetadata` den Plan, erscheint dessen `Content` zusätzlich als Text im Chat; die Datei liegt außerhalb des Vorhabens.
- **Abbrechen:** offene Freigaben mit `{ outcome: { outcome: "cancelled" } }` beantworten, `session/cancel` schicken, sofort `result_aborted` ausgeben; der nächste Turn beginnt erst nach der Antwort auf `session/prompt`.
- **Kein Zeitlimit für einen Turn.**
- **Kontext:** `used` und `size` aus `usage_update`; `get_context_usage` wie bei Codex mit der Kategorie „Verlauf“.
- **`/compact`** geht unverändert als Text an `agy`; das Ende des Turns gilt als Ende des Zusammenfassens (`compact_boundary` mit dem Tokenstand vorher und nachher).
- **PDF** geht als `resource` mit `application/pdf`, Bilder als `image`.

## Abnahmekriterien

1. Neue Probe `gemini-probe`: startet den Unterbefehl `gemini` in einem Scratchpad-Ordner, schickt die Nachrichten aus einer Datei, beantwortet Karten nach Vorgabe (`--allow`, `--deny`) und druckt die Zeilen mit Zeitstempel.
2. Mit der Probe belegt: Text, Befehl mit Exit-Code 0 und 3, Datei anlegen und ändern, Ablehnen, Rückfrage mit gewählter Option **und** mit freiem Text (der Agent nennt die Antwort), Abbrechen mit anschließender neuer Nachricht, Fortsetzen in einem zweiten Prozess, Bild.
3. Drei gleichzeitige Läufe derselben Nachricht mit 180 s Zeitlimit; Dauer je Lauf steht im Report-Back. Hängt einer, steht dort die letzte Meldung davor.
4. Unbekannte Meldungen und Anfragen beenden den Übersetzer nicht; eine unbekannte Anfrage bekommt `-32601`.
5. Ohne Anmeldung endet der Start mit dem Satz „Gemini ist nicht angemeldet — melde dich in den Einstellungen unter „Gemini-Konto“ an.“
6. Codex- und Claude-Start sind unverändert (Diff von `process.rs` und `start_process` gelesen).

## Checkliste

- [x] `OperatingMode::Gemini`, `TranslatorAgent::Gemini`; jede dadurch offene Verzweigung in Rust und TypeScript bewusst entscheiden, Vorgabe „wie Codex“.
- [x] `agents/gemini.rs`, `main.rs` (Unterbefehl), `lib.rs`, `error.rs`, `src/lib/labels.ts` (`GEMINI_NOT_FOUND_MESSAGE`).
- [x] `acp/`: `updates.rs` (Meldungen → Zeilen, mit einer Zuordnung der Werkzeugnamen als Parameter), `permissions.rs`, `questions.rs`.
- [x] `gemini/`: `mod.rs`, `session.rs` (Hauptschleife), `tools.rs` (Werkzeugnamen von `agy`), `options.rs` (Modell, Denkaufwand, Modus), `tokens.rs`.
- [x] `agy.exe` in `is_orphan_image` und `AGENT_NAMES`; Sitzungsdatei in `retention/purge.rs`; `GEMINI_COMMANDS = ["compact"]` in `skills/builtin.rs`; `side.rs` lehnt Nebenfragen ab.
- [x] Probe samt Zeile in `docs/probes.md`.
- [x] Messung nach `docs/knowledge/agy-acp.md` überführen, neue Messwerte ergänzen, Zeile in `docs/knowledge/INDEX.md`.
- [x] `scripts/check.ps1`, Code-Map, Glossar („Gemini“, „Übersetzer“).

## Report-Back

**Status complete.** `scripts/check.ps1` endete mit `exit 0`. Bei `cargo test --lib` bestanden alle 85 Tests. `pnpm bindings` erzeugte die Typen neu. `git diff --check` meldet das vom Generator geschriebene Leerzeichen am Zeilenende von `StationInput.ts` bei `operating_mode`. Der Generator setzt es auch im bisherigen Typ.

Der Unterbefehl `gemini` startet `agy acp`, merkt sich die ACP-Sitzung und übersetzt Chat, Werkzeugaufrufe, Freigaben, Rückfragen, Abbruch, Modus, Modell, Denkaufwand und Kontext. Gemini bleibt im Modellmenü und für Stationen gesperrt, bis Verfügbarkeit und Konto angebunden sind.

**Laufzeit mit agy 1.6.3 unter Windows.** Neun Nachrichten über `gemini-probe`, alle mit `gemini-helium` und `low`. `agy usage --json` meldete vor der ersten Nachricht 82,44 % und vor der neunten 75,68 % Wochenkontingent. Die Probe hält die Zuordnungsdatei im jeweiligen Scratchpad-Ordner. Die App wurde nicht gestartet.

- `Write-Output` lieferte „OK17“ mit Exitcode 0. `exit 3` ergab ein fehlerhaftes Werkzeugergebnis. Bei leerer Ausgabe fehlt die Überschrift „Command output“ von agy. Nach Korrektur und erneutem Lauf steht „Exit code 3“ genau einmal vor „No output from the command.“.
- Schreiben legte `farbe.txt` mit „rot“ an, Ändern ersetzte „rot“ durch „blau“. Sowohl das Werkzeug Lesen als auch die unabhängige Kontrolle der Datei zeigten „blau“.
- Der zweite Prozess übernahm 12 662 belegte Token und lehnte einen Befehl per Karte ab. Der Aufruf endete als Fehler, der Turn ohne weiteren Antworttext. Ein weiterer Prozess bestätigte den Wechsel zu `accept-edits`, fragte beim Befehl weiter nach und gab die Prüfmarke der ersten Nachricht korrekt wieder.
- Eine Karte mit zwei Fragen führte zur Antwort „A1: Blau“ (zweite Option) und „A2: Ulm“ (Freitext). Beim Abbruch an der offenen Befehlskarte kamen Karte und `aborted_streaming` bei 3,373 s. Die direkt folgende Nachricht mit dem 32-Pixel-Projektbild erhielt nach insgesamt 12,020 s eine Bildbeschreibung.
- Drei gleichzeitige Prozesse mit demselben Text lieferten alle „PARALLEL17“. Die Zeiten vom Start bis zur Ergebniszeile betrugen 3,250 s, 3,468 s und 3,314 s bei einer Frist von 180 s je Probe. Der Übersetzer selbst setzt dem Turn keine Frist.
- Ohne nutzbare Anmeldung in der Sandbox endete der Start mit dem vorgegebenen Hinweis auf „Gemini-Konto“. Es wurde keine Nachricht geschickt und das Konto blieb angemeldet.

**Am Code geprüft.** Unbekannte Meldungen werden überlesen. Unbekannte Anfragen beantwortet `Session::request` über `RpcClient::respond_error` mit `-32601`. Der Diff von `agents/claude/process.rs` erhält die drei Codex-Umgebungsvariablen und die Behandlung fehlender MCP-Zugänge. Der Claude-Zweig und `start_process` in der Registry blieben unverändert. `registry/side.rs` schließt über `translator()` auch Gemini aus.

🟡 **Laufzeit ungeprüft** für Ticket-Worktrees, Plan- und Auto-Modus, PDF, `/compact`, mehrere Änderungen je Aufruf, unbekannte ACP-Methoden und die Desktop-Oberfläche. Anweisungen und Übergabe der MCP-Server folgen in Phase 4. Die bisherige Sitzungsdatei enthält für `instructionsHash` den Wert `null`.
