# Phase 2 — Migration, Kassenbuch der Verwalter-Läufe

Rating: standard. Status: complete. Ergebnis: Migration 026 mit fünf Tabellen; jeder Einmal-Aufruf des Verwalters (Haiku bzw. gewähltes Modell im Druckmodus, Nebenfragen) schreibt Tokens und verfügbaren Betrag in `own_runs`; der Beleg zeigt sie unter „Läufe des Verwalters“.

## Kontext (vorher lesen)

- `README.md`: „Von mir gesetzt“ (Kassenbuch), „Kontrakt“ (`OwnRunSum`, Tabellen).
- `src-tauri/src/agents/claude/print.rs` (`ask_haiku`, `ask_model`, `run_print`, `structured_output`) und ihre Aufrufer: `src-tauri/src/commands/git.rs`, `src-tauri/src/commands/tldr.rs`, `src-tauri/src/report/mod.rs` (Ordnung des Review-Berichts), `src-tauri/src/sessions/registry/retro.rs` (Mini-Retro mit `ask_model`, Werkzeug-Retro mit `ask_haiku`), `src-tauri/src/sessions/registry/tldr.rs` (Titel und TL;DR), Proben `src-tauri/examples/report-probe.rs` und `retro-probe.rs` (rufen `run_print` direkt).
- `src-tauri/src/agents/claude/side.rs` (Nebenfragen; zählt Tokens bereits).
- `src-tauri/src/db/migrations.rs`, letzte Migration `025_session_operating_mode.sql`; Muster für ein Tabellenmodul: `src-tauri/src/db/session_links.rs`.
- `docs/knowledge/claude-stream-json.md` Abschnitt „Einmal-Aufruf im Druckmodus“: die JSON-Antwort trägt `usage`, `total_cost_usd`, `duration_ms`; Druckmodus läuft mit `--no-session-persistence`, also ohne Transkript.
- Vault-Fehlerklassen: `~/.claude/knowledge/systeme/sqlite.md` → `## Fehlerklassen` (Bullet „Eine lange Leseverbindung lässt das WAL unbegrenzt wachsen“: Schreibzugriffe kurz halten).

## Soll dieser Phase (Beschreibung des Ergebnisses, kein Nachweis, keine Abnahme)

1. Nach dem Start steht `PRAGMA user_version` auf 26; die fünf Tabellen existieren mit den Spalten unten.
2. Jeder erfolgreiche und jeder gescheiterte Einmal-Aufruf über `ask_model`/`ask_haiku` schreibt genau eine Zeile in `own_runs` (Zweck, Modell, Tokens, Betrag aus `total_cost_usd` in der Betriebsart Claude, sonst leer, `ok` 0/1).
3. `cargo run --example consumption-probe -- own-run <Datenbank-Kopie>` fährt einen echten Haiku-Aufruf mit kurzer Anweisung über `run_print` und `record_own_run` in die Kopie und druckt die geschriebene Zeile.
4. `consumption-probe -- <Transkript> --db <Datenbank-Kopie> --session <Session-ID>` zeigt die Läufe dieser Session im Beleg unter „Läufe des Verwalters“.
5. Beim Löschen einer Session und beim Löschen nach Frist (Aufbewahrung) verschwinden ihre Zeilen in `own_runs` und `consumption_summaries`.

## Checkliste

