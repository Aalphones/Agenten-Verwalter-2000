# Phase 5 — Hooks für Codex, Probe zuerst

## Kontext

Lesen: [README.md](README.md) („Von mir gesetzt“: Hooks unter Codex, Konfidenz), ADR 079, `docs/knowledge/codex-app-server.md`. Code: `src-tauri/src/standalone/hooks.rs` (wie der autarke Agent die `PreToolUse`-Hooks aus den Einstellungsdateien liest und ausführt: Eingabe-JSON, Exit-Code 2 blockiert), `standalone/settings.rs` (`files`), `src-tauri/src/main.rs` (Unterbefehle `agent`, `codex`), `src-tauri/src/codex/session.rs` (`open_thread`, `config`). Schema der installierten Codex-Version: `codex.exe app-server generate-json-schema --out <Scratchpad>\schema` → `v2/HooksListResponse.json` (Ereignisse `preModelRequest`, `postModelRequest`, `preToolUse`, `permissionRequest`, `postToolUse`, `preCompact`, `postCompact`, `sessionStart`, `sessionEnd`, `userPromptSubmit`, `subagentStart`, `subagentStop`, `stop`, `interrupt`; Quellen u. a. `user`, `project`, `sessionFlags`; Vertrauensstufe `trusted`/`untrusted`), `HookStartedNotification.json`, `HookCompletedNotification.json`. Benutzer-Hooks: `%USERPROFILE%\.claude\settings.json` (Abschnitt `hooks`) — nur lesen. Werkzeug: [artifacts/codex-probe.cjs](artifacts/codex-probe.cjs).

Fehlerklassen geprüft (Vault: `werkzeuge/claude-code`): keine einschlägig.

**Was heute passiert (verstanden):** Codex führt keine Claude-Hooks aus. Damit greifen Schutz-Hooks des Benutzers (z. B. die Sperre gesperrter Wissensbereiche für Shell-Befehle) in Codex-Sessions nicht. Codex hat ein eigenes Hook-System, dessen Konfiguration und Eingabeformat der Verwalter bisher nicht kennt.

## Abbruchregel (fest)

Die Probe (Schritte 1–3) entscheidet. **Weiter mit dem Adapter** nur, wenn alle drei gelten: (a) ein über `thread/start.config` gesetzter `preToolUse`-Hook feuert für einen Shell-Befehl, (b) seine Eingabe enthält den Befehlstext, (c) ein Ergebnis des Hooks kann den Befehl verhindern. **Sonst:** keine Code-Änderung, ADR 079 bekommt den Abschnitt „Hooks unter Codex: Lücke“ mit Probenausdruck, `FINDINGS.md` einen Eintrag, Phase complete.

## Akzeptanzkriterien

- Report-Back enthält: Konfigurationsformat der Codex-Hooks (Quelle: Codex-Dokumentation oder `--help`, mit Fundstelle), den Ausdruck der Probe (Hook-Ereignisse, Eingabe-JSON gekürzt) und die Entscheidung nach der Abbruchregel.
- Nur bei „weiter“: Unterbefehl `verwalter.exe codex-hook <Kommando der Claude-Hook-Definition>` liest die Eingabe von Codex, schreibt sie im Format eines Claude-`PreToolUse`-Aufrufs (`hook_event_name: "PreToolUse"`, `tool_name: "Bash"` bzw. `"PowerShell"` nach Codex-Shell, `tool_input.command`, `cwd`, `session_id`) an das Kommando und übersetzt dessen Ergebnis (Exit 2 / JSON-Entscheidung) zurück in die Form, die Codex zum Blockieren erwartet. Der Übersetzer setzt je Claude-`PreToolUse`-Hook mit Matcher auf `Bash`, `PowerShell` oder `.*`/leer einen Codex-`preToolUse`-Hook über `config` (Quelle `sessionFlags`), Kommando = Adapter + Original. Hooks mit anderen Matchern (Read, Edit, Write, Grep, Glob, mcp__…) entfallen und stehen namentlich in ADR 079.
- Nur bei „weiter“: Probe mit einem Test-Hook, der jeden Befehl mit `git` blockiert: Codex führt `git --version` nicht aus, der Turn meldet die Sperre.
- `pnpm check` grün.

