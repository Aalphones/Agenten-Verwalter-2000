# Notizen direkt in der Fertigmeldung einer Station

| Phase | Inhalt | Rating | Status |
|---|---|---|---|
| 1 | Kern: `notes` in `implementation_complete_station`, nachsichtiger Ort für alle Notizen | standard | complete |
| 2 | Texte an die Stationen, Skills, ADR und Doku | mechanisch | complete |

## Anlass

Vorhaben-Retro „Token-Einsparung bei Design-Sessions“ (14 Sessions): Stationen brauchen vor der Fertigmeldung 3 bis 7 Aufrufe `report_note`, 22 von 49 dieser Aufrufe scheiterten (Schema nicht geladen, `at` im falschen Format, Datei in keinem Repository der Session, Zeile hinter dem Dateiende), 4 Fertigmeldungen wurden mit „nichts im Review-Bericht erklärt“ abgewiesen. 7 von 13 Umsetzungs-Sessions wünschten „Notiz und Abschluss in einem Aufruf“. Quelle: Artefakt `vorschlag-notizen-in-fertigmeldung.md` des Vorhabens.

## Finale Akzeptanzkriterien

1. `implementation_complete_station` nimmt optional `notes` an: Liste mit 1 bis 10 Einträgen, je Eintrag dieselben Felder und Grenzen wie `report_note` (`headline` und `text` Pflicht; `at`, `kind`, `severity`, `resolves` optional; unbekannte Felder werden abgelehnt).
2. Ist ein Eintrag ungültig (Formatfehler in `at`, fehlende `headline`, `severity` falsch, `resolves` auf keinen Befund der Phase), scheitert der ganze Aufruf mit einer Meldung, die jeden fehlerhaften Eintrag als `notes[<i>]: <Fehlersatz>` nennt. Dann ist weder eine Notiz gespeichert noch die Station fertig.
3. Mit mindestens einem Eintrag in `notes` gibt es keine Abweisung „nichts im Review-Bericht erklärt“.
4. Die Notizen stehen nach dem Aufruf im Review-Bericht der Phase der Station, mit fortlaufenden Nummern wie bei `report_note`; die Antwort nennt die vergebenen Nummern (`Notizen angehängt: n4, n5.`).
5. Ort nachsichtig, für `notes` **und** `report_note`: liegt die Datei aus `at` in keinem Repository der Session und nicht im Plan-Ordner, ist sie nicht lesbar oder beginnt der Bereich hinter dem Dateiende, wird die Notiz ohne Code-Ort gespeichert und ihr Text beginnt mit `<at> — `. Endet nur das Bereichsende hinter dem Dateiende, wird es auf die letzte Zeile gekürzt. Fehlt `at` und lässt sich der letzte Edit nicht als Ort bestimmen, wird die Notiz ohne Ort gespeichert statt abgelehnt.
6. Formatfehler in `at` (`parse_at`) und „Stelle nicht eindeutig“ bleiben Fehler.
7. Ist der Review-Bericht in den Einstellungen aus, meldet der Aufruf die Station trotzdem fertig, verwirft `notes` und sagt das in der Antwort in einem Satz.
8. `report_note` bleibt bestehen (Zwischennotizen während der Station); `report_figure` und `report_screen` sind unverändert.
9. Die Texte an die Stationen (erste Nachricht, Anweisung zum Review-Bericht, Abweisungssatz, mitgelieferte Skills `implement` und `review`) nennen `notes` als den Weg für Erklärungen zum Schluss.
10. `pnpm check` grün; vorhandene Rust-Tests grün.

## Von mir gesetzt

- `report_note` bleibt neben `notes` bestehen (die offene Entscheidung des Vorschlags) — Grund: Review-Stationen und lange Phasen hängen Befunde und Risiken unterwegs an; Ersetzen bräche alle Skills, die es heute aufrufen.
- Jeder Eintrag in `notes` hat dieselben Felder wie `report_note`, einschließlich der Pflicht-`headline` — der Vorschlag nannte nur `text`, `at`, `resolves`; ohne `headline` fehlte dem Bericht die Schlagzeile, und ein zweites Schema wäre eine neue Fehlerquelle.
- Die Nachsicht beim Ort gilt auch für `report_note` — dieselben Fehlerursachen treffen beide; ein gemeinsamer Weg ist weniger Code. Ersetzt die Ablehnung „Datei liegt weder in einem Repository …“ aus ADR 088.
- Notizen ohne Ort bekommen keinen Pfad gespeichert, ihr Ort steht nur im Text — Grund: ein Pfad ohne Repository-Eintrag außerhalb des Plan-Ordners würde von `assemble.rs` als Datei gesucht; der Text-Weg ist der, den der Bericht für Plan-Ordner-Notizen schon zeigt (`text_with_place`).
- Höchstens 10 Einträge — die Retro zählt 3 bis 7 Notizen je Station.
- Gespeichert wird **nach** `store_station_completion` und **vor** `report::on_station_completed`: scheitert das Gate oder ist die Station schon fertig, entsteht keine verwaiste Notiz; die Ordnung am Phasenende sieht die Notizen. Scheitert das Speichern einer Notiz danach trotzdem (Datenbankfehler), bleibt die Station fertig und die Antwort nennt den Fehler.
- `resolves` darf nur auf Befunde zeigen, die vor dem Aufruf schon im Bericht stehen, nicht auf einen Befund aus demselben `notes`.
- ADR 092 (höchste vergebene 091, keine Reservierung im geparkten Plan `2026-11-29_mermaid-ein-kern`). Keine Migration.

