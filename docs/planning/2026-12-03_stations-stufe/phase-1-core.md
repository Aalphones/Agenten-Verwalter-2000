# Phase 1 — Core: Feld, Empfehlung, Start

## Kontext

Lesen: README dieses Plans (Kontrakt, Zuordnung), `docs/conventions/rust.md`, `src-tauri/src/implementation/{model,mod,start,tools,changes,tests}.rs`, `src-tauri/src/db/{implementations,migrations}.rs`, `src-tauri/src/codex/models.rs`.

## Akzeptanzkriterien

- `tier` wird angenommen, validiert, gespeichert, geladen und überlebt `implementation_set_phases` und die Fix-Runde.
- Eine reine Änderung der Stufe gilt in `changes.rs` als Änderung der Station.
- Start ohne geplantes Modell: Claude nimmt `recommended_model`, Codex das Modell mit passendem `recommended_for`; ist die Liste nicht abrufbar oder die Familie fehlt, bleibt das geerbte Modell und der Verlauf der Session nennt das in einer Zeile.
- `pnpm check` grün.

## Checkliste

- [ ] `migrations/029_station_tier.sql`: `ALTER TABLE implementation_stations ADD COLUMN tier TEXT;`, in `db/migrations.rs` eintragen
- [ ] `implementation/model.rs`: Enum `StationTier` mit `claude_model()` (mechanisch/standard → `Sonnet`, heikel → `Opusplan`) und `codex_family()` (`luna`/`sol`/`astra`); `StationInput.tier` samt `tier_id()` und Prüfung in `validate`; `StationView.tier`, `StationView.recommended_model`; `StationPlan` unverändert
- [ ] `db/implementations.rs`: `StationRow.tier` in `STATION_COLUMNS`, `insert_phases`, `complete_station_with_followups`, Lesen
- [ ] `implementation/mod.rs`: `station_rows` übernimmt die Stufe; `followup`-Zeilen übernehmen die Stufe ihrer Vorbild- bzw. meldenden Station; View-Aufbau füllt beide Felder. `recommended_model` darf `operating_mode` nicht auf Claude festlegen (die Ableitung dort hängt nur an `station.model`)
- [ ] `implementation/changes.rs`: Stufe im Stationsvergleich
- [ ] `implementation/tools.rs`: Feld `tier` im Schema mit Beschreibung („Komplexität der Station; ohne `model` wählt der Verwalter daraus das Modell der Betriebsart“); Lagebericht nennt die Stufe, wo er das Modell nennt
- [ ] `codex/models.rs`: `CodexModel.recommended_for`; nach dem Parsen je Familie die höchste Version aus `gpt-<Version>-<Familie>` markieren (Versionsteile numerisch vergleichen)
- [ ] `implementation/start.rs` → `apply_plan`: wirksames Modell = geplant, sonst Empfehlung, sonst geerbt. Vorher prüfen, dass der Aufruf von `CodexService::models()` dort nicht auf dem UI-Thread blockiert
- [ ] `pnpm bindings`, Compiler-Fundstellen (inkl. `tests.rs`) nachziehen
- [ ] `docs/decisions/083-stufe-je-station.md`

## Report-Back
