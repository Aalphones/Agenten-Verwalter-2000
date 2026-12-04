# Phase 1 — Kern: Schlagzeile, Schwere und Anweisung an die Stationen

## Kontext

- Plan-README (Kontrakt, finale AK), Entwurf `artifacts/bericht-praesentation.html` (Randnotiz: Art, fette Schlagzeile, Rest grau; Befund mit Schwere-Schild).
- `docs/decisions/073-review-bericht.md`, `075-bericht-zustand.md` — wie Einträge, Ordnung und Fertigmeldung zusammenhängen.
- `src-tauri/src/report/tools.rs` (`note_spec`, Annahme des Aufrufs), `src-tauri/src/db/report.rs` (`NewEntry`, `EntryRow`, `insert_entry`, `load_entries`), `src-tauri/src/db/migrations/029_station_tier.sql` (Muster einer Migration) und die Liste der Migrationen in `src-tauri/src/db/mod.rs`.
- `src-tauri/src/agents/claude/process.rs` → `report_prompt()`, `src-tauri/src/skills/bundled/review/SKILL.md` Zeile 36.
- `src-tauri/src/report/model.rs` (`ReportNote`, `ReportFinding`), `src-tauri/src/report/assemble.rs` (wo `ReportNote` und `ReportFinding` gebaut werden).
- `docs/conventions/rust.md`. Fehlerklassen geprüft (Rust, SQLite): keine einschlägig.

## AK

1. `report_note` verlangt `headline` (1–80 Zeichen, eine Zeile); ohne sie lehnt das Werkzeug mit dem Satz „headline fehlt: eine Zeile, höchstens 80 Zeichen, was die Änderung bewirkt.“ ab.
2. `report_note` mit `kind: "finding"` verlangt `severity` (`must`, `should`, `minor`); ohne sie lehnt es mit „severity fehlt: must, should oder minor.“ ab. Bei anderen Arten wird `severity` abgelehnt („severity nur bei kind finding.“).
3. Migration 030 legt `report_entries.headline TEXT`, `report_entries.severity TEXT` und die Tabelle `report_summaries` an (Spalten: `implementation_id TEXT PRIMARY KEY REFERENCES implementations(id) ON DELETE CASCADE`, `summary_json TEXT`, `summary_at REAL`, `summary_error TEXT`); alte Zeilen behalten `NULL`.
4. `ReportNote.headline` und `ReportFinding.headline`/`severity` sind gefüllt, wenn der Eintrag sie hat; Bindings neu erzeugt.
5. `report_prompt()` lautet (Wortlaut verbindlich): „Review-Bericht dieser Umsetzung: Erkläre jede Wirkung deiner Änderungen einmal, dort, wo sie steht — nicht jeden Arbeitsschritt. Je Wirkung ein Aufruf mcp__verwalter__report_note mit headline (eine Zeile, höchstens 80 Zeichen, was sich für Benutzer oder System ändert) und text (das Warum in zwei, drei Sätzen); ohne at gilt dein letzter Edit; Risiken mit kind risk. Ändert deine Phase einen Ablauf oder die Grenzen zwischen Modulen, zeichne genau das mit mcp__verwalter__report_figure (Mermaid); „+ “, „- “ oder „~ “ vor einer Zeile markieren neu, entfällt, geändert. Sonst kein Schaubild. Bei Oberflächen je Bildschirm ein Aufruf mcp__verwalter__report_screen mit deinen Fotos je Breite und Thema, dem Entwurfsbild daneben, der Abweichung in einer Zeile und dem Klickpfad öffnen → tun → erwartet mit Vorher- und Nachher-Bild. Im Review nur echte Befunde, je Befund report_note mit kind finding, severity (must: blockiert die Abnahme, should: vor dem Merge beheben, minor: Kleinkram) und at. Im Fix report_note mit resolves auf den Befund. Schreibe keinen HTML-Bericht und kein Abnahme-Artefakt; Tests, Abdeckung und Mutation liest der Verwalter selbst.“
6. Die Review-Skill-Zeile 36 nennt `headline` und `severity` mit derselben Bedeutung.

## Checkliste

- [x] Migration `030_report_presentation.sql` anlegen und in der Migrationsliste registrieren.
- [x] `NewEntry`/`EntryRow` um `headline: Option<String>` und `severity: Option<FindingSeverity>` erweitern; `insert_entry` und `load_entries` lesen und schreiben beide Spalten.
- [x] `FindingSeverity` (`Must`, `Should`, `Minor`, serde `lowercase`, `TS`) in `report/model.rs`; `ReportNote.headline`, `ReportFinding.headline`, `ReportFinding.severity` ergänzen und in `assemble.rs` füllen.
- [x] `note_spec()`: `headline` (`minLength` 1, `maxLength` 80) in `properties` und `required`; `severity` mit `enum`; Prüfungen aus AK 1–2 in der Annahme des Aufrufs, Sätze als Konstanten oben in `tools.rs`.
- [x] `report_prompt()` auf den Wortlaut aus AK 5 setzen; Review-Skill Zeile 36 anpassen.
- [x] ADR `docs/decisions/089-bericht-praesentation.md` anlegen: Kontext (Zahlen aus der README), Optionen (Sonnet statt Haiku je Phase verworfen; Pflichtbild je Phase verworfen), Entscheidung (Schlagzeile und Schwere von der Station, Gewicht von Haiku, Fazit von Sonnet), Konsequenzen.
- [x] `pnpm bindings`; `scripts/check.ps1` grün.

## Report-Back
