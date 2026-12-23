# Phase 8 — Stationen, Doku und Release

## Kontext

- ADR 079, Abschnitt „Stationen“; ADR 083 (Stufe je Station), ADR 095 (Modell der Fix-Runde), ADR 073 (Review-Bericht).
- `implementation/{tools,model,start,mod}.rs`, `StationInput`, `StationCheckContext`, `sessions/registry.rs` (`start_process`: `station_style`, `report`, `lean_tools`, `auto_compact_window`).
- [docs/conventions/releases.md](../../../conventions/releases.md).

## Entscheidungen

- `operating_mode` nimmt `gemini` an; `model` ist dann eine Kennung aus der Modellliste von Gemini (Liste nicht abrufbar: jede nicht leere), `effort` wie bei Codex.
- Ist Gemini beim Anlegen oder vor dem Start nicht nutzbar, gilt dieselbe Ablehnung wie bei Codex mit „Gemini ist auf diesem Rechner nicht eingerichtet“.
- Stationen bekommen den Stil `station`, die Werkzeuge des Verwalters und bei eingeschaltetem Review-Bericht dessen Anleitung. Automatisches Zusammenfassen und die schlanke Werkzeugliste bleiben Claude vorbehalten.
- Eine Gemini-Station mit Komplexität und ohne Modell startet mit dem empfohlenen Modell und, ohne eigene Angabe, dem zugeordneten Denkaufwand (Phase 6). Fehlt die Empfehlung, bleibt das geerbte Modell und der Hinweis erscheint wie bei Codex.
- `report_note` ohne `at` findet den letzten Edit, weil `agy` Dateien über `write_file` und `edit_file` ändert.

## Abnahmekriterien

1. `implementation-probe` an einer Datenbank-Kopie: Eine Station `gemini` mit gültigem Modell wird angelegt und gedruckt; ein unbekanntes Modell nennt die gültigen Kennungen; ohne Gemini kommt die Ablehnung.
2. Retro und Verbrauch benennen eine Gemini-Session mit ihrem Modell, ohne Modell „Gemini-Standardmodell“; Beträge stehen wie bei Codex nicht da.
3. Die finalen Abnahmekriterien der README sind einzeln am Code abgeglichen; was nur der Betrieb zeigt, steht als „Laufzeit ungeprüft“ in den Follow-ups.
4. `scripts/check.ps1` und `cargo check --release --manifest-path src-tauri/Cargo.toml` enden mit `exit 0`.

## Checkliste

- [x] Schema und Beschreibungen in `implementation/tools.rs`, Prüfung in `model.rs`, Start in `start.rs`, TypeScript-Typ in `StationInput`.
- [x] `retro/model.rs`, `consumption/`: Bezeichnung.
- [x] Doku: `AGENTS.md` (Tabelle: `VERWALTER_GEMINI_PATH`), `docs/PROJECT.md` (Scope), Glossar („Betriebsart“, „Modellmenü“, „Mitgelieferter Befehl“, „Anweisungspaket“), Code-Map, ADR 103 abschließen.
- [x] Außerhalb des Repositories: im Skill `mode-planning` des Benutzers, Abschnitt „Betriebsart je Station“, `gemini` in die Liste der Werte aufnehmen; vorher die dortige Regel zum Ändern von Regeldateien lesen.
- [x] Plan archivieren, `STATE.md` nachziehen, Release mit `scripts/release.ps1` (nächste Minor-Version).

## Report-Back

- Verfügbarkeit, Modellprüfung, Start, Ausstattung und Retro-Bezeichnung für Gemini-Stationen standen schon aus den Phasen 3 bis 6. Neu: `gemini` im Werkzeugschema von `implementation_create`/`set_phases` (ohne den Wert ließ sich keine Gemini-Station planen) und der Denkaufwand der Stufe in der Vorschau des Stations-Chips (`StationView.recommended_gemini_effort`, eine Quelle für Core und Oberfläche).
- AK 1 an einer Datenbank-Kopie: unbekanntes Modell → „unbekanntes Gemini-Modell … (gemini-helium, gemini-4-hydrogen)“; ohne auffindbares `agy` → „Gemini ist auf diesem Rechner nicht eingerichtet“; `gemini-helium` → angelegt und gedruckt. Kein Modellaufruf.
- AK 2: `session_model_label` und der Kommentar in `consumption/model.rs`; Beträge entstehen nur aus Claude-Verläufen. Durch Lesen geprüft.
- AK 4: `scripts/check.ps1` `exit 0`, `cargo check --release` `exit 0`, `cargo test --lib` 85 grün.
- **Laufzeit ungeprüft:** Start, Arbeit und Fertigmeldung einer echten Gemini-Station; die Vorschau des Chips in der App.
