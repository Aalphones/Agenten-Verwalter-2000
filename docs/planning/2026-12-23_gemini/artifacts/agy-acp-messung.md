# Messung `agy acp` 1.6.3 unter Windows (23.12.2026)

Gemessen mit [acp-probe.cjs](acp-probe.cjs) (Ablauf einer Session) und [mcp-edit-probe.cjs](mcp-edit-probe.cjs) (Datei-Edit, Direktwerkzeuge). Beide Skripte schreiben neben sich: vor dem Lauf in den Scratchpad kopieren. Phase 3 überführt diesen Text nach `docs/knowledge/agy-acp.md`.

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
| `run_command` | `execute` | `CommandLine`, `toolSummary`, `WaitMsBeforeAsync` | `rawOutput { output, exit_code }`; `output` beginnt mit `Command exited with code 0.\n\nCommand output:\n`. Läuft in Windows PowerShell 5.1; `ping` lieferte kaputte Umlaute |
| `write_file` | `edit` | `Path`, `Content`, im Modus Planen auch `ArtifactMetadata` | `content[]` mit `type: "diff"`, `path`, `newText` |
| `edit_file` | `edit` | `Path`, `Target`, `Replacement` | `content[]` mit `diff`, `oldText`, `newText` (ganze Datei) |
| `read_file` | `read` | `Path` | Text |
| `call_mcp_tool` | `execute` | `ServerName`, `ToolName`, `Arguments` | Text |
| `mcp_<Server>_<Werkzeug>` (nur Server aus `eagerMcpServers`) | `other` | Argumente plus `toolSummary` | Text |
| `invoke_subagent` | `other` | `Role`, `Prompt`, `TypeName` | leer; das Ergebnis nennt der Agent im Text |
| `ask_question` | `other` | `questions[]` | leer |

## Anfragen an den Client

- `session/request_permission { sessionId, toolCall, options }`; Optionen immer `allow` (`allow_once`) und `deny` (`reject_once`). Antwort `{ outcome: { outcome: "selected", optionId } }`. Nach `deny` endet der Aufruf als `failed`, der Turn läuft weiter.
- `elicitation/create { sessionId, toolCallId, mode: "form", message, requestedSchema }`: je Frage `q1`, `q2` … mit `title` und `oneOf: [{ const: "1", title }]`, dazu `q1_other` für freien Text. `{ action: "cancel" }` wertet der Agent als übersprungen. Die Annahme mit Inhalt und die Mehrfachauswahl sind nicht gemessen.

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

## Kosten

Der erste Turn einer leeren Session liest rund 12 500 Tokens. 24 kurze Nachrichten verbrauchten 17 % des kostenlosen Wochenkontingents.
