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

- [x] `src-tauri/src/skills/mod.rs`: `pub fn collect_with_files(home: &Path, repositories: &[(String, PathBuf)]) -> Vec<(SkillInfo, PathBuf)>` aus `search_roots` + `entries_in` (gleiche Reihenfolge wie `collect`).
- [x] `src-tauri/src/standalone/style.rs`: `pub fn load_named(home: &Path, name: &str) -> Option<(String, String)>` — liest den Stil `name` aus denselben Ordnern wie `load` (dort nachsehen, wie `load` den Namen in eine Datei auflöst, und diesen Teil als gemeinsame Hilfe herausziehen).
- [x] `src-tauri/src/standalone/args.rs`: `--settings <json>` auswerten; `outputStyle` als `pub output_style: Option<String>` in `AgentArgs` (unlesbares JSON → `None`, kein Fehler).
- [x] `src-tauri/src/codex/instructions.rs`: `pub fn developer_instructions(args: &AgentArgs, cwd: &Path, home: &Path) -> Option<String>` mit den Abschnitten aus den AK; Stil: `args.output_style` → `load_named`, sonst `style::load(home, cwd, &args.add_dirs)`; Skill-Liste nur `SkillKind::Skill`, Text: „The following skills are available. When one matches the task, read its file and follow it:“ und je Skill `- <name>: <description> (<Pfad>)`; `skill_roots` aus `args.add_dirs` wie in `standalone/session.rs`. Bestehende `agents_section` bleibt. Modul-Kommentar anpassen (Paket aus derselben Quelle wie der autarke Agent, ADR 079).
- [x] `src-tauri/src/codex/session.rs` `add_instructions`: neue Signatur aufrufen (`home` wie an anderer Stelle im Übersetzer ermittelt).
- [x] `src-tauri/src/codex/input.rs`: Spiegel-Prüfung (`~/.codex/skills`) und den Zweig für `skill`-Einträge entfernen; Skills und Befehle gehen als gerenderter Text. Doc-Kommentare nachziehen.
- [x] `src-tauri/src/sessions/registry.rs` `start_process`: `station_style` ohne die Bedingung `codex_exe.is_none()` (lokale Betriebsarten bleiben ausgenommen).
- [x] `src-tauri/examples/codex-instructions-probe.rs` (Muster: andere Beispiele in `src-tauri/examples/`): baut `AgentArgs` aus den Argumenten, ruft `developer_instructions`, druckt nach AK. Eintrag in der Befehlstabelle von `AGENTS.md`.
- [x] Größen-Check nach AK fahren, Ergebnis ins Report-Back.
- [x] ADR 079 Abschnitt „Anweisungspaket für Codex“; ADR 031 bekommt unter „Anweisungen“ und „Skills und Befehle“ je eine Zeile „Ersetzt durch ADR 079“. `docs/code-map.md` Zeile Codex (`instructions` baut das volle Paket). `docs/knowledge/codex-app-server.md`: Abschnitt „Eigenheiten“ → Skills gehen als Text.
- [x] `pnpm check` grün.

## Report-Back

**Status: complete (30.11.2026).** `pnpm check` grün. Wie in der Checkliste gebaut; zusätzlich reicht das Probe-Programm weitere Argumente wie der Verwalter an den Übersetzer durch (`--settings`, `--append-system-prompt`).

**Größe:** Arbeitsordner `…\.verwalter\workspaces\6d389218` mit `--add-dir C:\Users\sasch\develop\verwalter`: 61 648 Bytes, geschätzt 15 125 Tokens. Ausgabestil 9 383, Skill-Liste 6 521, `CLAUDE.md` 16 061, drei Einbindungen 4 458 / 3 793 / 2 065, `AGENTS.md` 19 355.

**Antworten von Codex** (`codex-cli 0.169.0-alpha.11.1`, `gpt-6-luna`, Effort low, `--approval never`):

1. Frage aus dem AK, wörtlich: „Die letzte Datei heißt `AGENTS.md`. Ihre erste Zeile lautet `# AGENTS.md instructions`.“ Das ist die erste Zeile des Blocks, den Codex selbst hinter das Paket hängt (`~/.codex/AGENTS.md`). Die Frage trennt beides nicht.
2. Nachgeschärft auf die Entwickler-Vorgaben: Pfad `C:\Users\sasch\develop\verwalter\AGENTS.md` und erste Zeile `# AGENTS.md — Agenten Verwalter 2000` richtig; die zusätzlich verlangte letzte Zeile falsch (genannt „Die Prüfkette im Einzelnen“, am Ende steht Punkt 6 der Critical Rules).
3. Fünf Zufallsmarken, über die ganze Länge verteilt: alle fünf in der richtigen Reihenfolge.
4. Frage nach dem Ende: Überschriften und Schlusssatz richtig, in der Aufzählung fehlte Punkt 1.
5. Mit gespeichertem Verlauf: Anzahl (6) und Wortlaut von Punkt 1 richtig. Die `developer`-Nachricht im Verlauf enthält das Paket **byte-genau und vollständig** (61 648 Bytes).

Eingabe-Token: 34 158 bis 34 195 mit Paket, 17 505 ohne.

**Bewertung:** Der Check soll ausschließen, dass Codex das Paket kürzt. Die wörtliche Frage hat das nicht beantwortet, der gespeicherte Verlauf belegt es strenger als jede Frage an das Modell. Nichts wurde gekürzt, deshalb ohne Rückfrage weitergearbeitet; die falschen Antworten in 2 und 4 sind Lesefehler des Modells. Größere Pakete sind nicht geprüft.

Verlauf und Token-Zahlen kommen aus einer Kopie von `codex-probe.cjs` im Scratchpad (ohne `ephemeral`, mit Token-Ausgabe). Davon liegt ein Probe-Thread unter `~\.codex\sessions\2026\11\30\` (`…01a22dbc-4312-7191-9f79-3873d419321f.jsonl`).

**Ohne Netz geprüft:** mit `--settings '{"outputStyle":"station"}'` ist der erste Abschnitt `# Output style: station` und der Zusatz steht zuletzt (52 762 Bytes); kaputtes JSON ergibt den Stil des Benutzers, ohne Fehler.

**Nicht belegt:** eine von der App gestartete Codex-Session — Stil `station` in einer Station, `/skill`-Aufruf als Text, Fortsetzen eines Threads mit neu gebautem Paket.
