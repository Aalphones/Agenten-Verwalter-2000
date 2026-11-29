# Phase 3 — Vollständiges Löschen nach der Frist, Verdichten der Datenbank

## Kontext

Lesen: [README.md](README.md) (Kontrakt, Sperre, „Von mir gesetzt“), Ergebnis von Phase 2 (`src-tauri/src/retention/`), `src-tauri/src/sessions/registry/restore.rs` (`restore_project`), `src-tauri/src/sessions/registry.rs` → `delete_session` (Muster für das Löschen einer Session samt `McpAccess::forget`), `src-tauri/src/db/projects.rs`, `src-tauri/src/db/sessions.rs` (`load_for_project`, `delete`, Spalten `workspace_dir`, `cli_scratchpad_dir`), `src-tauri/src/db/implementations.rs`, `src-tauri/src/agents/claude/locate.rs` (`has_transcript`, `config_dir`), `src-tauri/src/codex/mod.rs` (Thread-Datei `<Datenordner>\codex\<id>.json`), `src-tauri/src/standalone/mod.rs` (`transcript_path`), `src-tauri/src/notes/mod.rs` (`<Datenordner>\notizen\<Vorhaben-ID>.txt`), `src-tauri/src/report/mod.rs` (`report_dir`), `src-tauri/src/mcp_access/mod.rs` (`forget`), `src-tauri/src/db/mod.rs` (Sperr-Reihenfolge).

Fehlerklasse aus dem Vault (`systeme/sqlite` → „Fehlerklassen“): Kopier- und Neubau-Läufe einer großen Datei kosten Zeit und blockieren. Prüfpunkt hier: `VACUUM` läuft nur beim Start, vor `SessionRegistry::restore`, nie im Betrieb.

Welche Zeilen von selbst mitgehen (belegt an einer Kopie, 27.11.2026): das Löschen einer Session löscht über `ON DELETE CASCADE` ihre Zeilen in `chat_entries`, `tool_details`, `background_items`, `session_repositories`, `session_ticket_worktrees`, `session_commits`, `session_files`, `session_links`; das Löschen des Vorhabens löscht `implementations` und darüber Phasen, Stationen, Änderungen, `report_entries`, `report_phases`. **Nicht** von selbst: `command_runs` (kein Fremdschlüssel) — von Hand über `project_id`.

## Ablauf `purge_due(app, database, days)`

`cutoff = now_ms − days × 86 400 000`. Kandidaten: `SELECT id FROM projects WHERE archived_at IS NOT NULL AND archived_at < cutoff`. Je Kandidat:

1. `archive_gate` der Registry sperren (`app.state::<SessionRegistry>()`), bis das Vorhaben fertig ist.
2. Zeile neu lesen; ist `archived_at` jetzt `NULL` oder nicht mehr kleiner als `cutoff` → überspringen.
3. Sammeln: Sessions des Vorhabens (ID, `workspace_dir`, `cli_scratchpad_dir`), IDs seiner Umsetzungen (`SELECT id FROM implementations WHERE project_id = ?1`).
4. **Workspace prüfen:** der Pfad muss nach `fs::canonicalize` direkt in `<Datenordner>\workspaces` liegen (Elternordner gleich, nicht nur Präfix) — sonst Vorhaben überspringen und protokollieren. Enthält er einen Unterordner ohne führenden Punkt, in dem `.git` existiert → Vorhaben überspringen und protokollieren.
5. **Dateien löschen**, jeder Schritt für sich, Fehler protokollieren und weitermachen:
   - Workspace-Ordner (`fs::remove_dir_all`).
   - `<Datenordner>\notizen\<Vorhaben-ID>.txt`.
   - je Umsetzung `report::report_dir(app, id)`.
   - je Session: `McpAccess::forget(id)` (falls der Zustand existiert), `<Datenordner>\codex\<id>.json`, `standalone::transcript_path(id)`, das Kommandozeilen-Transkript, das Temp-Scratchpad.
   - **Kommandozeilen-Transkript:** in jedem Ordner direkt unter `<config_dir>\projects` die Datei `<id>.jsonl` und den Ordner `<id>` löschen, wenn vorhanden; ist der Projektordner danach leer, ihn mit `fs::remove_dir` entfernen (nicht `remove_dir_all` — ein Ordner `memory` darin bleibt). Dafür `config_dir` in `locate.rs` auf `pub(crate)` stellen und daneben `pub fn remove_transcript(session_id: &str)` anlegen.
   - **Temp-Scratchpad:** `cli_scratchpad_dir` nur löschen, wenn der letzte Pfadteil `scratchpad` heißt und der Elternordner genau die Session-ID als Namen trägt; dann den Elternordner mit `fs::remove_dir_all` entfernen. Sonst nichts tun.
6. Existiert der Workspace-Ordner noch → dieses Vorhaben abbrechen, Zeilen bleiben, nächster Lauf versucht es erneut.
7. **Datenbank**, eine Transaktion: `DELETE FROM sessions WHERE project_id = ?1`, `DELETE FROM command_runs WHERE project_id = ?1`, `DELETE FROM projects WHERE id = ?1 AND archived_at IS NOT NULL`. Betrifft das letzte `DELETE` keine Zeile → Transaktion verwerfen.

