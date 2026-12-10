# Phase 1: Speicher und Befehl

Rating: standard. Nur Rust und SQLite, keine Oberfläche.

## Kontext (vor dem Start lesen)

- `docs/conventions/rust.md`, `docs/conventions/linting.md`
- `docs/decisions/083-stufe-je-station.md` (Muster einer Stations-Spalte samt Migration 029)
- `src-tauri/src/db/migrations.rs` (Feld `MIGRATIONS`, Format des letzten Eintrags)
- `src-tauri/src/db/implementations.rs`: `set_station_session` (Zeile ~448), `complete_station` (~484), `complete_station_with_followups` (~499), Station-Spaltenliste (~108)
- `src-tauri/src/implementation/mod.rs`: `complete_station` (Zeile ~183), Aufruf `registry.store_station_completion(...)` (~216)
- `src-tauri/src/implementation/start.rs`: `first_message` (Zeile ~45), Aufruf (~346)
- `src-tauri/src/commands/implementation.rs` (Muster der Befehle), `src-tauri/examples/gen-bindings.rs` (Typliste für `pnpm bindings`)
- `src-tauri/src/sessions/registry.rs`: `store_station_completion` (Grep) als Muster für Registry-Methoden mit Datenbankzugriff

## Abnahmekriterien

1. Migration legt in `implementation_stations` die Spalten `first_message TEXT` und `bericht TEXT` an (beide nullbar). Bestehende Zeilen bleiben unverändert gültig.
2. Beim Start einer Station steht der gesendete Text in `first_message`, gespeichert **vor** `registry.send`.
3. Bei `complete_station` mit nichtleerem `bericht` steht der Text (getrimmt, höchstens 20.000 Zeichen, die Grenze prüft das Werkzeug schon) in `bericht`; ohne Bericht bleibt die Spalte `NULL`. Der Weg „Erledigt“ durch den Benutzer (`onCompleteByUser`) übergibt keinen Bericht.
4. Neuer Tauri-Befehl `implementation_station_detail(implementation_id, station_id) -> StationDetail` mit `StationDetail { prompt: String, prompt_is_preview: bool, bericht: Option<String> }` (camelCase in TypeScript). Hat die Station eine gespeicherte erste Nachricht: `prompt` = sie, `prompt_is_preview = false`. Sonst: `prompt` = `first_message(&view, phase, station, &[], &[], "", &[])`, `prompt_is_preview = true`.
5. Der Befehl ist registriert (dort, wo `implementation_start_station` registriert ist), `pnpm bindings` hat `src/lib/bindings/StationDetail.ts` erzeugt.
6. `StationView` bleibt unverändert (kein `bericht`, keine `first_message` darin).
7. ADR `docs/decisions/096-stations-detail.md` (10 Zeilen: Kontext, Optionen, Entscheidung, Konsequenzen) nennt: Spalten statt Verlaufs-Parsing, eigener Befehl statt Feld in `StationView`, alte Stationen ohne Bericht.
8. `scripts/check.ps1` grün.

## Checkliste

- [x] `MIGRATIONS` in `db/migrations.rs` lesen; Länge notieren; neuen Eintrag am Ende anhängen (Format wie der letzte), Array-Länge um 1 erhöhen
- [x] `db/implementations.rs`: `set_station_first_message(connection, station_id, message)` (UPDATE) ergänzen
- [x] `db/implementations.rs`: `complete_station` und `complete_station_with_followups` um `bericht: Option<&str>` erweitern, UPDATE schreibt `bericht`; alle Aufrufer per Grep suchen und anpassen (Benutzer-Weg übergibt `None`)
- [x] `db/implementations.rs`: `station_detail_row(connection, station_id) -> Result<(Option<String>, Option<String>), CommandError>` (first_message, bericht) ergänzen; die normale Station-Spaltenliste bleibt unverändert
- [x] `sessions/registry.rs`: `store_station_completion` um `bericht` erweitern; neue Methoden `store_station_first_message` und `station_detail_row` nach demselben Muster
- [x] `implementation/mod.rs`: `complete_station` reicht `bericht` (nichtleer, getrimmt) an `store_station_completion`
- [x] `implementation/start.rs`: direkt nach dem Bau von `message` (Zeile ~346) `registry.store_station_first_message(station_id, &message)` aufrufen; Fehler loggen (`registry.log_session_line`), Start nicht abbrechen
- [x] `implementation/start.rs`: `pub fn preview_message(view, phase, station) -> String` ergänzen (ruft `first_message` mit leeren Zusatz-Argumenten)
- [x] Typ `StationDetail` (serde `camelCase`, ts-rs wie die Nachbartypen, z. B. `PendingCancel`) im passenden Modell (`implementation/model.rs`) anlegen und in `gen-bindings.rs` eintragen
- [x] Befehl `implementation_station_detail` in `commands/implementation.rs` schreiben und registrieren
- [x] `pnpm bindings`, danach ADR 096 schreiben
- [x] `scripts/check.ps1` grün, Commit nach `docs/conventions/commits.md`

## Report-Back

- Migration 33 (`033_station_detail.sql`, `MIGRATIONS` jetzt 33 Einträge). Beim Start wird `first_message` vor `registry.send` gespeichert (Fehler nur ins Sitzungsprotokoll), `complete_station` schreibt den getrimmten, nichtleeren `bericht`; der Benutzer-Weg übergibt weiter `None`.
- Befehl `implementation_station_detail` samt `StationDetail` und Bindings (`src/lib/bindings/StationDetail.ts`); ADR 096. `StationView` unverändert.
- Prüfkette `scripts/check.ps1` grün (exit 0). Nicht in der laufenden App gelaufen, keine Rust-Tests geschrieben (Profil private).
- Code-Map und Glossar bleiben für Phase 3 (finale AK 8).
