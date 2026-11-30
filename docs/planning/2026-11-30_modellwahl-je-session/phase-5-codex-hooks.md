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

- [ ] Schritt 1 — Format: Codex-Dokumentation zu Hooks lesen (Web, Primärquelle OpenAI) oder `codex.exe --help`/`codex.exe app-server --help`; Konfigurationsschlüssel und Form eines `preToolUse`-Hooks notieren.
- [ ] Schritt 2 — Probe: `<Scratchpad>\hook-log.cjs` schreibt seine Standardeingabe in `<Scratchpad>\hook-eingabe.json` und endet mit 0; `<Scratchpad>\hooks.json` setzt diesen Hook für `preToolUse`; `node codex-probe.cjs --codex <codex.exe> --cwd <Scratchpad> --approval never --config <Scratchpad>\hooks.json --prompt "Führe git --version aus und nenne die Ausgabe."` — Ausdruck auf `NOTE hook/started`, `hook/completed`, `item/… commandExecution` prüfen, `hook-eingabe.json` ansehen. Vertrauensstufe beachten: meldet Codex `untrusted`, mit dem dokumentierten Weg für Sitzungs-Hooks wiederholen.
- [ ] Schritt 3 — Blockieren: dasselbe mit einem Hook, der für `git` mit dem dokumentierten Sperr-Ergebnis endet.
- [ ] Entscheidung nach Abbruchregel ins Report-Back.
- [ ] Nur bei „weiter“: `src-tauri/src/codex/hook_adapter.rs` + Zweig `codex-hook` in `main.rs`; Hooks aus `standalone::hooks` (Lesen der Einstellungsdateien wiederverwenden) im Übersetzer in `config` übersetzen; Sperr-Probe nach AK.
- [ ] ADR 079 Abschnitt „Hooks unter Codex“; `docs/knowledge/codex-app-server.md` Abschnitt Hooks; bei „weiter“ `docs/code-map.md` Zeile Codex um `hook_adapter`.
- [ ] `pnpm check` grün.

## Report-Back
