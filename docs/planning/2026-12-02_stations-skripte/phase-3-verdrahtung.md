# Phase 3 — Verdrahtung: Start, Gate, Abschluss; Doku und ADR

Rating: standard · Modell: sonnet · Status: complete

## Kontext

- `README.md` dieses Plans → „Kontrakt“, „Von mir gesetzt“, „Konfidenz-Ausweis“ (erster Punkt: Dauer im MCP-Thread).
- `docs/conventions/rust.md`, `docs/conventions/commits.md`, `docs/decisions/075-bericht-zustand.md` (wie die Berichtslücke eine Fertigmeldung ablehnt).
- Phase 2: `src-tauri/src/station_hooks/` (`run_hook`, `HookPoint`, `HookContext`, `HookReport`).
- Einhängepunkte:
  - Start: `start_claimed` in `src-tauri/src/implementation/start.rs` (~250). Zwischen Vault-Zeilen (~309–318) und `first_message` (~319) den Start-Hook laufen lassen. Repos und Workspace aus `registry.changes_input(&created.id, ChangesReach::Project)` (liefert `ChangesInput { workspace, repositories: Vec<SessionRepository { name, repository_path, … }> }`, `src-tauri/src/changes/mod.rs:46`, `src-tauri/src/worktrees/mod.rs:72`); scheitert das, Zeile ins Session-Protokoll (`registry.log_session_line`) und ohne Hook weiter.
  - `first_message` (~41): neuer Parameter `hook_text: &str` (nach `vault_lines` eingefügt, leer = nichts) und `bericht_steps: &[String]`; sind `bericht_steps` nicht leer, vor `FIRST_MESSAGE_FOOTER` die Zeile: „Die Abschluss-Skripte dieses Projekts führen nach deiner Fertigmeldung aus: <Namen, kommagetrennt>. Gib dafür `bericht` mit deinem vollen Stationskommentar mit und führe diese Schritte nicht selbst aus.“
  - Gate und Abschluss: `complete_station` in `src-tauri/src/implementation/mod.rs` (~178). Gate nach `plan_completion` und nach `report::completion_gap`, vor `store_station_completion`: `failed` → `Err(CommandError::Implementation(<Ausgabe-Block>))`. Abschluss nach `store_station_completion`, vor `report::on_station_completed`: Ausgabe-Block an `outcome.hint` anhängen (vorhandenen Hinweis behalten, mit Leerzeile getrennt). Den in Phase 1 `_bericht` genannten Parameter in `bericht` umbenennen.
  - Nur Stationen mit `by_user == false` (Feld an `StationView`); der Tauri-Befehl `implementation_complete_station` (`src-tauri/src/commands/implementation.rs:237`) gilt nur Benutzer-Stationen und bleibt ohne Hooks.
  - `vars`: Phase über Umsetzung gemischt (`ImplementationView.vars`, dann `PhaseView.vars` überschreibt).
- Fehlerklassen (Vault `werkzeuge/manager.md` → „Lange Nachrichten an Abschluss-Werkzeuge brechen die Verbindung“): Abschluss-Fehler müssen beim Agenten ankommen; prüfen per Probe-Lauf mit einem Abschluss-Schritt, der scheitert.

## AK

- [ ] Ohne Manifest in keinem Repo ist die erste Nachricht byte-gleich zu vorher (Probe: `implementation-probe` bzw. eine Station in `pnpm tauri dev` in einem Vorhaben ohne Manifest; Text vergleichen).
- [ ] Mit Manifest (Test-Manifest im Scratchpad-Repo, siehe Checkliste) trägt die erste Nachricht den Block „Stations-Skripte (start):“ und — bei `{bericht}` im Abschluss — die Hinweiszeile.
- [ ] Ein Start-Schritt, der scheitert, verhindert den Start nicht; die Station läuft, der Block nennt den Fehler.
- [ ] `implementation-probe <Kopie> complete <ID> <Station-ID> "<Ergebnis>"` mit Gate-Schritt Exit 1 druckt die Ablehnung mit Ausgabe-Block; `show` danach zeigt die Station unverändert offen.
- [ ] Mit Gate grün und Abschluss-Schritt läuft der Abschluss; die gedruckte Antwort endet mit dem Ausgabe-Block; ein scheiternder Abschluss-Schritt lässt die Station trotzdem fertig.
- [ ] Gemessen und im Report-Back notiert: Dauer einer Fertigmeldung mit einem 70-s-Gate-Schritt aus einer echten Claude-Station in `pnpm tauri dev`; kommt die Antwort beim Agenten an (kein Zeitlimit-Fehler der Kommandozeile)? Nein → Vorgabe `timeout_s` für Gate auf höchstens den gemessenen sicheren Wert begrenzen und im Kontrakt der README nachziehen.
- [ ] Laufprotokoll nach README → „Kontrakt“ → „Laufprotokoll“: Migration (nächste freie Nummer, nach der aus Phase 1), Modul `src-tauri/src/db/station_hook_runs.rs` (`insert_runs`, `stats(connection, since) -> Vec<StepStats>`); Start, Gate und Abschluss schreiben `HookReport.runs` mit `project_id` und `station_id`; ein Schreibfehler geht ins Session-Protokoll und hält nichts auf. Nach den Probeläufen in `pnpm tauri dev` druckt `station-hooks-probe stats <Kopie>` die Läufe des Probe-Vorhabens.
- [ ] `scripts/check.ps1` grün.

