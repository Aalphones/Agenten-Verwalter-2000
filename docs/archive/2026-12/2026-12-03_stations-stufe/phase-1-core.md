# Phase 1 — Core: Feld, Empfehlung, Start

## Kontext

Lesen: README dieses Plans (Kontrakt, Zuordnung), `docs/conventions/rust.md`, `src-tauri/src/implementation/{model,mod,start,tools,changes,tests}.rs`, `src-tauri/src/db/{implementations,migrations}.rs`, `src-tauri/src/codex/models.rs`.

## Akzeptanzkriterien

- `tier` wird angenommen, validiert, gespeichert, geladen und überlebt `implementation_set_phases` und die Fix-Runde.
- Eine reine Änderung der Stufe gilt in `changes.rs` als Änderung der Station.
- Start ohne geplantes Modell: Claude nimmt `recommended_model`, Codex das Modell mit passendem `recommended_for`; ist die Liste nicht abrufbar oder die Familie fehlt, bleibt das geerbte Modell und der Verlauf der Session nennt das in einer Zeile.
- `pnpm check` grün.

## Checkliste

- [x] `migrations/029_station_tier.sql`: `ALTER TABLE implementation_stations ADD COLUMN tier TEXT;`, in `db/migrations.rs` eintragen
- [x] `implementation/model.rs`: Enum `StationTier` mit `claude_model()` (mechanisch/standard → `Sonnet`, heikel → `Opusplan`) und `codex_family()` (`luna`/`sol`/`astra`); `StationInput.tier` samt `tier_id()` und Prüfung in `validate`; `StationView.tier`, `StationView.recommended_model`; `StationPlan` unverändert
- [x] `db/implementations.rs`: `StationRow.tier` in `STATION_COLUMNS`, `insert_phases`, `complete_station_with_followups`, Lesen
- [x] `implementation/mod.rs`: `station_rows` übernimmt die Stufe; `followup`-Zeilen übernehmen die Stufe ihrer Vorbild- bzw. meldenden Station; View-Aufbau füllt beide Felder. `recommended_model` darf `operating_mode` nicht auf Claude festlegen (die Ableitung dort hängt nur an `station.model`)
- [x] `implementation/changes.rs`: Stufe im Stationsvergleich
- [x] `implementation/tools.rs`: Feld `tier` im Schema mit Beschreibung („Komplexität der Station; ohne `model` wählt der Verwalter daraus das Modell der Betriebsart“); Lagebericht nennt die Stufe, wo er das Modell nennt
- [x] `codex/models.rs`: `CodexModel.recommended_for`; nach dem Parsen je Familie die höchste Version aus `gpt-<Version>-<Familie>` markieren (Versionsteile numerisch vergleichen)
- [x] `implementation/start.rs` → `apply_plan`: wirksames Modell = geplant, sonst Empfehlung, sonst geerbt. Vorher prüfen, dass der Aufruf von `CodexService::models()` dort nicht auf dem UI-Thread blockiert
- [x] `pnpm bindings`, Compiler-Fundstellen (inkl. `tests.rs`) nachziehen
- [x] `docs/decisions/083-stufe-je-station.md`

## Report-Back

- `pnpm bindings` und `pnpm check` erfolgreich.

- `model/list` lieferte 11 sichtbare Modelle und keinen weiteren Cursor. Die höchsten passenden Kennungen waren `gpt-6-luna`, `gpt-6.2-sol` und `gpt-6.2-astra`.
- Manueller Start läuft im asynchronen Tauri-Befehl, automatischer Start im Timer-Thread. Die Abfrage der Modellliste blockiert damit den UI-Thread nicht.
- Den Stationsstart in der laufenden App hat diese Phase nicht ausgeführt.