## Checkliste

- [x] Schritt 1 — Format: Codex-Dokumentation zu Hooks lesen (Web, Primärquelle OpenAI) oder `codex.exe --help`/`codex.exe app-server --help`; Konfigurationsschlüssel und Form eines `preToolUse`-Hooks notieren.
- [x] Schritt 2 — Probe: `<Scratchpad>\hook-log.cjs` schreibt seine Standardeingabe in `<Scratchpad>\hook-eingabe.json` und endet mit 0; `<Scratchpad>\hooks.json` setzt diesen Hook für `preToolUse`; `node codex-probe.cjs --codex <codex.exe> --cwd <Scratchpad> --approval never --config <Scratchpad>\hooks.json --prompt "Führe git --version aus und nenne die Ausgabe."` — Ausdruck auf `NOTE hook/started`, `hook/completed`, `item/… commandExecution` prüfen, `hook-eingabe.json` ansehen. Vertrauensstufe beachten: meldet Codex `untrusted`, mit dem dokumentierten Weg für Sitzungs-Hooks wiederholen.
- [x] Schritt 3 — Blockieren: dasselbe mit einem Hook, der für `git` mit dem dokumentierten Sperr-Ergebnis endet.
- [x] Entscheidung nach Abbruchregel ins Report-Back.
- [x] Nur bei „weiter“: `src-tauri/src/codex/hook_adapter.rs` + Zweig `codex-hook` in `main.rs`; Hooks aus `standalone::hooks` (Lesen der Einstellungsdateien wiederverwenden) im Übersetzer in `config` übersetzen; Sperr-Probe nach AK.
- [x] ADR 079 Abschnitt „Hooks unter Codex“; `docs/knowledge/codex-app-server.md` Abschnitt Hooks; bei „weiter“ `docs/code-map.md` Zeile Codex um `hook_adapter`.
- [x] `pnpm check` grün.

## Report-Back

**Status:** complete (01.12.2026). **Entscheidung nach der Abbruchregel: weiter mit dem Adapter** — (a), (b) und (c) sind belegt. `codex-cli 0.169.0-alpha.11.1`, Modell `gpt-6-luna`.

### Format

`config` bei `thread/start` und `thread/resume`:

```json
{"hooks":{"PreToolUse":[{"matcher":"^Bash$","hooks":[{"type":"command","command":"…","timeout":75}]}]}}
```

