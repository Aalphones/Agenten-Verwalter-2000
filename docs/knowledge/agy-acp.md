# Messung `agy acp` 1.6.3 unter Windows (23.12.2026)

Grundlage sind die Skripte `acp-probe.cjs` und `mcp-edit-probe.cjs` im Plan „Gemini als Betriebsart“ sowie die [Probe über den Übersetzer](../probes.md). Die Skripte schreiben neben sich und gehören für einen Lauf in den Scratchpad.

## Programm

- Ablageort nach dem Installer: `%LOCALAPPDATA%\agy\bin\agy.exe`, nicht im `PATH`. `agy --version` druckt nur `1.6.3`.
- `agy login --status`: Exit 0 und `Signed in as <Adresse> (Google OAuth).`, sonst Exit 1 und `Error: not signed in; …`; rund 0,5 s. `agy login` öffnet den Browser, `agy logout` meldet ab. Was `agy login` bei bestehender Anmeldung tut, ist nicht gemessen.
- `agy models`: erste Zeile `Fetching available models...`, danach je Zeile `<id>\t<Name>`, z. B. `gemini-helium-high\tGemini Helium (High)`. Die Endung ist der Denkaufwand (`low`, `medium`, `high`, `xhigh`). Der erste Eintrag war zugleich das Standardmodell.
- `agy usage --json`: `command.data.groups[]` mit `name` und `buckets[]` (`id` `gemini-weekly`, `name`, `window` `weekly`, `remaining_fraction` 0–1, `reset_time` ISO-8601). Ohne Modellaufruf. Bezahlte Tarife sollen zusätzlich ein 5-Stunden-Fenster haben (nicht gemessen).
- Neueste Version: `GET https://antigravity-cli-auto-updater-974169037036.us-central1.run.app/manifests/windows_amd64.json` → `{ version, url, sha512 }`. Die Adresse steht im offiziellen Installationsskript `https://antigravity.google/cli/install.ps1`, nicht in der Doku.
- `AGY_CLI_DISABLE_AUTO_UPDATE=1` schaltet die automatische Aktualisierung ab (Änderungsprotokoll).
- Nach dem Schließen der Standardeingabe endete der Prozess nach 150 bis 300 ms; kein `agy.exe` blieb übrig.

## Rahmen

JSON-RPC mit `"jsonrpc":"2.0"`, eine Nachricht je Zeile. `initialize` mit `protocolVersion: 1`, `clientInfo`, `clientCapabilities: { fs: { readTextFile: false, writeTextFile: false }, terminal: false, elicitation: { form: {} } }`. Antwort nennt `sessionCapabilities` `resume`, `close`, `load`, `list`, `fork`, `additionalDirectories`, `promptCapabilities` `image`, `audio`, `embeddedContext`, `mcpCapabilities.http` und unter `_meta.antigravity` `systemPrompt.append`, `autoReview`, `turnUsage`. Ohne Anmeldung antwortet `session/new` mit Fehler `-32000` „Authentication required“.

## Methoden

- `session/new { cwd, additionalDirectories, mcpServers, _meta: { antigravity: { systemPrompt: { append }, eagerMcpServers: [<Name>] } } }` → `sessionId`, `models`, `modes`, `configOptions`.
- `session/resume` mit denselben Feldern und `sessionId`: der Verlauf ist da, es werden keine alten Nachrichten wiederholt. **Ein früherer Zusatz bleibt gespeichert; ein anderer Zusatz kommt hinzu, statt ihn zu ersetzen.** Ohne Zusatz gilt der alte weiter.
- Zusatz zum Systemprompt: 61 290 Zeichen kamen mit fünf verteilten Prüfmarken vollständig an.
- `session/set_config_option { sessionId, configId, value }`: `model` (`gemini-helium`, `gemini-4-hydrogen`), `thought_level` (`low`, `medium`, `high`, `xhigh`). Die Werte von `model` sind die Kennungen aus `agy models` ohne Endung. `session/set_model` nimmt die Kennung mit Endung.
- `session/set_mode { sessionId, modeId }`: `default`, `accept-edits`, `auto`, `plan`.
- `session/prompt { sessionId, prompt: [{ type: "text", text }, { type: "image", mimeType, data }] }`: antwortet erst am Ende des Turns mit `{ stopReason, usage }`. `stopReason` war `end_turn` oder `cancelled`.
- `session/cancel` ist eine Benachrichtigung `{ sessionId }`; `session/prompt` antwortete 26 ms später mit `cancelled`, der laufende Befehl wurde beendet.

## Meldungen (`session/update`, Feld `update.sessionUpdate`)