- [x] `src-tauri/src/db/migrations/026_consumption.sql`:
  - `own_runs(id INTEGER PRIMARY KEY, at REAL NOT NULL, purpose TEXT NOT NULL, model TEXT NOT NULL, session_id TEXT, project_id TEXT, implementation_id TEXT, phase_key TEXT, input_tokens INTEGER NOT NULL, cache_write_tokens INTEGER NOT NULL, cache_read_tokens INTEGER NOT NULL, output_tokens INTEGER NOT NULL, usd REAL, duration_ms INTEGER, ok INTEGER NOT NULL)`, Indizes auf `session_id` und `implementation_id`.
  - `consumption_summaries(session_id TEXT PRIMARY KEY, computed_at REAL NOT NULL, transcript_bytes INTEGER NOT NULL, transcript_modified REAL NOT NULL, first_call_at REAL NOT NULL, stage TEXT NOT NULL, model TEXT NOT NULL, calls INTEGER NOT NULL, usd REAL NOT NULL, start_context INTEGER NOT NULL, peak_context INTEGER NOT NULL, base_tokens INTEGER NOT NULL, compactions INTEGER NOT NULL, rewrites INTEGER NOT NULL, themes TEXT NOT NULL, skills TEXT NOT NULL, base_parts TEXT NOT NULL, usd_buckets TEXT NOT NULL DEFAULT '{}', rule_files TEXT NOT NULL DEFAULT '{}')` (`usd_buckets` und `rule_files` füllt Phase 9; JSON-Spalten: `themes` = `{Thema: usd}`, `skills` = `{Skill: [[ms, Zeichen], …]}`, `base_parts` = `{"Skill-Liste": Zeichen, "Systemwerkzeuge": Zeichen, "Anweisungen:<Datei>": Zeichen, …}`), Index auf `first_call_at`.
  - `consumption_marks(id INTEGER PRIMARY KEY, date TEXT NOT NULL, label TEXT NOT NULL, created_at REAL NOT NULL, created_by TEXT NOT NULL)` (`created_by` = `"user"` oder Session-ID).
  - Für Phase 9: `quota_samples(id INTEGER PRIMARY KEY, at REAL NOT NULL, source TEXT NOT NULL, five_hour REAL, seven_day REAL, resets_at INTEGER, limited INTEGER NOT NULL, session_id TEXT)` mit Index auf `at` und eindeutigem Teil-Index `ON quota_samples(source, resets_at) WHERE source = 'transcript'`; `context_probes(id INTEGER PRIMARY KEY, at REAL NOT NULL, workspace TEXT NOT NULL, label TEXT, total INTEGER NOT NULL, parts TEXT NOT NULL)` (`parts` = JSON `{Kategorie: Tokens, "Datei:<Pfad>": Tokens, "Skill:<Name>": Tokens}`) mit Index auf `workspace`.
  - In `migrations.rs` eintragen.
- [x] `src-tauri/src/db/own_runs.rs`: `insert`, `sums_for_session(session_id)`, `sums_for_implementation(implementation_id)`, `sums_for_project(project_id)` (gruppiert nach `purpose` und `model` → `OwnRunSum`), `delete_for_session`.
- [x] `src-tauri/src/db/consumption.rs`: in dieser Phase nur `delete_for_session` für `consumption_summaries`; der Rest kommt in Phase 3.
- [x] `print.rs`: `run_print` liefert `PrintAnswer { structured: Value, usage: Option<PrintUsage> }`; `PrintUsage { model: String, input: u64, cache_write: u64, cache_read: u64, output: u64, usd: Option<f64>, duration_ms: Option<u64> }` aus `usage.input_tokens`, `usage.cache_creation_input_tokens`, `usage.cache_read_input_tokens`, `usage.output_tokens`, `total_cost_usd`, `duration_ms` und dem ersten Schlüssel von `modelUsage`. `structured_output` bleibt für den Fehlerfall.
- [x] `print.rs`: neuer Typ `OwnRun { purpose: &'static str, session_id: Option<String>, project_id: Option<String>, implementation_id: Option<String>, phase_key: Option<String> }`; `ask_model` und `ask_haiku` bekommen `run: &OwnRun` und persistieren erfolgreiche und fehlgeschlagene Läufe; `usd` nur ohne `program.backend` und ohne `program.codex`.
- [x] Aufrufer angepasst: `commands/git.rs` → `commit_message`; `commands/tldr.rs` und `registry/tldr.rs` → `tldr_session` bzw. `tldr_project`; `report/mod.rs` → `report_tidy` mit Umsetzung und Phase; `registry/retro.rs` → `mini_retro` bzw. `tool_retro` mit Session und Projekt.
- [x] `side.rs`: jede Nebenfrage schreibt `side_question` mit gezählten Tokens und verfügbarem Betrag.
- [x] Proben `report-probe.rs` und `retro-probe.rs` verwenden `PrintAnswer.structured`.
- [x] Löschen: Kassenbuch und gespeicherter Beleg werden beim Session-Löschen und beim Löschen nach Frist entfernt.
- [x] `consumption/receipt.rs`: `receipt_for_session(database, session_id)` lädt die Kassenbuch-Summen, zählt bekannte Beträge mit und ergänzt je Zweck eine Untergruppe unter „Läufe des Verwalters“.
- [x] `consumption-probe`: Modi `own-run <Datenbank-Kopie>` und `--db <Kopie> --session <ID>`.
- [x] `docs/code-map.md` beschreibt Migration 26 und Kassenbuch-Module; `docs/glossary.md` definiert Läufe des Verwalters.
- [x] `powershell -File scripts/check.ps1` grün.