## Konfidenz

- 🟡 Die Haiku-Ordnung am Phasenende (`report/tidy.rs`) bekam bisher nur Notizen mit Ort oder im Plan-Ordner. Check in Phase 1: `tidy.rs` auf den Umgang mit Einträgen ohne `path` lesen; Schaubilder ohne `at` sind heute schon solche Einträge, also gilt derselbe Zweig — bestätigen, nicht annehmen.
- 🟡 Claude Code lädt das Schema der Fertigmeldung verzögert; ob Agenten `notes` ohne erneutes Laden nutzen, zeigt erst der Betrieb. Kein Check vorab möglich.
- Verschachtelte Listen im Werkzeug-Schema funktionieren: `implementation_create` hat heute schon `phases[].stations[]` — belegt am Code (`implementation/tools.rs`, `phases_schema`).
- Fehlerklassen geprüft (Rust): keine einschlägig; kein Code hinter `#[cfg(debug_assertions)]` einführen.

## Phase 1 — Kern

### Kontext

- `src-tauri/src/report/tools.rs` — `report_note` (`note_spec`, `NoteArguments`, `note`, `checked_headline`, `checked_severity`, `resolved_finding`, `anchor_at`, `anchor_of_last_edit`, `anchored`, `new_entry`, `store`, `station_of`).
- `src-tauri/src/report/anchor.rs` — `parse_at`, `resolve`, `OUTSIDE_REPOSITORIES`, `AMBIGUOUS`, `lines_text`, `read_text`.
- `src-tauri/src/report/mod.rs` — `completion_gap`, `is_switched_off`, `emit_changed`, `NO_REPORT_HINT`.
- `src-tauri/src/implementation/tools.rs` — `COMPLETE_STATION`-Spec, `CompleteArguments`, `complete_station`.
- `src-tauri/src/implementation/mod.rs` — `complete_station`, `CompleteOutcome` (`hint`, `text()`), `join_hints`; Test-Modul am Dateiende.
- `src-tauri/src/commands/implementation.rs:237` — zweiter Aufrufer von `implementation::complete_station` (Knopf des Benutzers).
- `src-tauri/src/report/assemble.rs` — `stop_of`, `text_with_place` (wie Einträge ohne Repository-Ort erscheinen).
- `src-tauri/src/report/tidy.rs` — Umgang mit Einträgen ohne `path` (Konfidenz-Check oben).
- `docs/decisions/088-bericht-plan-ordner.md`, `docs/conventions/rust.md`.

### Checkliste

- [ ] `report/tools.rs`: Eigenschaften des `report_note`-Schemas in `fn note_properties() -> Value` auslagern; `note_spec` nutzt sie. `pub fn note_item_schema() -> Value` liefert das Objekt-Schema eines Eintrags (`properties` = `note_properties()`, `required: ["headline", "text"]`, `additionalProperties: false`).
- [ ] `report/tools.rs`: den Rumpf von `note` in `fn note_entry(station: &Station<'_>, arguments: NoteArguments) -> Result<NewEntry, String>` auslagern (alle Prüfungen, Ort, `new_entry`); `note` = parsen + `note_entry` + `store`.
- [ ] `report/tools.rs`: Ort nachsichtig. Neue `fn place_of(station, at: Option<&str>) -> Result<Place, String>` mit `enum Place { Anchored(Anchor), Text(String), None }`:
  - `at` gesetzt: `anchor::parse_at` → Fehler bleibt Fehler. `resolved(...)`: Fehler `anchor::AMBIGUOUS` oder ein Satz, der mit „Stelle nicht eindeutig“ beginnt → Fehler; jeder andere Fehler → `Place::Text(at.trim())`. Datei nicht lesbar → `Place::Text`. Zeilenzahl `n`: `from > n` → `Place::Text`; sonst `to = to.min(n)` und `Place::Anchored`.
  - `at` fehlt: `anchor_of_last_edit` → `Ok` wird `Place::Anchored`, jeder Fehler wird `Place::None`.
  - In `note_entry`: `Place::Text(at)` → `entry.text = format!("{at} — {text}")`, kein Pfad; `Place::None` → kein Pfad.