- `agent_message_chunk` und `agent_thought_chunk`: `content.text`, stückweise.
- `tool_call` und `tool_call_update`: `toolCallId`, `name`, `kind`, `title`, `status` (`pending`, `in_progress`, `completed`, `failed`), `rawInput`, `rawOutput`, `content[]`, `locations[]`. Vor einer Freigabe wechselt der Status `in_progress` → `pending` → `in_progress`. Pfade stehen in Ergebnissen als `/C:/…`, in `rawInput` als `C:\…`.
- `usage_update`: `used`, `size` (1 048 576), `_meta.antigravity.turnUsage`.
- Dazu `available_commands_update`, `session_info_update`, `config_option_update`, `current_mode_update`.

| `name` | `kind` | `rawInput` | Ergebnis |
|---|---|---|---|
| `run_command` | `execute` | `CommandLine`, `toolSummary`, `WaitMsBeforeAsync` | `rawOutput { output, exit_code }`; `output` beginnt mit `Command exited with code 0.\n\nCommand output:\n`. Ohne Ausgabe folgt nach dem Exitcode und der Leerzeile direkt `No output from the command.`. Läuft in Windows PowerShell 5.1; `ping` lieferte kaputte Umlaute |
| `write_file` | `edit` | `Path`, `Content`, im Modus Planen auch `ArtifactMetadata` | `content[]` mit `type: "diff"`, `path`, `newText` |
| `edit_file` | `edit` | `Path` und entweder `Target`, `Replacement` oder `Edits` (JSON-Text einer Liste aus `Target`, `Replacement`) | `content[]` mit `diff`, `oldText`, `newText` (ganze Datei) |
| `read_file` | `read` | `Path` | Text |
| `call_mcp_tool` | `execute` | `ServerName`, `ToolName`, `Arguments` | Text |
| `mcp_<Server>_<Werkzeug>` (nur Server aus `eagerMcpServers`) | `other` | Argumente plus `toolSummary` | Text |
| `invoke_subagent` | `other` | `Role`, `Prompt`, `TypeName` | leer; das Ergebnis nennt der Agent im Text |
| `ask_question` | `other` | `questions[]` | leer |

## Anfragen an den Client

- `session/request_permission { sessionId, toolCall, options }`; Optionen immer `allow` (`allow_once`) und `deny` (`reject_once`). Antwort `{ outcome: { outcome: "selected", optionId } }`. Nach `deny` endet der Aufruf als `failed`. Der Turn kann weiterlaufen oder ohne weiteren Antworttext mit `end_turn` enden.
- `elicitation/create { sessionId, toolCallId, mode: "form", message, requestedSchema }`: je Frage `q1`, `q2` … mit `title` und `oneOf: [{ const: "1", title }]`, dazu `q1_other` für freien Text. `{ action: "cancel" }` wertet der Agent als übersprungen. Bei zwei Fragen in einem Formular übergab der Übersetzer die gewählte Option als `const` und den freien Text über `q2_other`. Gemini wiederholte die zweite Wahl „Blau“ und den freien Text „Ulm“. Mehrfachauswahl innerhalb einer Frage ist ungeprüft.

## Rechte

| Modus | Datei im Arbeitsordner oder Zusatzordner | Datei außerhalb | Befehl |
|---|---|---|---|
| `default` | fragt | nicht gemessen | fragt |
| `accept-edits` | ohne Frage | fragt | fragt |
| `auto` | nicht gemessen | nicht gemessen | `Get-Date` ohne Frage |
| `plan` | schreibt seinen Plan ohne Frage nach `~/.gemini/antigravity-cli/brain/<id>/implementation_plan.md`, die verlangte Datei nicht | – | nicht gemessen |

MCP-Werkzeuge fragen in `default` immer nach.

## Anweisungen und Hooks

- `AGENTS.md` aus Arbeitsordner **und** Zusatzordnern lädt `agy` selbst (Prüfmarken kamen an). Laut Doku höchstens 24 000 Bytes je Datei, der Rest entfällt; `CLAUDE.md` ist nirgends erwähnt.
- `.agents/hooks.json` im Arbeitsordner wirkt unter `agy acp` ohne Rückfrage. Aufbau: `{ "<Name>": { "PreToolUse": [{ "matcher": "*", "hooks": [{ "type": "command", "command", "timeout" }] }], "PostToolUse": [...] } }`.
- Eingabe auf stdin: `hookEventName`, `cwd`, `conversationId`, `transcriptPath`, `workspacePaths`, `toolCall { id, name, args }`, bei `PostToolUse` zusätzlich `result` und `error`.
- Antwort `{"decision":"deny","reason":"…"}` mit Exit 0 sperrt; der Grund kam samt Umlauten an. Der Aufruf steht als `failed` mit `tool call denied by pre-tool hook: <Grund>` im Verlauf. Ein abgestürzter Hook sperrt laut Doku nicht.

## Abfragen außerhalb einer Session (Phase 6)

- Am 23.12.2026 nannte `agy models` zwei Familien, je mit `low` bis `xhigh`: `gemini-helium` (erster Eintrag) und `gemini-4-hydrogen`. Die erste Zeile je Modell war die Stufe `high`.
- `agy usage --json` hat außer `command` die Felder `conversation_id` (leer) und `status`. Leere Werte stehen also in der Ausgabe.
- Nicht gemessen: wie `agy usage --json` ein leeres Fenster meldet (ob `remaining_fraction: 0` dasteht oder das Feld fehlt), ob `agy update` eine laufende `agy.exe` ersetzen kann.