## Checkliste

- [ ] Test-Repo im Scratchpad: `git init`, `.verwalter/stationen.json` mit je einem `run`-Schritt pro Hook-Punkt (`powershell -NoProfile -Command "Write-Output start"`, Gate mit `exit 1` per Var steuerbar: `["powershell","-NoProfile","-Command","exit {vars.gate_exit}"]`), Abschluss-Schritt mit `{bericht}`. Dieses Repo einem Probe-Vorhaben in `pnpm tauri dev` hinzufügen — 🔴 `pnpm tauri dev` arbeitet auf dem echten Datenordner: nur ein eigenes Probe-Vorhaben anlegen, nichts anderes ändern, „Löschen nach Frist“ nicht einschalten.
- [ ] Start-Hook in `start_claimed`, `first_message` erweitern, Gate und Abschluss in `complete_station`.
- [ ] Laufprotokoll: Migration, `db/station_hook_runs.rs`, Schreiben an allen drei Stellen, Unterbefehl `stats` in `src-tauri/examples/station-hooks-probe.rs`; AGENTS.md-Zeile der Probe um `stats` ergänzen (nur gegen eine Datenbank-Kopie).
- [ ] Probeläufe zu jeder AK; Ausgaben im Report-Back (je höchstens 10 Zeilen).
- [ ] ADR `docs/decisions/082-stations-skripte.md` (10 Zeilen: Kontext Retro, Optionen Manifest mit MCP-Schritten / nur Skripte / Freigabe per Hash, Entscheidung samt „ohne Freigabe“ und „startet trotzdem“, Konsequenzen: Repo-Code läuft unbeaufsichtigt mit Benutzerrechten, Fertigmeldung kann warten).
- [ ] `docs/stations-skripte.md` für Projekt-Autoren: Kontrakt aus der README (Manifest-Tabelle, Platzhalter samt `{skill:<name>}` für Skripte in Skill-Ordnern, Umgebung, Ausgabe, Gate-/Abschluss-Verhalten, `vars` und `bericht`), ein vollständiges Beispiel; in `AGENTS.md` Tabelle „Dokumentation“ verlinken.
- [ ] `docs/glossary.md`: „Stations-Skripte“, „Manifest (Stations-Skripte)“, „Gate“. `docs/code-map.md`-Zeile aus Phase 2 um die Einhängepunkte ergänzen.
- [ ] Commit.

## Report-Back

Umgesetzt: `implementation/hooks.rs` (Kontext aus Vorhaben, Laufprotokoll), Start-Hook vor `first_message` (Hinweiszeile zu `{bericht}`-Schritten), Gate vor und Abschluss nach `store_station_completion` in `complete_station`, Migration 028, `db/station_hook_runs.rs`, `stats` in der Probe, ADR 082, `docs/stations-skripte.md`, Glossar, Code-Map. Prüfkette grün. `stats` an einer Kopie mit drei Beispielzeilen belegt (Median, gescheitert, übersprungen).

Nicht gelaufen (Profil private: keine Live-Läufe; die Probe `implementation-probe` hat keinen `AppHandle`): erste Nachricht ohne/mit Manifest, scheiternder Start-Schritt, Gate-Ablehnung, Abschluss-Ausgabe in der Antwort, 70-s-Messung der Fertigmeldung (`timeout_s` für Gate daher nicht begrenzt), MCP-Pfad gegen echten Server. Unsicherste Stelle: `implementation/mod.rs` `complete_station` — Gate/Abschluss im MCP-Thread, Wartezeit gegen das Zeitlimit der Kommandozeile ungemessen.