Rückgabe: Zahl der vollständig gelöschten Vorhaben; eine Zeile je Vorhaben nach `eprintln!` („Aufbewahrung: Vorhaben <Name> gelöscht“ bzw. der Grund fürs Überspringen).

`run_once` (aus Phase 2) ruft nach dem Ausdünnen, wenn `archive_purge` an ist, `purge_due(app, database, settings.archive_purge_days)`. `preview(database, days)` zählt dieselben Kandidaten und deren Sessions, ohne etwas zu ändern.

## Nebenbefund: Löschen der letzten Session lässt den Workspace liegen

Verstanden, was heute passiert: `SessionRegistry::delete_session` (`src-tauri/src/sessions/registry.rs`) löscht die Zeile der Session, bei der letzten Session auch das Vorhaben, und räumt nur alte App-Worktrees ab (`schedule_worktree_cleanup`). Der Workspace-Ordner, die Notiz, Berichtsbilder, Transkripte und das Temp-Scratchpad bleiben für immer liegen — und sind danach über keine Zeile mehr auffindbar.

Änderung: Ist die gelöschte Session die letzte des Vorhabens (`is_last`), ruft `delete_session` nach dem Entfernen aus dem Speicher `retention::purge::purge_files` für dieses Vorhaben — mit denselben Prüfungen wie in Schritt 4 (Workspace direkt in `<Datenordner>\workspaces`, kein Unterordner mit `.git`). Die dafür nötigen Angaben (Sessions mit `workspace_dir` und `cli_scratchpad_dir`, IDs der Umsetzungen) werden **vor** dem Löschen der Zeilen gelesen. Der Aufruf läuft in einem eigenen Thread `retention-delete`, der wie `schedule_worktree_cleanup` zuerst `KILL_GRACE + CLEANUP_MARGIN` wartet, damit der Agent beendet ist. Scheitert das Löschen eines Ordners, geht eine Zeile nach `eprintln!`; die Datenbankzeilen bleiben gelöscht. Unabhängig von beiden Schaltern — der Benutzer hat das Löschen selbst ausgelöst. Wird eine Session gelöscht, die **nicht** die letzte ist, ändert sich nichts.

## Verdichten

`compact_if_worthwhile(database)`: liest `PRAGMA freelist_count`, `PRAGMA page_count`, `PRAGMA page_size`. Ist `archive_purge` an **und** `freelist_count × 5 ≥ page_count` **und** `freelist_count × page_size ≥ 50 × 1024 × 1024`, führt es `VACUUM` aus. Aufruf in `lib.rs` → `setup` direkt nach `Database::open`, vor `SessionRegistry::restore`. Ein Fehler geht nach `eprintln!`, die App startet weiter.

## Akzeptanzkriterien

- Prüfprogramm `retention-probe purge <Datenbank-Kopie> <Tage> [--dry]` druckt je fälligem Vorhaben Name, Sessions und die Pfade, die es löschen würde; ohne `--dry` löscht es **nur die Zeilen in der Kopie**, keine Dateien (das Programm bekommt keinen `AppHandle`; die Datei-Schritte liegen dafür in einer Funktion `purge_files(...)`, die das Prüfprogramm nicht ruft). Danach gilt in der Kopie: keine Zeile in `chat_entries`, `tool_details`, `background_items`, `command_runs`, `implementations`, `report_entries` verweist auf ein gelöschtes Vorhaben oder eine gelöschte Session.
- Probe der Datei-Schritte ohne Eingriff in die echte Datenbank: die Umgebungsvariable `VERWALTER_RETENTION_NOW_OFFSET_DAYS` (nur wirksam in einem Debug-Bau, also `pnpm tauri dev`) verschiebt „jetzt“ für den Lauf um so viele Tage. 🔴 Diese Probe löscht echte archivierte Vorhaben — sie läuft nur, wenn der Benutzer sie ausdrücklich freigibt; sonst gilt das Kriterium als über `retention-probe purge --dry` und Code-Abgleich belegt und steht als Lücke im Report-Back.
- Ein aktives Vorhaben und ein archiviertes innerhalb der Frist sind nach demselben Lauf unverändert.
- `restore_project` hält `archive_gate`; ein Lauf, der währenddessen dasselbe Vorhaben erreicht, überspringt es nach Schritt 2.
- Ein Workspace außerhalb von `<Datenordner>\workspaces` oder mit einem `.git`-Unterordner wird nicht gelöscht, die Zeilen bleiben.
- `compact_if_worthwhile` führt bei abgeschaltetem `archive_purge` nie `VACUUM` aus.
- Nach dem Löschen der letzten Session eines Vorhabens über die Oberfläche sind dessen Workspace-Ordner, Notiz, MCP-Datei und Transkript verschwunden — auch bei beiden Schaltern auf aus. Das Löschen einer Session, die nicht die letzte ist, lässt den Workspace unberührt.

## Checkliste