## Kosten

Der erste Turn einer leeren Session liest rund 12 500 Tokens. 24 kurze Nachrichten verbrauchten 17 % des kostenlosen Wochenkontingents.

## Probe über den Übersetzer

- `gemini-helium` meldete nach der Modellwahl unter `configOptions` für `thought_level` vier Werte von `low` bis `xhigh`. Voreingestellt war `high`. Für alle Nachrichten der Probe wurde `low` gesetzt.
- Nach `Write-Output` mit Exitcode 0, `exit 3`, Schreiben, Ändern und Lesen meldete der Agent „0, 3, blau“. Der nächste Prozess startete über `session/resume` mit 12 662 belegten Token, genau dem letzten Stand des ersten Prozesses.
- Nach einem weiteren Neustart nannte Gemini die Prüfmarke aus der ersten Nachricht. Nach dem Wechsel zu `accept-edits` kam für den Befehl weiter eine Freigabekarte.
- Beim Abbruch an der offenen Befehlskarte kamen Karte und `aborted_streaming` im selben Millisekundenintervall. Die unmittelbar folgende Bildnachricht wurde beantwortet.
- Drei gleichzeitig gestartete Prozesse mit identischer Textnachricht lieferten die angeforderte Antwort nach 3,250 s, 3,468 s und 3,314 s ab Prozessstart. Die 180-s-Grenze gilt ausschließlich für die Probe.

## Anweisungen und MCP über den Übersetzer (Phase 4)

- Nach `session/resume` ohne Zusatz galt der Ausgabestil aus `session/new` weiter. Ein Fortsetzen mit neuem Paket und der Kopfzeile „Diese Vorgaben ersetzen alle früheren Vorgaben …“ ergab auf die Frage nach dem Stil den neuen Namen.
- Ein Satz aus der `AGENTS.md` eines Zusatzordners war ohne Werkzeugaufruf bekannt, ohne dass er im Paket stand.
- Ein stdio-Server bekam die Variablen aus `env`, ein HTTP-Server die `headers`, beide in der Listenform `[{ name, value }]`.
- Ein stdio-Server mit unbekanntem `command` ließ `session/new` und `session/resume` gelingen; auf stderr kam nichts.
- Ein Werkzeug des Servers aus `eagerMcpServers` und eines ohne Eintrag liefen beide. Der Stand eines Servers kommt in keiner Meldung vor.
- Nicht gemessen: ob `agy` ein `command` wie `npx` (`.cmd`) findet, ob der Zusatz ein Zusammenfassen übersteht, und ab wann `agy` einen neuen Zusatz speichert, wenn danach kein Turn folgt.

## Hooks über den Übersetzer (Phase 5)

- Unter Windows bleibt die Antwort der fensterlosen Release-exe über `cmd.exe /d /s /c` mit der Pipe `| findstr "^"` erhalten. Der Messhook schlief zwei Sekunden und sperrte mit Exit 2. Die Antwort von `codex-hook` kam nach 2 296 ms mit `permissionDecision: "deny"`, Grund `MESSUNG_GESPERRT` und Prozess-Exit 0.
- `gemini-hook <Base64url ohne Padding> <Sekunden> <Werkzeuge>` antwortet mit ASCII-JSON. Die Werkzeugliste trennt Namen mit Komma. `conversationId` wird zu `session_id`, `toolCall.id` zu `tool_use_id`. Der Claude-Hook bekommt den Pfad aus `transcriptPath` im Format von Antigravity.
- `^run_command$` liefert `CommandLine` als `PowerShell.command`. Bei `^(write_file|edit_file)$` wird `Path` zu `file_path`. `Write` bekommt `Content` als `content`, `Edit` bekommt `Target` und `Replacement` als `old_string` und `new_string`. Bei `Edits` läuft der Hook je Änderung einmal, alle Läufe teilen sich das Zeitlimit, und eine Sperre sperrt den ganzen Aufruf. Wie bei Codex fällt `Edit` auf `MultiEdit` zurück, wenn nur dieser Name passt.
- Vor dem Werkzeug bedeutet `{}` keine Einwände. Nachher bleibt die Ausgabe bei `{}` erhalten. Für `systemMessage` oder einen Sperrgrund enthält [`overwriteResult`](https://antigravity.google/docs/hooks?tab=cli) die bisherige Ausgabe samt Rückmeldung.
- Mit `agy` 1.6.3 kamen die Sperrgründe für Shell und Datei einschließlich Umlauten als `tool call denied by pre-tool hook` an. Beim erlaubten Befehl waren sowohl die ursprüngliche Ausgabe als auch die angehängte Rückmeldung im Werkzeugergebnis und der Modellantwort zu sehen.