- [ ] `report/tools.rs`: `pub fn prepare_completion_notes(call: &ToolCall<'_>, notes: &[Value]) -> Result<Vec<NewEntry>, String>`: `station_of(call)`, je Eintrag `serde_json::from_value::<NoteArguments>` und `note_entry`; Fehler sammeln als `notes[<i>]: <Satz>`, alle Zeilen mit `\n` verbunden zurückgeben; leere Liste oder mehr als 10 → Fehler `notes: 1 bis 10 Einträge`.
- [ ] `report/tools.rs` oder `report/mod.rs`: `pub fn store_completion_notes(app: &AppHandle, implementation_id: &str, entries: Vec<NewEntry>) -> Result<Vec<u32>, CommandError>` — je Eintrag `registry.append_report_entry(entry, |_, _| Ok(()))`, danach einmal `emit_changed`.
- [ ] `report/mod.rs`: `is_switched_off` auf `pub(crate)`.
- [ ] `implementation/tools.rs`: Spec von `implementation_complete_station` um `"notes": { "type": "array", "minItems": 1, "maxItems": 10, "items": report::tools::note_item_schema(), "description": "Erklärungen, Risiken, Befunde für den Review-Bericht, je Eintrag wie report_note; statt einzelner report_note-Aufrufe zum Schluss" }` erweitern; Beschreibung des Werkzeugs um „; `notes` hängt Erklärungen an den Review-Bericht“ ergänzen. `CompleteArguments` bekommt `#[serde(default)] notes: Option<Vec<Value>>`.
- [ ] `implementation/tools.rs` `complete_station`: nach den Längenprüfungen — ist `notes` gesetzt und der Bericht aus (`report::is_switched_off`), Notizen verwerfen und Satz merken („Review-Bericht ist ausgeschaltet; notes verworfen.“); sonst `prepare_completion_notes` (Fehler → `Err`, nichts gespeichert). Die vorbereiteten Einträge an `super::complete_station` übergeben, gemerkten Satz an die Antwort hängen.
- [ ] `implementation/mod.rs` `complete_station`: neuer Parameter `notes: Vec<NewEntry>`. `completion_gap` nur aufrufen, wenn `notes` leer ist. Nach `registry.store_station_completion(...)` und vor `report::on_station_completed`: `report::store_completion_notes`; Erfolg → „Notizen angehängt: n4, n5.“ in `hint` (über `join_hints`), Fehler → `eprintln!` und „Notizen nicht gespeichert: <Fehler>“ in `hint`.
- [ ] `commands/implementation.rs:255`: `Vec::new()` als `notes` übergeben; Test-Modul in `implementation/mod.rs` anpassen, falls es `complete_station` aufruft.
- [ ] Konfidenz-Check `tidy.rs` (s. oben) erledigen; ist ein Eintrag ohne `path` dort ein Sonderfall, der Notizen auslässt, im selben Zuge behandeln wie Schaubilder ohne `at`.
- [ ] `pnpm check` (per `scripts/check.ps1`) und `cargo test --manifest-path src-tauri/Cargo.toml` grün.
- [ ] Probe: `report-probe … anchor <Session-ID> <at>` mit einer Datei außerhalb jedes Repositorys bleibt beim Fehlersatz von `anchor::resolve` (die Nachsicht sitzt in `tools.rs`) — in `docs/probes.md` bei `anchor` einen Halbsatz ergänzen: „zeigt den strengen Ort; das Werkzeug legt die Notiz bei diesem Fehler ohne Ort ab“.

## Phase 2 — Texte, Skills, Doku

### Kontext

- `src-tauri/src/implementation/start.rs` — `FIRST_MESSAGE_FOOTER`.
- `src-tauri/src/agents/claude/process.rs` — `report_prompt`.
- `src-tauri/src/report/mod.rs` — `NO_REPORT_HINT`.
- `src-tauri/src/skills/bundled/implement/SKILL.md` (Abschnitt „Station“), `src-tauri/src/skills/bundled/review/SKILL.md` (Zeilen 36–37).
- `docs/stations-skripte.md:55`, `docs/code-map.md` (Zeile „Review-Bericht“), `docs/PROJECT.md` (Punkt „Review-Bericht“), `docs/decisions/088-bericht-plan-ordner.md`.

