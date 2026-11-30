# Phase 6 — Stationen mit Betriebsart

## Kontext

Lesen: [README.md](README.md) (Kontrakt „Station“, „Von mir gesetzt“: Erben, fehlende Betriebsart), `docs/decisions/048-umsetzung.md`, `docs/decisions/057-modell-und-aufwand-der-station.md` (Plan-Werte, `implementation_set_station_plan`), ADR 079. Code: `src-tauri/src/implementation/model.rs` (`Station`, `StationInput`, `model_id`, `validate` mit Fehlertext je Feld), `implementation/mod.rs` (Aufbau von `StationView`, Fix-Runden erben `model`/`effort`), `implementation/changes.rs` (Vergleich `station.model == wanted.model_id()`), `implementation/start.rs` (`start_claimed`: `set_model`, `set_effort`), `implementation/tools.rs` (Beschreibungen und Schemas der Werkzeuge), `src-tauri/src/db/implementations.rs` (Spalten `model`, `effort`), `src-tauri/src/commands/implementation.rs` (`implementation_set_station_plan`), `src-tauri/src/codex/models.rs` (`CodexService`, Zwischenspeicher der Modellliste), `agents/availability.rs` aus Phase 2, `src-tauri/examples/implementation-probe.rs`.

Fehlerklassen geprüft (Vault: `systeme/sqlite`): keine einschlägig (Spalten kamen in Migration 025).

## Akzeptanzkriterien

- `implementation_create` und `implementation_set_phases` nehmen je Station `operating_mode` (optional) an. Prüfung in `validate`, Fehler mit Feldnamen wie heute: unbekannte Betriebsart → „…operating_mode: unbekannte Betriebsart „x“ (claude, codex, claudeCodeLocal, standalone)“; `codex`, wenn Codex nicht nutzbar → „…operating_mode: Codex ist auf diesem Rechner nicht eingerichtet“; `model` je Betriebsart: Claude-Namen wie heute; Codex: Kennung aus der Modellliste von Codex (Liste nicht abrufbar → jede nicht leere Kennung); lokal: nicht leer.
- Gespeichert wird `operating_mode` und das Modell in der Spalte der Betriebsart (`model`, `codex_model`, `local_model`); `StationView` trägt die drei neuen Felder. Fix-Runden erben alle drei wie heute `model`.
- `start_claimed`: Station mit `operating_mode` → nach `create_fresh_in_project` `set_operating_mode` (vor jedem Senden, die Session ist frisch), dann das Modell der Betriebsart (`set_model`, `set_codex_model`, `set_local_model`), dann `effort` (nur Claude und Codex). Ist die Betriebsart nicht verfügbar (Codex nicht nutzbar, LM Studio läuft nicht bzw. Modell nicht geladen), startet nichts: Fehlertext an die Oberfläche, Station bleibt bereit, keine leere Session bleibt zurück (Reihenfolge: Verfügbarkeit prüfen vor `create_fresh_in_project`).
- `implementation_set_station_plan(id, station_id, operating_mode, model, codex_model, local_model, effort)` ändert die Plan-Werte einer nicht begonnenen Station; Regeln wie ADR 057.
- `implementation-probe … create` mit einer JSON-Datei, deren zweite Station `"operating_mode": "codex", "model": "gpt-6-luna"` trägt, zeigt die Station mit Betriebsart und Codex-Modell; mit `"operating_mode": "codex", "model": "sonnet"` und erreichbarer Modellliste kommt der Fehlersatz mit Feldnamen.
- Die Werkzeug-Beschreibungen nennen das neue Feld in einem Satz; `pnpm check` grün.

## Checkliste

- [ ] `implementation/model.rs`: `Station` um `operating_mode: Option<OperatingMode>`, `codex_model: Option<String>`, `local_model: Option<String>`; `StationInput` um `operating_mode: Option<String>` (`#[ts(optional, type = "'claude' | 'codex' | 'claudeCodeLocal' | 'standalone'")]`), `model` bleibt Text (`#[ts(optional, type = "string")]`, Doc: je Betriebsart). `validate` bekommt die Verfügbarkeit und die Codex-Modellliste als Parameter (Typ `StationCheckContext { codex_available: bool, codex_models: Option<Vec<String>> }`), damit die Prüfung ohne `AppHandle` testbar bleibt; Hilfen `operating_mode()`, `codex_model()`, `local_model()` neben `model_id()`.
- [ ] `implementation/tools.rs`: Kontext vor dem Prüfen aus `AvailabilityService` und `CodexService` holen; Schemas und Beschreibungen um `operating_mode` ergänzen („Betriebsart der Station; ohne Angabe erbt sie die der letzten Session. model gilt für diese Betriebsart.“).
- [ ] `db/implementations.rs`: drei Spalten lesen und schreiben (Muster `model`).
- [ ] `implementation/mod.rs`: `StationView` um die drei Felder; Fix-Runden erben sie. `implementation/changes.rs`: Vergleich erweitert um Betriebsart und das Modell der Betriebsart.
- [ ] `implementation/start.rs` `start_claimed`: Prüfung der Verfügbarkeit vor dem Anlegen (Codex: `AvailabilityService`; lokal: `local::resolve(mode, model)` liefert `Ok`), dann `set_operating_mode` und die Modell-Setter nach AK; Fehlertexte: „Codex ist auf diesem Rechner nicht eingerichtet — wähle auf der Karte eine andere Betriebsart.“, „LM Studio läuft nicht — starte es oder wähle auf der Karte eine andere Betriebsart.“
- [ ] `commands/implementation.rs` `implementation_set_station_plan`: drei neue Parameter; Wrapper `setStationPlan` in `src/lib/implementation.ts` mit Objekt-Parameter `{ operatingMode, model, codexModel, localModel, effort }`; Aufrufer in `ImplementationView.tsx` reicht bis Phase 8 `operatingMode: station.operatingMode, codexModel: station.codexModel, localModel: station.localModel` unverändert durch.
- [ ] `examples/implementation-probe.rs`: `create` druckt je Station Betriebsart und Modell; Probe nach AK an einer Datenbank-Kopie (`scripts/db-copy.ps1`).
- [ ] `pnpm bindings`; ADR 079 Abschnitt „Stationen“, ADR 057 Zeile „erweitert durch ADR 079“; `docs/code-map.md` Zeile Umsetzung.
- [ ] `pnpm check` grün.

## Report-Back
