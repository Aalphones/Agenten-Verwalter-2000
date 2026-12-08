# Phase 1 — Hintergrundbefehle: Befehl zeigen, Live-Ausgabe reparieren, PowerShell wie Bash

## Kontext

- Plan-README (Befund, Kontrakt).
- `src-tauri/src/agents/claude/translate.rs`: `output_file_of` (Z. ~718), `remember_bash` (Z. ~310), `task_started` (Z. ~152), `handle_user` (Z. ~341), Konstanten `BASH_TOOL`/`POWERSHELL_TOOL`, `is_shell_tool`.
- `src-tauri/src/background/model.rs` (`BackgroundItem`), `src-tauri/src/sessions/registry.rs`: `start_background` (Z. ~3791), Ereignisse `CommandStarted`/`TaskStarted` (Z. ~3597–3653), Struktur `NewBackground`.
- `src-tauri/src/agents/event.rs`: `CommandStarted`, `TaskStarted`.
- `src/features/chat/BackgroundLine.tsx`, `src/features/chat/BackgroundDetail.tsx`, `src/features/chat/ToolDetail.tsx` (Bauteil `DetailBlock`, Styles `ToolDetail.css`).
- `docs/conventions/rust.md`, `react.md`, `typescript.md`.

## AK

1. `output_file_of("Command running in background with ID: b1. Output is being written to: C:\\X\\tasks\\b1.output. You will be notified when it completes.")` liefert `C:\X\tasks\b1.output`; ein Pfad ohne Folgesatz bleibt unverändert; ein Pfad mit Leerzeichen (`C:\Users\A B\tasks\b1.output`) bleibt ganz.
2. Aufgeklappter Hintergrundbefehl (Bash und PowerShell) zeigt oben einen Block „Befehl“ mit dem vollständigen Befehl (mehrzeilig, Kopieren-Knopf), darunter wie bisher Zustand und Ausgabe.
3. Ein PowerShell-Aufruf im Vordergrund erzeugt wie Bash einen Befehls-Eintrag; einer mit `run_in_background` bekommt den Befehl als Titel und die Beschreibung als `description`.
4. Die Zeile eines Hintergrundbefehls nennt `item.tool` (`Bash`/`PowerShell`), bei `None` weiter „Bash“.

## Checkliste

- [x] `output_file_of`: Pfad endet hinter dem letzten Vorkommen von `.output` in der Zeile (`rfind(".output")`, Ende = Fund + 7); ohne `.output` wie bisher die Zeile, abschließender `.` entfernt. Bestehende Rust-Tests in `translate.rs` anpassen, falls einer den alten Wortlaut prüft.
- [x] `remember_bash`: statt `name != BASH_TOOL` → `!is_shell_tool(name)`; Funktion in `remember_shell` umbenennen, `BashCall` bleibt (Kommentar: gilt für Bash und PowerShell).
- [x] `BackgroundItem.tool: Option<String>` mit `#[serde(default)]`; `NewBackground` bekommt `tool`; `AgentEvent::CommandStarted` und `TaskStarted` tragen `tool: Option<String>` — `CommandStarted` aus dem Werkzeugnamen, `TaskStarted` für Prozesse aus `bash_calls` (neues Feld `BashCall.tool`), für Subagenten `Some("Agent")`. Alle Stellen, die `AgentEvent::CommandStarted`/`TaskStarted` bauen (auch `standalone/` und `codex/`, per Grep), setzen das Feld.
- [x] `pnpm bindings`.
- [x] `ToolDetail.tsx`: `DetailBlock` exportieren (unverändert), damit `BackgroundDetail` ihn nutzt.
- [x] `BackgroundDetail.tsx`: für `kind !== 'subagent'` vor `renderOutput()` `<DetailBlock label="Befehl" text={item.title} notice={null} />`. `ToolDetail.css` dort importieren.
- [x] `BackgroundLine.tsx`: `Bash` → `{item.tool ?? 'Bash'}`.
- [x] 🟡-Check aus der README (PowerShell-`task_started`) fahren, Ergebnis ins Report-Back.
- [x] `docs/glossary.md`/`docs/code-map.md` nur, falls ein neuer Begriff entsteht (sonst nichts).
- [x] `pnpm check` grün (`scripts/check.ps1`).

## Report-Back

Claude Code 2.1.334 meldete für einen PowerShell-Aufruf mit `run_in_background: true` ein `task_started` mit `task_type: "local_bash"` und `is_backgrounded: true`. Der Pfad stand im Werkzeug-Ergebnis und endete vor dem Folgesatz „You will be notified …“. Geprüft mit der lokalen Claude-Kommandozeile, die aufgeklappte Zeile wurde in der Desktop-App nicht angesehen.
