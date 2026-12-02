# Phase 3 — Kennzahlen speichern, Nachrechnen, Vergleich und Marken im Core

Rating: standard (Regeln stehen fest, Referenz in Python). Status: complete. Abweichungen: (1) Die Kennzahlen-Zeile rechnet aus dem Beleg ohne Läufe des Verwalters, damit sie nur vom Verlauf abhängt; die Läufe kommen erst danach in den angezeigten Beleg. (2) `implementation_receipt` zählt die Läufe der Umsetzung über die neue `own_runs::sums_for_implementation_without_session` plus die Läufe der Stationen aus deren Belegen; `sums_for_implementation` allein würde die Läufe der Station-Sessions doppelt zählen. (3) `Call` trägt neu `at` (Zeitpunkt des Aufrufs), damit Skill-Ladungen ein Datum haben. (4) `high` heißt Wert ≥ 75-%-Quantil. Ergebnis: jede gerechnete Session hinterlässt eine Kennzahlen-Zeile; ein Hintergrund-Lauf rechnet alle vorhandenen Verläufe nach; der Core liefert den Vergleich (Wochenreihen, Median-Gruppen, automatische und gesetzte Marken mit Wirkung, Skill-Größen) und füllt `comparison` im Beleg sowie `vs_stage` in der Umsetzung.

## Kontext (vorher lesen)

- `README.md`: „Von mir gesetzt“ (Vergleichsgruppe, automatische Marke, Wirkung), „Kontrakt“ (`CompareFilter`, `CompareView`, `ComparisonLine`, Kennzahlen).
- `artifacts/referenz/basis.py` (welche Werte je Session gespeichert werden) und `artifacts/referenz/marken.py` (`markers`, `all_markers`, `effect`); erwartete Marken: `artifacts/referenz/marken.txt`.
- Ergebnis von Phase 1 und 2 (`src-tauri/src/consumption/`, `db/consumption.rs`, Migration 026).
- Stufe einer Session: `implementation_stations.stage` über `implementation_stations.session_id` (`src-tauri/src/db/implementations.rs`), sonst `"Session"`.
- Muster für einen Hintergrund-Thread mit Fortschrittsereignis: `src-tauri/src/sessions/registry/retro.rs` (`retro://progress`).
- Vault-Fehlerklassen: `~/.claude/knowledge/systeme/sqlite.md` → `## Fehlerklassen` (lange Leseverbindung, WAL): je Session in eigener kurzer Transaktion schreiben.

## Soll dieser Phase (Beschreibung des Ergebnisses, kein Nachweis, keine Abnahme)

1. `consumption-probe -- backfill <Datenbank-Kopie>` rechnet alle Sessions der Betriebsart Claude mit Verlauf nach, druckt je Session `[n/gesamt] <id8>` und am Ende `fertig: <n> Sessions in <s> s`; auf dem Rechner des Benutzers unter 60 s; ein zweiter Lauf rechnet nur geänderte oder neue Verläufe (`neu 0`).
2. `consumption-probe -- compare <Datenbank-Kopie> [--stage <Stufe>|stations|all] [--metric usd|usd_per_call|start|peak|calls|base_share]` druckt die Kennzahlen, die Wochenreihe und die Marken mit Wirkung; die automatischen Marken stimmen mit `artifacts/referenz/marken.txt` überein (Datum, Bezeichnung, Tokens vorher/nachher ± 1 %), solange die Basis dieselbe ist.
3. Ein Beleg (`receipt_for_session`) schreibt bzw. erneuert seine Zeile in `consumption_summaries` und trägt `comparison` für `usd`, `calls`, `start`, `peak` (Gruppe: gleiche Stufe, gleiche Modellfamilie, 30 Tage vor dem ersten Aufruf, mindestens 5 Sessions; `high` ab dem 75 %-Quantil).
4. `implementation_receipt` (neu, siehe Checkliste) füllt `vs_stage` und `vs_stage_high` je Station nach derselben Regel mit der Kennzahl `usd`.
5. Marken von Hand: anlegen, auflisten, entfernen über Funktionen in `db/consumption.rs`; sie erscheinen in `CompareView.marks` mit `kind: "hand"` und Wirkung.

## Checkliste

