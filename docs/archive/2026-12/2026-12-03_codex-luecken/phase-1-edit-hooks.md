# Phase 1 — Hooks vor und nach Dateiänderungen

## Kontext

- `src-tauri/src/codex/hook_registration.rs` (Anmeldung und Vertrauen), `src-tauri/src/codex/hook_adapter.rs` (`verwalter.exe codex-hook`), `src-tauri/src/standalone/hooks.rs` (Laden und Ausführen; liest heute nur `PreToolUse`, auch der autarke Agent nutzt es), `src-tauri/src/codex/session.rs` (`hook_completed`, `notice`).
- [Protokollwissen „Hooks“](../../../knowledge/codex-app-server.md#hooks) samt den beiden 🔴-Fallen (Exit-Code durch PowerShell, Programm ohne Konsole), [ADR 079 „Hooks unter Codex“](../../../decisions/079-betriebsart-je-session.md#hooks-unter-codex), [docs/conventions/rust.md](../../../conventions/rust.md).
- Probe: `artifacts/probe-hooks.cjs` (`node probe-hooks.cjs <codex.exe> <leerer Ordner>`, Kopie ins Scratchpad legen, sie schreibt neben sich).
- Die Edit-Hooks des Benutzers (`~/.claude/sync/hooks/`: `guard-vault-scope.sh`, `guard-skill-edit.sh`, `guard-master-git.sh`, `post-edit.sh`, `commit-master-edit.sh`) lesen `tool_input.file_path` per Textsuche und nehmen den ersten Treffer: je Datei ein Aufruf. 🔴 `guard-vault-scope.sh` prüft auch ein Feld `command` — der Patch-Text geht deshalb nie an einen Hook.
- Fehlerklassen im Vault geprüft: keine Entity für Rust, Codex oder PowerShell.

## Verhalten (Zweck des Bestands verstanden)

Die Anmeldung vertraut nur selbst erzeugten Befehlszeilen und nur für den Thread; `config.toml` bleibt unverändert. Das bleibt so.

## Kontrakt

- `Hooks` lädt `PreToolUse` und `PostToolUse` getrennt; `pre_tool_use` verhält sich für den autarken Agenten unverändert (er bekommt weiter keine `PostToolUse`-Hooks).
- Edit-Hook ist ein Hook, dessen Matcher `Edit`, `Write` oder `MultiEdit` trifft. Er wird bei Codex mit `matcher: "^apply_patch$"` angemeldet; die Befehlszeile trägt als drittes Argument die getroffenen Namen (`codex-hook <Base64> <s> <Edit,Write>`). Ein Befehl, der Shell- und Edit-Hook ist, steht in beiden Gruppen.
- Der Adapter erkennt den Fall an `tool_name == "apply_patch"` und das Ereignis an `hook_event_name`. Er zerlegt `tool_input.command` und ruft den Claude-Hook je Datei auf:
  - `*** Add File:` → `Write` `{file_path, content}` (die `+`-Zeilen)
  - `*** Update File:` → `Edit` `{file_path, old_string, new_string}` (Kontext- und `-`- bzw. `+`-Zeilen aller Blöcke); mit `*** Move to:` zusätzlich `Write` für den Zielpfad
  - `*** Delete File:` → `Edit` `{file_path, old_string: "", new_string: ""}`
  - `file_path` absolut (`standalone::paths::resolve` gegen `cwd`). Trifft ein Hook nur `Write`, passt auch `MultiEdit`/`Edit` nicht: Dateien, deren Name nicht in der Liste steht, überspringt der Adapter; trifft er nur `MultiEdit`, bekommt er `Edit`-Dateien unter dem Namen `MultiEdit`.
- `PreToolUse`: erstes `deny`/`ask` beendet und sperrt den ganzen Patch, der Grund nennt die Datei. Unlesbarer Patch sperrt mit eigenem Satz.
- Zeitlimit: alle Dateien eines Patches teilen sich das Zeitlimit des Hooks; ist es vor der letzten Datei aufgebraucht, sperrt `PreToolUse`. Sonst beendet Codex den Adapter und die Änderung läuft ungeprüft.
- `PostToolUse`: läuft für jede Datei; `systemMessage` aller Aufrufe geht als `systemMessage` an Codex, Exit 2 als `{"decision":"block","reason":…}`.

## AK

- Probe mit gebautem Übersetzer und einem Test-Hook (Matcher `Edit|Write|MultiEdit`, in `.claude/settings.json` eines Probe-Ordners im Scratchpad): eine erlaubte Datei entsteht, eine gesperrte nicht, auch als zweite Datei desselben Patches; neuer und fortgesetzter Thread.
- Der `PostToolUse`-Test-Hook läuft je Datei einmal mit absolutem `file_path`; seine `systemMessage` steht im Chat.
- `guard-shell-grep.sh` sperrt Shell-Befehle wie bisher.
- Der Warnhinweis „Deine PreToolUse-Hooks greifen … nicht“ zählt die neuen Gruppen mit und nennt beide Ereignisse.

## Checkliste

- [x] Zuerst proben: wie meldet Codex `systemMessage` und `decision: "block"` eines `PostToolUse`-Hooks (`hook/completed`, `run.entries`)? Ergebnis ins Protokollwissen; trägt Codex eines davon nicht, im Report-Back festhalten.
- [x] `standalone/hooks.rs`: `PostToolUse` laden, `edit_hooks()` neben `shell_hooks()`, Ausführung für `PostToolUse` mit `hook_event_name` und Rückgabe von `systemMessage`/Sperrgrund.
- [x] Patch-Zerlegung als eigenes Modul `src-tauri/src/codex/patch.rs`.
- [x] `hook_adapter.rs`: Fall `apply_patch` nach Kontrakt.
- [x] `hook_registration.rs`: Gruppen für beide Ereignisse, Vertrauen und `warning`.
- [x] `session.rs`: `systemMessage` eines eigenen Hooks aus `hook/completed` als Hinweis (je Wortlaut einmal).
- [x] Doku: ADR 079 Nachtrag (die Absätze „Stand der Benutzer-Hooks“ und „Leitplanke“ stimmen sonst nicht mehr), `codex-app-server.md`, `code-map.md`.
- [x] `pnpm check` grün, Probe nach AK.

## Report-Back

Der gebaute Übersetzer wurde mit einem isolierten Benutzerprofil und einer Projektkonfiguration in einem neuen und einem fortgesetzten Codex-Thread geprüft. Je zwei erlaubte Dateien entstanden. Beide Nachläufe bekamen absolute Pfade und lieferten Hinweise im Chat. Eine Sperre für die zweite Datei verhinderte beide Änderungen desselben Patches. Ein Benutzer-Hook lief automatisch, eine ungeprüfte Projektgruppe blieb aus. Eine freigegebene Gruppe lief vor der Änderung ihres Zeitlimits und blieb nach dem Fortsetzen aus. Der vorhandene Shell-Hook sperrte im Adapter einen rekursiven grep-Aufruf. Ein unlesbarer Patch lieferte eine Sperre.

Die Freigabe wird in einer JSON-Datei im Benutzerprofil erteilt. Sie bestätigt den konfigurierten Befehl. Ein separat gespeichertes Skript kann bei unveränderter Befehlszeile seinen Inhalt ändern.