### Checkliste

- [ ] `FIRST_MESSAGE_FOOTER`: nach dem ersten Satz ergänzen: „Erklärungen für den Review-Bericht gibst du dort als notes mit.“
- [ ] `report_prompt`: den Satz „Je Wirkung ein Aufruf mcp__verwalter__report_note …“ ersetzen durch: je Wirkung ein Eintrag in `notes` von `implementation_complete_station` (headline, text, at; Risiken mit kind risk); `report_note` nur für Notizen unterwegs. Befund- und Fix-Sätze analog: Befunde als `notes` mit kind finding, severity und at; im Fix `notes` mit resolves.
- [ ] `NO_REPORT_HINT`: „Du hast Dateien geändert, aber nichts im Review-Bericht erklärt. Melde erneut fertig und gib die Erklärungen als notes mit (je Eintrag headline, text und at auf die Stelle). Eine zweite Meldung ohne Erklärung geht durch.“
- [ ] Skill `implement`, Abschnitt „Station“: erster Punkt um „Erklärungen für den Review-Bericht als `notes` im selben Aufruf (je Eintrag `headline`, `text`, `at`)“ ergänzen.
- [ ] Skill `review`, Zeilen 36–37: Befunde als `notes`-Einträge der Fertigmeldung (Felder wie bisher), `report_note` nur, wenn ein Befund unterwegs festgehalten werden soll.
- [ ] `docs/decisions/092-notizen-in-fertigmeldung.md` (10 Zeilen: Kontext aus „Anlass“, Optionen *Notizen in der Fertigmeldung · nur Fehlersätze verbessern · `report_note` ersetzen*, Entscheidung samt Nachsicht beim Ort, Konsequenzen: Ort steht bei fremden Dateien nur im Text; ersetzt die Ablehnung aus ADR 088).
- [ ] ADR 088, Konsequenzen: Satz anhängen „Die Ablehnung von Dateien außerhalb entfällt mit ADR 092.“
- [ ] `docs/stations-skripte.md:55`: `notes` (bis 10 Einträge wie `report_note`, landen im Review-Bericht) ergänzen.
- [ ] `docs/code-map.md`, Zeile „Review-Bericht“: bei `tools.rs` „`prepare_completion_notes`/`store_completion_notes` für `notes` der Fertigmeldung“; bei `completion_gap` „entfällt mit `notes`“.
- [ ] `docs/PROJECT.md`, Punkt „Review-Bericht“: „oder als `notes` direkt in der Fertigmeldung“ ergänzen.
- [ ] `pnpm check` grün; Plan abschließen, archivieren, `STATE.md` nachziehen.

## Summary

`implementation_complete_station` nimmt `notes` (1 bis 10 Einträge wie `report_note`) an; ein ungültiger Eintrag lässt den ganzen Aufruf scheitern, sonst landen die Notizen nach dem Gate im Review-Bericht der Phase und die Antwort nennt die Nummern. Der Ort ist für `notes` und `report_note` nachsichtig (fremde Datei, unlesbar, hinter dem Dateiende: Notiz ohne Code-Ort, `at` im Text). Mit `notes` entfällt die Abweisung ohne Erklärung. Texte der Stationen, Skills `implement` und `review`, ADR 092 und Doku nachgezogen. `tidy.rs` liest keinen Pfad der Einträge; Einträge ohne Ort sind dort schon heute der Normalfall (Schaubilder ohne `at`).

Prüfkette grün; Rust-Tests grün. Nicht in der laufenden App gelaufen; ob Agenten `notes` ohne erneutes Laden des verzögert geladenen Schemas nutzen, zeigt erst der Betrieb.

## Files touched

`src-tauri/src/report/{tools,mod}.rs`, `src-tauri/src/implementation/{mod,tools,start}.rs`, `src-tauri/src/commands/implementation.rs`, `src-tauri/src/agents/claude/process.rs`, `src-tauri/src/skills/bundled/{implement,review}/SKILL.md`, `docs/decisions/{092,088}`, `docs/{probes,stations-skripte,code-map,PROJECT}.md`, `STATE.md`.

## Commits

`feat(report): Notizen direkt in der Fertigmeldung einer Station`

## Deviations from plan

Keine.

## Follow-ups

- Die neue Prüfung von `notes` hat keinen eigenen Test; sie ist nur durch die Prüfkette und vorhandene Tests abgedeckt.
