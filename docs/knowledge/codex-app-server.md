# Codex App-Server — Schnittstelle für den Übersetzer

Stand: `codex-cli 0.169.0-alpha.11.1`. Die Grundlagen (Rahmen, Methoden, Benachrichtigungen) sind mit `0.162.0-alpha.2` (aus der VS-Code-Erweiterung `openai.chatgpt-26.1007.21434`) am 2026-10-19/20 belegt und mit `0.169.0-alpha.11.1` gegen das Schema geprüft. Neu seit damals und mit der neuen Version belegt: `config` in `thread/start` und `thread/resume` für MCP-Server und Hooks, `hooks/list`, `thread/unsubscribe`, `mcpServer/elicitation/request`, `mcpServer/startupStatus/updated`, `hook/completed`, `account/rateLimits/updated` und der Fehlercode `codexErrorInfo` am Turn; jeder Abschnitt nennt die Version und den Tag seiner Probe. OpenAI sagt keine Stabilität zu; bei einer neuen Version das Schema neu erzeugen und gegen diese Datei halten.

**Schema:** `codex.exe app-server generate-json-schema --out <Ordner>` schreibt alle Anfrage-, Antwort- und Benachrichtigungstypen.

## Aufruf und Rahmen

- `codex.exe app-server` liest und schreibt je Zeile eine JSON-Nachricht über stdio, ohne `"jsonrpc"`-Feld. Anfragen tragen `id` und `method`, Antworten `id` und `result` bzw. `error`, Benachrichtigungen nur `method`.
- Ohne vorherige Begrüßung nimmt Codex nichts an: `initialize` (`clientInfo: {name, version}`), Antwort abwarten, dann die Benachrichtigung `initialized`. Dauer rund 1,2 s.
- Standardeingabe schließen beendet den Server; der Verwalter wartet 3 s und beendet ihn sonst hart.
- Stderr trägt nur Protokolle; der Verwalter reicht sie mit Präfix `codex:` durch.

## Benutzte Methoden