- [x] `db/consumption.rs`: `upsert_summary(&SummaryRow)`, `summary_state(session_id) -> Option<(bytes, modified)>`, `load_summaries() -> Vec<SummaryRow>` (alle; die Menge ist klein — 1 174 Zeilen am 2026-12-01), `add_mark(date, label, created_by) -> i64`, `remove_mark(id)`, `list_marks()`.
- [x] `consumption/summary.rs`: `SummaryRow` und `fn summary_of(receipt, stage, transcript_meta, skills, base_parts) -> SummaryRow`; `skills` = je geladenem Skill (`ThemeSub` „Skill <name>“, Eintrag „SKILL.md“) die Zeitpunkte der Ladung (ms des Aufrufs) und die Zeichenzahl des Blocks; `base_parts` = Zeichen der Grundlast-Blöcke je Untergruppe, Anweisungen als `Anweisungen:<Dateiname>`. Dafür braucht `receipt.rs` die Blöcke — `receipt_with_parts` gibt Beleg und die Rohwerte zurück.
- [x] `SummaryRow` trägt schon die Felder `usd_buckets` und `rule_files` (leer, `{}`); gefüllt werden sie in Phase 9.
- [x] `consumption/mod.rs`: `receipt_for_session(database, session_id)` schreibt nach dem Rechnen `upsert_summary`; Stufe über `implementation_stations`.
- [x] `consumption/backfill.rs`: `start_backfill(app)` — höchstens ein Lauf gleichzeitig (`AtomicBool`), Thread `consumption-backfill`, Sessions mit `operating_mode = 'claude'` und Verlauf, deren Zeile fehlt oder deren `transcript_bytes`/`transcript_modified` abweicht; je Session eigene Transaktion; Ereignis `consumption://backfill` mit `BackfillState` nach jeder Session und am Ende; `last_at` merkt der Zustand im Speicher.
- [x] `consumption/compare.rs`:
  - `compare(rows, marks, filter, now) -> CompareView` (reine Funktion, ohne Datenbank — die Probe ruft sie direkt).
  - Filter: `range_days` (30, 90 oder alles), `stage` (`"all"`, `"stations"` = alles außer `"Session"`, `"Session"` oder eine Stufe), `model_family` (Präfix vor dem ersten `-` nach `claude-`).
  - Kennzahlen je Zeile: `usd`, `usd_per_call` = `usd / calls`, `start`, `peak`, `calls`, `base_share` = `themes["Grundlast"] / usd`.
  - Wochenreihe: Woche beginnt Montag (UTC), je Woche `n`, Median, 25 %- und 75 %-Quantil (lineare Interpolation wie `quant` im Entwurf), für alle sechs Kennzahlen.
  - Automatische Marken: Portierung von `marken.py` `all_markers` (12 meistgeladene Skills; Grundlast-Teile `Skill-Liste`, `Anweisungen:CLAUDE.md`, `Systemwerkzeuge` je für Stationen und Sessions; Schwelle 10 % bzw. 8 %, zwei Folgetage, Untergrenze 30 % des Gesamtmedians; Tokens = Zeichen / 3,6). Sie werden bei jedem Aufruf aus den Zeilen gerechnet, nicht gespeichert.
  - Wirkung je Marke und Kennzahl: Portierung von `effect` (7 Tage, mindestens 3 je Seite).
  - Skill-Größen: je der 12 Skills Ladungen seit dem 1. des Vormonats, Tokens je Ladung jetzt (Median der letzten 7 Tage mit Daten), vor der letzten Marke (`from_tokens` dieser Marke), Datum der letzten Marke.
  - `comparison_for(rows, stage, family, first_call_at, values) -> Vec<ComparisonLine>` für den Beleg.
- [x] `consumption/implementation.rs`: `implementation_receipt(database, implementation_id) -> ImplementationConsumption` — Stationen samt Session über dieselben Ladefunktionen wie `implementation_get` (`src-tauri/src/commands/implementation.rs`), je Station `state` (`not_started` ohne Session, `not_claude` bei anderer Betriebsart, `no_transcript` ohne Verlauf, sonst `done`) und Kopfzahlen aus dem Beleg, Themen aufsummiert ohne Einträge, Stufen-Summen, `opus_share`, `own_runs` aus `own_runs::sums_for_implementation`, `vs_stage`.
- [x] `consumption-probe`: Modi `backfill <Kopie>`, `compare <Kopie> [--stage …] [--metric …]`, `implementation <Kopie> <Umsetzungs-ID>`.
- [x] `docs/code-map.md` Zeile „Verbrauch“ ergänzen; `docs/glossary.md`: Vergleichsgruppe, Marke (automatisch, von Hand), Wirkung, Nachrechnen.
- [x] `powershell -File scripts/check.ps1` grün.
