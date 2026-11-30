# Phase 3 — Anweisungspaket für Codex

## Kontext

Lesen: [README.md](README.md) (Entscheidungen, Konfidenz „Größe des Anweisungspakets“), `docs/decisions/031-codex.md` (Abschnitte „Anweisungen“, „Skills und Befehle“), `docs/knowledge/codex-app-server.md`. Code: `src-tauri/src/codex/instructions.rs` (heute: Zusatz + `AGENTS.md` der `--add-dir`-Ordner), `src-tauri/src/codex/session.rs` (`add_instructions`, `thread/start`, `thread/resume`), `src-tauri/src/codex/input.rs` (Skill-Einträge, Spiegel-Prüfung `~/.codex/skills` ab Zeile ~171), `src-tauri/src/standalone/prompt.rs` (`system_prompt`, `skill_list` — Vorbild für Reihenfolge und Texte), `standalone/memory.rs` (`collect`), `standalone/style.rs` (`load`), `standalone/args.rs`, `standalone/session.rs` (Bildung von `skill_roots` aus `add_dirs`, Zeile ~180), `standalone/invocation.rs` (`render`), `src-tauri/src/skills/mod.rs` (`collect`, `find_file`, `search_roots`, `entries_in`), `src-tauri/src/agents/claude/process.rs` (`station_style`, `--settings {"outputStyle":"station"}`), `src-tauri/src/sessions/registry.rs` (`start_process`: `station_style`). Werkzeug: [artifacts/codex-probe.cjs](artifacts/codex-probe.cjs).

Fehlerklassen geprüft (Vault: `werkzeuge/claude-code`, `protokolle/mcp`): keine einschlägig.

**Was heute passiert (verstanden):** Codex lädt `~/.codex/AGENTS.md` (2 KB, verweist auf den Master-Ordner) und die `AGENTS.md` des Arbeitsordners selbst; der Verwalter gibt nur seinen Zusatz und die `AGENTS.md` der Repositories als `developerInstructions` mit. Skills kommen über die Kopie in `~/.codex/skills`, die `setup.cmd` anlegt; `input.rs` schickt einen `skill`-Eintrag nur, wenn der Skill dort gespiegelt ist, weil Codex andere Pfade still verwirft — sonst geht der Skill als Text. Der autarke Agent baut dagegen das volle Paket selbst (`standalone::prompt`). Diese Phase gibt Codex dasselbe Paket; die Kopie wird in Phase 10 entfernt.

## Akzeptanzkriterien

- `developer_instructions` liefert in dieser Reihenfolge: Ausgabestil (`# Output style: <Name>` + Text), Skill-Liste mit Pfaden, je Anweisungsdatei `Contents of <Pfad>:` + Inhalt (dieselben Dateien wie `standalone::memory::collect`), `AGENTS.md` der Repositories (wie heute), Zusatz des Verwalters.
- In einer Station mit installiertem Stil `station` steht dessen Text statt des Benutzer-Stils (wie bei Claude); dafür gilt `station_style` auch für Codex-Stationen.
- Ein `/name`-Aufruf eines Skills geht immer als Text (`standalone::invocation::render`); die Spiegel-Prüfung auf `~/.codex/skills` ist entfernt.
- `cargo run --example codex-instructions-probe -- <Arbeitsordner> [--add-dir <Ordner> …]` druckt Größe in Bytes, geschätzte Tokens und die Abschnittsköpfe, mit `--full` das ganze Paket.
- Größen-Check (Konfidenz): Paket für den Arbeitsordner eines Vorhabens mit `--add-dir C:\Users\sasch\develop\verwalter` nach `<Scratchpad>\paket.txt`; `node artifacts/codex-probe.cjs --codex <codex.exe> --cwd <Scratchpad> --instructions <Scratchpad>\paket.txt --prompt "Wie heißt die letzte Datei, deren Inhalt du in deinen Vorgaben siehst, und was steht in ihrer ersten Zeile?"` beantwortet die Frage richtig. Größe und Antwort stehen im Report-Back. Antwortet Codex falsch oder bricht ab: Stopp, Befund in `FINDINGS.md`, Rückfrage an den Benutzer (kein eigenes Kürzen).
- `pnpm check` grün.

## Checkliste

- [ ] `src-tauri/src/skills/mod.rs`: `pub fn collect_with_files(home: &Path, repositories: &[(String, PathBuf)]) -> Vec<(SkillInfo, PathBuf)>` aus `search_roots` + `entries_in` (gleiche Reihenfolge wie `collect`).
- [ ] `src-tauri/src/standalone/style.rs`: `pub fn load_named(home: &Path, name: &str) -> Option<(String, String)>` — liest den Stil `name` aus denselben Ordnern wie `load` (dort nachsehen, wie `load` den Namen in eine Datei auflöst, und diesen Teil als gemeinsame Hilfe herausziehen).
- [ ] `src-tauri/src/standalone/args.rs`: `--settings <json>` auswerten; `outputStyle` als `pub output_style: Option<String>` in `AgentArgs` (unlesbares JSON → `None`, kein Fehler).
- [ ] `src-tauri/src/codex/instructions.rs`: `pub fn developer_instructions(args: &AgentArgs, cwd: &Path, home: &Path) -> Option<String>` mit den Abschnitten aus den AK; Stil: `args.output_style` → `load_named`, sonst `style::load(home, cwd, &args.add_dirs)`; Skill-Liste nur `SkillKind::Skill`, Text: „The following skills are available. When one matches the task, read its file and follow it:“ und je Skill `- <name>: <description> (<Pfad>)`; `skill_roots` aus `args.add_dirs` wie in `standalone/session.rs`. Bestehende `agents_section` bleibt. Modul-Kommentar anpassen (Paket aus derselben Quelle wie der autarke Agent, ADR 079).
- [ ] `src-tauri/src/codex/session.rs` `add_instructions`: neue Signatur aufrufen (`home` wie an anderer Stelle im Übersetzer ermittelt).
- [ ] `src-tauri/src/codex/input.rs`: Spiegel-Prüfung (`~/.codex/skills`) und den Zweig für `skill`-Einträge entfernen; Skills und Befehle gehen als gerenderter Text. Doc-Kommentare nachziehen.
- [ ] `src-tauri/src/sessions/registry.rs` `start_process`: `station_style` ohne die Bedingung `codex_exe.is_none()` (lokale Betriebsarten bleiben ausgenommen).
- [ ] `src-tauri/examples/codex-instructions-probe.rs` (Muster: andere Beispiele in `src-tauri/examples/`): baut `AgentArgs` aus den Argumenten, ruft `developer_instructions`, druckt nach AK. Eintrag in der Befehlstabelle von `AGENTS.md`.
- [ ] Größen-Check nach AK fahren, Ergebnis ins Report-Back.
- [ ] ADR 079 Abschnitt „Anweisungspaket für Codex“; ADR 031 bekommt unter „Anweisungen“ und „Skills und Befehle“ je eine Zeile „Ersetzt durch ADR 079“. `docs/code-map.md` Zeile Codex (`instructions` baut das volle Paket). `docs/knowledge/codex-app-server.md`: Abschnitt „Eigenheiten“ → Skills gehen als Text.
- [ ] `pnpm check` grün.

## Report-Back