Quellen: [Codex-Dokumentation „Hooks“](https://learn.chatgpt.com/docs/hooks.md) (Weiterleitung von `developers.openai.com/codex/hooks`) und der Quelltext `codex-rs/hooks/src/`, Tag `rust-v0.169.0-alpha.11`. Codex führt nur bestätigte Hooks aus (`hooks.state.<key>.trusted_hash = <currentHash>`). Einzelheiten: [Schnittstelle](../../../knowledge/codex-app-server.md#hooks).

### Probe

- **Ohne Vertrauen:** `hooks/list` meldet `C:\<session-flags>\config.toml:pre_tool_use:0:0`, `source: sessionFlags`, `trustStatus: untrusted`. Kein `hook/started`, `git --version` lief.
- **Mit Vertrauen (a, b):** `NOTE hook/started`, `NOTE hook/completed` (`completed`, `sessionFlags`). Eingabe des Hooks, gekürzt:

```json
{"session_id":"01a2305a-…","turn_id":"…","transcript_path":null,"cwd":"…\\hook-probe","hook_event_name":"PreToolUse","model":"gpt-6-luna","permission_mode":"bypassPermissions","tool_name":"Bash","tool_input":{"command":"git --version"},"tool_use_id":"exec-3f65c4ad-…"}
```

- **Sperren (c):** `deny` als JSON mit Exit 0 → `hook/completed` `blocked`, `feedback` „SPERRE-JSON: …“, kein `commandExecution`-Element. Antwort des Turns: „Command blocked by PreToolUse hook: SPERRE-JSON: git ist in dieser Probe gesperrt.. Command: git --version“.
- **Falle Exit-Code:** Nacktes Exit 2 → `failed` „hook exited with code 1“, **der Befehl lief**; mit `; exit $LASTEXITCODE` gesperrt.
- **Falle Release-Bau:** `& 'gui.exe' x` → PowerShell endet nach 264 ms mit Exit 0 und 0 Zeichen; mit `| Write-Output` wartet es (4252 ms) und die Ausgabe ist vollständig. 80 015 Zeichen kamen ohne Umbruch durch.
- **Vertrauensweg** (zwei Hooks): Hilfs-Thread rund 1 s beim ersten Mal, danach 85 ms; beide `trusted` auf neuem und fortgesetztem Thread, `git` beide Male gesperrt.

### Sperr-Probe mit dem Übersetzer

Entwicklungs-Bau, im PE-Kopf wie der Release-Bau auf „GUI“ gestellt, Pfade mit Leerzeichen. Testhook: Exit 2 für jeden Befehl mit `git`.

- **Neuer Thread:** `git --version` lief nicht, der Turn meldete die Sperre (Umlaute im Grund unverändert). `guard-shell-grep.sh` des Benutzers sperrte `echo eins && echo zwei`, `Get-Date -Format yyyy` lief. Kein Hinweis im Chat.
- **Fortgesetzter Thread:** `git --version` wieder gesperrt.
- **Eingabe an den Claude-Hook,** gekürzt (`CLAUDE_PROJECT_DIR` = `cwd`):

```json
{"session_id":"01a23068-…","transcript_path":"…\\.codex\\sessions\\….jsonl","cwd":"…hook e2e ordner","permission_mode":"default","hook_event_name":"PreToolUse","tool_name":"PowerShell","tool_input":{"command":"git --version"},"tool_use_id":"exec-49ffb705-…"}
```

- **Mit `-c features.hooks=false`:** erste Chat-Zeile „⚠️ Hinweis des Verwalters: … greifen in dieser Codex-Session nicht … Codex führt 0 von 6 aus.“ Den Wortlaut habe ich danach um ein Wort gekürzt, ohne neuen Lauf.
- `~/.codex/config.toml` war nach allen Proben unverändert (SHA-256).
- **Dauer:** die fünf Benutzer-Hooks nebeneinander 1113 / 1038 / 1070 ms.

### Abweichungen vom Plan

- Zweite Datei `codex/hook_registration.rs` (Anmelden, Vertrauen, Hinweis) neben `hook_adapter.rs`.
- Vertrauen über einen Hilfs-Thread; ohne diesen Schritt wirkt kein Hook.
- `codex-hook` bekommt den Claude-Befehl als Base64 und dazu sein Zeitlimit, weil PowerShell 5.1 Anführungszeichen in Argumenten verfälscht.
- Von mir gesetzt: `ask` sperrt; greifen die Hooks nicht, läuft die Session mit Hinweis im Chat ([ADR 079](../../../decisions/079-betriebsart-je-session.md#hooks-unter-codex)).
- `codex-probe.cjs` kennt zusätzlich `--sandbox`, `--codex-arg`, `--hooks-list`, `--no-turn`.
- Die Probe-Threads stehen weiter im Verlauf von Codex; die zwei Thread-Dateien des Übersetzer-Laufs unter `~/.verwalter/codex/` sind gelöscht.

### Nicht belegt

Keine Codex-Session mit Hooks aus der App. Der Hinweis bei gescheiterter Anmeldung und bei gemeldetem Hook-Fehlschlag ist nur am Code belegt. Die Befehlszeile für macOS und Linux ist ungeprüft, Unteragenten sind nicht geprobt.
