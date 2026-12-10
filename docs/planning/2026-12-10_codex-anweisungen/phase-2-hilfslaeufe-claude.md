# Phase 2 — Hilfsläufe immer unter Claude (Codex-Sessions)

Rating: standard.

## Kontext

- `src-tauri/src/agents/claude/print.rs` Zeilen 91–152: `PrintProgram`, `print_program`, `codex_model_or_default`. Alle Aufrufer rufen `print_program(app, session_id)` und geben das Ergebnis an `ask_haiku`/`ask_model` weiter: `commands/git.rs:325`, `commands/tldr.rs:48`, `report/mod.rs:525` und `:877`, `sessions/registry/retro.rs:373`, `sessions/registry/tldr.rs:96, 141, 203, 431`. Die Aufrufer ändern sich nicht.
- `src-tauri/src/agents/claude/locate.rs` (`find_claude`), `src-tauri/src/codex/print.rs` (bleibt als Fallback), `src-tauri/src/error.rs` (`ClaudeNotFound`).
- ADR 031, Spiegelpunkt „Druckmodus“ (Zeile 42); ADR 079, Spiegelpunkte „Hilfsaufrufe“ (Zeile 37) und „Ein Einmal-Aufruf gehört immer zu einer Session“ (Zeile 53) sowie Konsequenzen.
- Fehlerklassen Rust: keine einschlägig.

## Zielverhalten (alles entschieden)

In `print_program` gilt für `operating_mode == OperatingMode::Codex`:

1. `find_claude()` liefert `Some(exe)`: Rückgabe `PrintProgram { exe, leading_args: Vec::new(), backend: None, codex: None }` — derselbe Pfad wie eine Claude-Session. `codex_model_or_default` wird dann nicht aufgerufen.
2. `find_claude()` liefert `None`: der bisherige Codex-Zweig (Übersetzer, `codex::program()`, `find_codex()`, `codex_model_or_default`) läuft unverändert als Fallback.
3. Sessions mit Betriebsart `claudeCodeLocal`/`standalone` bleiben unverändert lokal (siehe README, „Von mir gesetzt“); Claude-Sessions unverändert.

Angemeldet-Prüfung gibt es nicht: ist Claude gefunden, aber ohne Anmeldung, liefert `run_print` den Fehlersatz der Kommandozeile über `structured_output` (`is_error` → `result`-Text); er erscheint wie bei Claude-Sessions im jeweiligen Aufrufer (TL;DR-Fehler, „Mini-Retro fehlgeschlagen: …“). Kein Wiederholen über Codex.

Doc-Kommentare nachziehen: `PrintProgram` (Zeilen 91–93: „in Codex der Übersetzer“ → nur noch Fallback) und `print_program`.

## Checkliste

- [ ] `print_program` nach „Zielverhalten“ umgebaut; Kommentare angepasst.
- [ ] ADR 031: Nachtrag-Zeile am Punkt „Druckmodus“: seit 2026-12-10 laufen Hilfsläufe von Codex-Sessions über Claude, der Codex-Weg (`codex/print.rs`) bleibt Fallback ohne gefundene `claude.exe`; Grund: Hilfsläufe endeten am Codex-Limit der Sessions.
- [ ] ADR 079: Nachtrag am Punkt „Hilfsaufrufe“ und in den Konsequenzen: Hilfsläufe einer Codex-Session laufen unter Claude (Haiku, Claude-Kontingent), der Verlauf einer Codex-Session geht damit an Anthropic; lokale Sessions bleiben lokal.
- [ ] `docs/code-map.md`: nur falls dort „Druckmodus ⇒ Betriebsart der Session“ steht, nachziehen.
- [ ] `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1` grün.
- [ ] Commit nach `docs/conventions/commits.md`.

## AK

- Quelltext: `print_program` für eine Codex-Session liefert bei gefundener `claude.exe` `codex: None` und `leading_args` leer.
- Quelltext: ohne `claude.exe` bleibt der Codex-Zweig erreichbar.
- ADR 031 und ADR 079 tragen den Nachtrag mit Datum 2026-12-10.
- Wirkung am laufenden Verwalter wird in Phase 5 belegt (Zeile in `own_runs` mit Claude-Modell).

## Report-Back