| Methode | Zweck | Wichtige Felder |
|---|---|---|
| `thread/start` | Thread anlegen | `cwd`, `model`, `approvalPolicy`, `approvalsReviewer`, `sandbox` (`read-only`/`workspace-write`), `developerInstructions`, `baseInstructions`, `ephemeral`, `config` (siehe [MCP-Server](#mcp-server) und [Hooks](#hooks)); Antwort `thread.id`, `model` |
| `hooks/list` | Hooks eines Threads (siehe [Hooks](#hooks)) | `threadId` (oder `cwds`); Antwort `data[].hooks[]` mit `key`, `command`, `source`, `currentHash`, `trustStatus`, `enabled` |
| `thread/unsubscribe` | Hilfs-Thread für die Hashes freigeben | `threadId` |
| `thread/resume` | Thread fortsetzen | `threadId`, `cwd`, `developerInstructions`, `config` |
| `turn/start` | Nachricht senden | `threadId`, `input` (Einträge `text`, `image`; den Eintrag `skill` benutzt der Übersetzer nicht), `model`, `effort`, `approvalPolicy`, `sandboxPolicy`, `outputSchema`; Antwort `turn.id` |
| `turn/interrupt` | Turn abbrechen | `threadId`, `turnId`; der Turn endet danach mit `turn/completed` `interrupted` |
| `thread/compact/start` | Thread zusammenfassen (`/compact`) | `threadId`; Antwort `{}`, die Turn-ID kommt mit `turn/started` |
| `review/start` | Prüfung starten (`/codex-review`) | `threadId`, `delivery: "inline"`, `target: {type: "custom", instructions}`; Antwort `turn.id` |
| `model/list` | Modelle | `id`, `displayName`, `isDefault`, `hidden`, `supportedReasoningEfforts`, `defaultReasoningEffort` |
| `account/read` | Konto | `account.type` (`chatgpt`), `planType`, `email` |
| `account/login/start` | Anmeldung | `type: "chatgpt"`; Antwort enthält die Anmelde-Adresse; Ende über `account/login/completed` |
| `account/login/cancel` | Anmeldung abbrechen | `loginId` |
| `account/rateLimits/read` | Kontingent | `primary`/`secondary` mit `usedPercent`, `windowDurationMins`, `resetsAt` (Unix-Sekunden); im Probelauf nur `primary` (30 Tage), `secondary` ist `null` |

## Benutzte Benachrichtigungen

`item/started`, `item/completed` (Elemente `agentMessage`, `reasoning`, `commandExecution`, `fileChange`, `mcpToolCall`, `webSearch`, `subAgentActivity`, `imageView`, `sleep`, `contextCompaction` als Trennzeile `compact_boundary`, `collabAgentToolCall`, `enteredReviewMode` und `exitedReviewMode` still), `turn/started` (der Übersetzer übernimmt die Turn-ID für `turn/interrupt`), `turn/plan/updated`, `thread/tokenUsage/updated` (`last.inputTokens`, `last.outputTokens`, `modelContextWindow`), `turn/completed` (`status` `completed`/`failed`/`interrupted`, `error.message`), `error` (`willRetry`), `serverRequest/resolved`, `account/login/completed`, `mcpServer/startupStatus/updated` (siehe [MCP-Server](#mcp-server)), `hook/completed` (siehe [Hooks](#hooks)). Alles andere — Stück-für-Stück-Ausgaben (`…/delta`), Statusmeldungen (`thread/status/changed`, `hook/started`), `turn/diff/updated` — überliest der Übersetzer still. Eine unbekannte Benachrichtigung steht einmal auf stderr.

`thread/tokenUsage/updated` kommt **nach** der `agentMessage` des Turns, nicht davor.

## Fehler eines Turns und Kontingent-Limit

Schema `0.169.0-alpha.11.1` und Quelltext `codex-rs/` zum Tag `rust-v0.169.0-alpha.11`, gelesen am 2026-12-01; an einem echten Limit nicht beobachtet. Die Regeln des Übersetzers stehen in [ADR 079](../decisions/079-betriebsart-je-session.md#weiter-nach-dem-kontingent-limit-unter-codex).

- **`turn.error`** (nur bei `status: "failed"`) trägt `message` und `codexErrorInfo`: meist ein Text (`usageLimitExceeded`, `rateLimitExceeded`, `serverOverloaded`, `contextWindowExceeded`, `unauthorized`, …), bei Verbindungsfehlern ein Objekt (`{"httpConnectionFailed": {…}}`).
- **`usageLimitExceeded`** entsteht aus erreichtem Nutzungslimit, aufgebrauchtem Kontingent und „nicht im Tarif“ (`protocol/src/error.rs`, `to_codex_protocol_error`). **`rateLimitExceeded`** ist eine wiederholbare Drosselung innerhalb des Antwortstroms (`rate_limit_exceeded`, `slow_down`).
- **`account/rateLimits/updated`:** `rateLimits` mit `primary`/`secondary` wie bei `account/rateLimits/read`, dazu `limitId`. 🔴 Die Meldung trägt **keine `threadId`** und fällt sonst an einem Filter auf den Thread weg. Laut Schema ist sie lückenhaft: ein `null` löscht den früheren Stand nicht. Beim erreichten Nutzungslimit schickt Codex den Stand, bevor der Turn scheitert (`core/src/session/turn.rs`; `app-server/src/bespoke_event_handling.rs` macht daraus die Meldung).

## Anfragen von Codex an den Client

| Methode | Antwort des Übersetzers |
|---|---|
| `item/commandExecution/requestApproval` | `accept` / `decline` aus der Rückfrage des Verwalters |
| `item/fileChange/requestApproval` | `accept` / `decline`; die Anfrage trägt nur die Element-ID, die Dateien stehen im `fileChange`-Element |
| `item/tool/requestUserInput` | Antworten je Frage-ID |
| `mcpServer/elicitation/request` | `{action: "accept", content: {}}` / `{action: "decline"}`, beim Abbrechen `{action: "cancel"}` (siehe [MCP-Server](#mcp-server)) |
| `item/permissions/requestApproval`, `item/tool/call` | JSON-RPC-Fehler „nicht unterstützt“ |

**Fragen an den Benutzer** (belegt mit `0.173.0-alpha.4.1` am 2026-12-03): `request_user_input` antwortet im Standard-Modus von Codex mit „request_user_input is unavailable in Default mode“. Der Übersetzer setzt deshalb in `thread/start` und `thread/resume` `config.features.default_mode_request_user_input` (laut Codex „under development“, Codex meldet das als `warning`); dann kommt `item/tool/requestUserInput`. Daneben gibt es `request_user_input_async`: es wartet nicht, die Frage kommt als `agentMessage` mit `questions`, von der der Übersetzer nur `text` zeigt. Die Vorgaben an Codex verweisen darum auf `request_user_input`.

## Aufgabenliste

Belegt mit `0.173.0-alpha.4.1` am 2026-12-03: Der Übersetzer setzt in `thread/start` und `thread/resume` `config.tools.update_plan = {"enabled": true}`; damit hat das Modell `update_plan`, und Codex meldet `turn/plan/updated`. 🔴 `tools.update_plan: true` weist Codex als Konfigurationsfehler ab.

## MCP-Server

Belegt mit `0.169.0-alpha.11.1` am 2026-11-30 (Skript `codex-probe.cjs` bei den Artefakten des Plans „Modellwahl je Session“); die Regeln des Übersetzers stehen in [ADR 079](../decisions/079-betriebsart-je-session.md).

- **Übergabe:** `config.mcp_servers` in `thread/start` und `thread/resume`, je Name entweder `{command, args, env}` (stdio) oder `{url, http_headers}` (HTTP). Ein `thread/resume` in einem neuen Prozess braucht `config` erneut. Codex schreibt `config` nicht in den gespeicherten Verlauf.
- **Namen** müssen `^[a-zA-Z0-9_:@/.-]+$` erfüllen. Sonst startet der Thread trotzdem, der Server steht auf `failed` („Invalid MCP server name …“).
- **`mcpServer/startupStatus/updated`:** `name`, `status` (`starting`/`ready`/`failed`/`cancelled`), `error`, `failureReason`, `threadId` (laut Schema auch `null`). Gemeldet werden auch Server, die nicht aus `config` stammen (`codex_apps`). Die Meldung kann sich wiederholen, `ready` kann erst nach `turn/completed` kommen, und ein gescheiterter Start bricht weder Thread noch Turn ab. Werkzeugnamen trägt sie nicht.
- **Freigabe eines Aufrufs:** `mcpServer/elicitation/request` mit `serverName`, `mode: "form"` und `_meta`: `codex_approval_kind: "mcp_tool_call"`, `tool_name`, `tool_params` (die Argumente), `persist` (`["session","always"]`, nutzt der Übersetzer nicht). Antwort `{action: "accept" | "decline" | "cancel", content}`.
- **`approvalPolicy: "never"`** lehnt MCP-Aufrufe ab, ohne zu fragen.

## Hooks

Belegt mit `0.169.0-alpha.11.1` am 2026-12-01; die Regeln des Übersetzers stehen in [ADR 079](../decisions/079-betriebsart-je-session.md#hooks-unter-codex). Quellen: [Codex-Dokumentation „Hooks“](https://learn.chatgpt.com/docs/hooks.md) und der Quelltext `codex-rs/hooks/src/` zum Tag `rust-v0.169.0-alpha.11`.

- **Format:** `hooks.json` oder `config.toml`, per App-Server `config: { "hooks": { "PreToolUse": [ { "matcher": "^Bash$", "hooks": [ { "type": "command", "command": "…", "timeout": 60 } ] } ] } }`. `matcher` ist ein regulärer Ausdruck (leer, `*` oder fehlend = alles), `timeout` in Sekunden (Vorgabe 600). Shell-Befehle heißen `Bash`, auch wenn PowerShell läuft; Dateiänderungen heißen `apply_patch`. In Methodennamen und `hooks/list` heißt das Ereignis `preToolUse`, in `config` `PreToolUse`. `config`-Hooks haben die Herkunft `sessionFlags` und ergänzen die aus anderen Ebenen.
- **Vertrauen:** Ein Hook ohne bestätigten Hash ist `untrusted` und wird **ohne jede Meldung** übersprungen — kein `hook/started`. Bestätigt wird mit `config.hooks.state.<key>.trusted_hash = <currentHash>`; Codex liest `state` nur aus der Benutzer- und der Sitzungs-Ebene. `key` und `currentHash` nennt `hooks/list` (Schlüssel der Sitzungs-Ebene unter Windows `C:\<session-flags>\config.toml:pre_tool_use:<Gruppe>:<Nr>`), und zwar erst an einem geladenen Thread: `thread/start` mit `ephemeral: true` und den Hooks, `hooks/list {threadId}`, `thread/unsubscribe`, dann der echte `thread/start` bzw. `thread/resume` mit Hooks und `state`. Kosten 0,1 bis 1 s. Der Hash deckt Ereignis, `matcher`, Befehl und Zeitlimit.
- **Ausführung unter Windows:** `powershell.exe -NoProfile -Command "<command>"`, Eingabe als JSON auf stdin: `session_id` (Thread-ID), `turn_id`, `transcript_path` (bei `ephemeral` `null`), `cwd`, `hook_event_name: "PreToolUse"`, `model`, `permission_mode`, `tool_name: "Bash"`, `tool_input: { command }` (der Befehl ohne die `powershell.exe`-Hülle), `tool_use_id`. Alle passenden Hooks laufen nebeneinander; einer, der sperrt, genügt.
- **Sperren:** Exit 0 mit `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"…"}}` oder `{"decision":"block","reason":"…"}`, oder Exit 2 mit Text auf stderr. Der Befehl läuft nicht, es entsteht **kein** `commandExecution`-Element, das Modell bekommt `Command blocked by PreToolUse hook: <Grund>. Command: <Befehl>`.
- **Alles andere lässt durch:** anderer Exit-Code, Exit 2 ohne stderr, Zeitlimit, unlesbare Ausgabe, `permissionDecision: "ask"`, `allow` ohne `updatedInput`, `decision: "approve"`, `continue: false`.
- 🔴 **Falle Exit-Code:** `powershell -Command` macht aus Exit 2 eines Programms eine 1 — der Hook gilt als gescheitert und der Befehl läuft. Deshalb sperrt der Übersetzer nur über JSON (oder hängt man `; exit $LASTEXITCODE` an).
- 🔴 **Falle Programm ohne Konsole:** Auf ein Programm im GUI-Subsystem (`verwalter.exe` im Release-Bau) wartet `& '<exe>'` nicht; PowerShell endet mit 0 ohne Ausgabe und der Befehl läuft. Mit `& '<exe>' … | Write-Output` wartet es. Ein Entwicklungs-Bau (Konsole) zeigt den Fehler nicht.
- **Benachrichtigungen:** `hook/started` und `hook/completed` mit `threadId` und `run` (`status` `completed`/`failed`/`blocked`/`stopped`, `source`, `entries[{kind, text}]`; beim Sperren `kind: "feedback"`).
- **Dateiänderungen (Probe vom 03.12.2026 mit 0.173.0-alpha.4.1).** `apply_patch` liefert den Patch in `tool_input.command`. Nach einer erlaubten Änderung kamen eine `systemMessage` als `run.entries[].kind = "warning"` und ein gleichzeitig gesendeter Sperrgrund als `feedback` an. Die Datei war bereits geschrieben. Ein Pre-Sperrgrund kam als `feedback` zurück.
- **Grenzen laut Dokumentation:** von Codex selbst ausgeführte Werkzeuge (Websuche) und `write_stdin` an einen laufenden Befehl lösen nichts aus, einzelne Sonderwerkzeuge auch nicht („a useful guardrail, not a complete enforcement boundary“). `[features] hooks = false` schaltet alle Hooks ab.

## Eigenheiten

- **Skills gehen als Text.** Ein `skill`-Eintrag im `input` zählt nur, wenn sein Pfad im Katalog von Codex (`~/.codex/skills`) liegt; andere Pfade verwirft Codex ohne Meldung. Der Übersetzer schickt deshalb den gerenderten Inhalt als `text` und nennt die verfügbaren Skills samt Pfad in `developerInstructions` ([ADR 079](../decisions/079-betriebsart-je-session.md)).
- **Große `developerInstructions`** (belegt mit `0.169.0-alpha.11.1` am 2026-11-30): 61 648 Bytes kommen ungekürzt an (rund 16 700 Eingabe-Token mehr als ohne, Modellfenster 258 400). Prüfen lässt sich das am gespeicherten Verlauf: `thread/start` ohne `ephemeral`, die Antwort nennt `thread.path`, die JSONL-Datei dort enthält jede Nachricht an das Modell im Wortlaut. Fragen an das Modell nach „der letzten Datei“ oder einer Aufzählung taugen nicht als Beleg: es nennt den Block, den Codex dahinter anhängt, oder lässt Punkte aus.
- **Eigene Vorgaben von Codex** stehen hinter `developerInstructions`: ein Block `<skills_instructions>` mit dem Katalog aus `~/.codex/skills` (`developer`) und `~/.codex/AGENTS.md` als `# AGENTS.md instructions` (`user`).
- **Dateiänderungen** macht Codex meist über Shell-Befehle (`powershell.exe -Command '…'` um jeden Befehl), selten über `fileChange`.
- **Modus Auto:** `approvalsReviewer: "auto_review"` — Codex' eigener Prüfer entscheidet, auch über Schreiben außerhalb des Arbeitsordners.
- **`effort`** in `turn/start` ist nur gegen das Schema gebaut; Codex bestätigt ihn nicht.
- **PDF-Anhänge** nimmt `input` nicht an.
- **Druckmodus:** `thread/start` mit `ephemeral: true` und `baseInstructions`, `turn/start` mit `outputSchema`; die Antwort steht als JSON-Text in der letzten `agentMessage`. Belegt mit einem Schema `{summary: string}`.
- **Review: zwei Turn-IDs** (belegt mit `0.162.0-alpha.17.2` am 2026-10-21). `review/start` antwortet mit `turn.id` A, danach meldet `turn/started` eine andere ID B; `turn/completed` trägt wieder A. Das Ergebnis steht als `exitedReviewMode` und zusätzlich als vollständiges `agentMessage`; das davor gestartete `agentMessage` endet nie. Abgebrochen wird mit B.
- **Zusammenfassen:** `thread/tokenUsage/updated` meldet danach `last` mit `inputTokens: 0` und `outputTokens: 0`; nur `totalTokens` trägt den Stand (`0.162.0-alpha.17.2`, 2026-10-21). Die Meldung kommt nach dem Element `contextCompaction`.
- **`codex.exe` unter Windows:** liegt in der VS-Code-Erweiterung unter `%USERPROFILE%\.vscode\extensions\openai.chatgpt-<Version>-win32-x64\bin\windows-x86_64\`.