- [x] `src-tauri/src/sessions/registry.rs`: Feld `archive_gate: Mutex<()>`, `lock_archive_gate`; `registry/restore.rs`: Sperre am Anfang von `restore_project` nehmen und bis zum Ende halten.
- [x] `src-tauri/src/agents/claude/locate.rs`: `config_dir` → `pub(crate)`, neue Funktion `remove_transcript`.
- [x] `src-tauri/src/retention/purge.rs`: `purge_due`, `purge_files`, `preview` nach dem Ablauf oben; `model.rs`: `RetentionPreview` mit TS-Binding.
- [x] `src-tauri/src/retention/mod.rs`: `run_once` um den Aufruf erweitern; `compact_if_worthwhile`; Zeitquelle `now_ms()` des Moduls berücksichtigt `VERWALTER_RETENTION_NOW_OFFSET_DAYS` nur bei `cfg!(debug_assertions)`.
- [x] `src-tauri/src/sessions/registry.rs` → `delete_session`: bei `is_last` die Datei-Schritte nach dem Abschnitt „Nebenbefund“ anschließen; den Doc-Kommentar der Funktion nachziehen.
- [x] `src-tauri/src/lib.rs`: Aufruf von `compact_if_worthwhile` nach `Database::open`.
- [x] `src-tauri/src/commands/retention.rs`: `retention_preview(days)`; in `lib.rs` im `invoke_handler` registrieren; `pnpm bindings`; Wrapper `src/lib/retention.ts`.
- [x] `src-tauri/examples/retention-probe.rs`: Unterbefehl `purge`.
- [x] `AGENTS.md`: Zeilen für `retention-probe purge` und `VERWALTER_RETENTION_NOW_OFFSET_DAYS`. `docs/code-map.md`: Zeile „Aufbewahrung“ vervollständigen.
- [x] `pnpm check` grün.

## Report-Back

**Stand:** umgesetzt am 29.11.2026, `pnpm check` grün.

**Belegt:**

- Datenbank-Kopie, Frist 3 Tage: `--dry` nennt 163 Vorhaben mit 1295 Sessions; der Lauf an der Kopie löscht 163. Danach keine verwaiste Zeile in `sessions`, `chat_entries`, `tool_details`, `background_items`, `command_runs`, `implementations`, `report_entries`; `foreign_key_check` leer; die 21 übrigen (aktiven und jungen) Vorhaben sind unverändert.
- Schutzprüfungen an einem nachgebauten Benutzerordner: von 9 fälligen sind 3 löschbar (gewöhnlich; `.git` nur in einem Punktordner; Workspace fehlt), 6 werden übersprungen (Unterordner mit `.git`, Junction, geteilt trotz anderer Groß-/Kleinschreibung, verschachtelt, außerhalb, `workspaces\..`). Falsch benanntes Temp-Scratchpad und der Ordner `memory` stehen nicht in der Pfadliste. Der Lauf an der Kopie ließ alle Dateien liegen.
- Tage-Versatz 400 bei Frist 365: 176 fällig, ohne Versatz 0 (am Prüfprogramm).
- `compact`: Schalter aus → Datei unverändert (754 MB trotz 86 % freier Seiten); an → 98 MB in 0,9 s, kein WAL; zweiter Lauf ändert nichts.
- Die echte Datenbank lehnt das Prüfprogramm ab.
- Echte Daten (an der Kopie): kein geteilter Workspace, kein Vorhaben mit mehr als einem.

**Lücken:**

- Die Datei-Schritte (`purge_files`, Aufräumen nach dem Löschen der letzten Session) sind nie gelaufen. Das Kriterium „Löschen über die Oberfläche“ ist nur am Code geprüft; der Dev-Lauf mit `VERWALTER_RETENTION_NOW_OFFSET_DAYS` wurde nicht freigegeben und lief nicht.
- Wiederherstellen während eines Laufs ist nur am Code geprüft (Sperre und erneutes Lesen).

**Grenzen:**

- Dateien früher einzeln gelöschter Sessions (Transkript, MCP-Datei, Temp-Scratchpad) kennt keine Zeile mehr; sie bleiben liegen.
- Wird die App innerhalb von rund 6 s nach dem Löschen der letzten Session beendet, bleiben die Dateien liegen.
- Verschwindet der Workspace nur teilweise, sind Notiz und Transkripte schon gelöscht, die Zeilen bleiben bis zum nächsten Lauf; ein dazwischen wiederhergestelltes Vorhaben wäre unvollständig.

**Abweichungen:**

- Zwei zusätzliche Schutzprüfungen: der Workspace muss selbst ein gewöhnlicher Ordner sein (keine Verknüpfung), und kein anderes Vorhaben darf ihn nennen (ADR 078).
- Nach dem Löschen der letzten Session laufen Worktree-Aufräumen und Datei-Löschen nacheinander im Thread `retention-delete` (`purge_after_delete`), statt in zwei Threads gegeneinander.
- `VACUUM` mit anschließendem `wal_checkpoint(TRUNCATE)`; Prüfprogramm zusätzlich mit `compact <Datenbank-Kopie>`.
- Die gesammelten Session-Pfade heißen `SessionPaths`.
