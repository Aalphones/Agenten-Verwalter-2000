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

- [ ] Gemeinsamen Teil des Adapters nach `translator/hooks.rs` ziehen; `gemini/hook_adapter.rs`, `gemini/hook_file.rs`, Unterbefehl in `main.rs`.
- [ ] `load_codex` in `load_translator` umbenennen.
- [ ] ADR 103 „Hooks“, `docs/knowledge/agy-acp.md`, Code-Map.
- [ ] `scripts/check.ps1`.

## Report-Back
