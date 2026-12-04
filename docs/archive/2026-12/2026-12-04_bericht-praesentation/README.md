# Review-Bericht als Präsentation

Der Review-Bericht einer Umsetzung ist zu lang: 93 Phasen mit Bericht tragen 524 Erklärungen, 114 Risiken und 164 Befunde (gut 8 Notizen je Phase), dazu nur 9 Schaubilder, und die Phasenseite zeigt jeden Stopp mit aufgeklapptem Code. Ziel: Der Benutzer sieht in zehn Sekunden, was sich im System geändert hat, und geht bei Bedarf bis zur Codezeile. Entwurf: [artifacts/bericht-praesentation.html](artifacts/bericht-praesentation.html), Entscheidung: ADR 089 (entsteht in Phase 1).

## Phasen

| # | Phase | Stufe | Status |
|---|---|---|---|
| 1 | Kern: Schlagzeile, Schwere und Anweisung an die Stationen | standard | complete |
| 2 | Kern: Haiku gewichtet, Schaubilder an die Phase | standard | complete |
| 3 | Kern: Fazit der Umsetzung durch Sonnet | heikel | complete |
| 4 | Oberfläche: Überblick | standard | complete |
| 5 | Oberfläche: Phase und Stopp | heikel | complete |
| 6 | Abschluss | mechanisch | complete |

## Kontrakt

Neue und geänderte Felder über die Tauri-Grenze (`src-tauri/src/report/model.rs`, danach `pnpm bindings`):

- `ReportNote.headline: Option<String>` — Schlagzeile der Station; `None` bei älteren Einträgen.
- `ReportFinding.headline: Option<String>`, `ReportFinding.severity: Option<FindingSeverity>` mit `FindingSeverity = "must" | "should" | "minor"`.
- `ReportStop.weight: Option<StopWeight>` mit `StopWeight = "check" | "routine"`; `None` = Ordnung älter als Phase 2.
- `ReportPhase.figures: Vec<ReportFigure>` — Schaubilder der Spur-Stationen, oben auf der Phasenseite.
- `ReportView.summary: Option<ReportSummary>`, `ReportView.summarizing_since: Option<f64>`, `ReportView.summary_error: Option<String>`.
- `ReportSummary { tldr: String, changes: Vec<SummaryItem>, todo: Vec<SummaryTodo>, check: Vec<SummaryItem>, decisions: Vec<SummaryItem>, picture: Option<SummaryPicture>, at: f64 }`
- `SummaryItem { text: String, sub: Option<String>, phase_key: String, stop: Option<u32> }`; `SummaryTodo` = `SummaryItem` + `kind: "must" | "risk" | "note"`; `SummaryPicture { view: "flow" | "architecture", caption: String, mermaid: String }`.
- `ReportChangedEvent.summarizing: bool`.
- Werkzeug `report_note`: neues Pflichtfeld `headline` (1–80 Zeichen), neues Feld `severity` (`must`/`should`/`minor`, Pflicht bei `kind: "finding"`).
- Befehl `report_summarize(implementation_id)` (neu) und `report_cancel_summary(implementation_id)` (neu).
- Datenbank: Migration `030_report_presentation.sql` — `report_entries.headline TEXT`, `report_entries.severity TEXT`, Tabelle `report_summaries`.

## Finale AK

1. Der Überblick einer fertigen Umsetzung beginnt mit TL;DR, „Was sich geändert hat“, Gesamtbild (falls Schaubilder vorliegen), „Was du tun musst“ mit „In der App ansehen“, „Entschieden“ und der Phasenliste mit je einem TL;DR-Satz — wie im Entwurf, Zustand „fertig“.
2. Jeder Punkt von „Was sich geändert hat“, „Was du tun musst“, „In der App ansehen“ und „Entschieden“ springt auf die Phase und klappt den genannten Stopp auf.
3. Ohne Fazit (läuft, wird geschrieben, älterer Bericht) zeigt der Überblick den Zustand mit Knopf und alle Risiken und Befunde der Stationen; kein Risiko verschwindet.
4. Die Phasenseite zeigt TL;DR, Prüfzeile, Schaubilder der Station, „Zu prüfen“ als zugeklappte Karten, den Rest als eine Karte „weitere Stellen“, Befunde mit Schwere, Sichtabnahme und Arbeitsweg zugeklappt.
5. Ein Stopp mit einem Risiko oder Befund steht immer unter „Zu prüfen“, gleich was Haiku gewichtet.
6. Stationen liefern je Notiz eine Schlagzeile und je Befund eine Schwere; ein Schaubild nur, wenn sich ein Ablauf oder die Grenzen zwischen Modulen ändern.
7. Ältere Berichte bleiben lesbar: Schlagzeile aus dem ersten Satz, Phasen ohne Gewicht zeigen alle Stopps zugeklappt unter „Stopps“.
8. Das Fazit entsteht automatisch nach der letzten Agenten-Station der Umsetzung und auf Knopfdruck; jeder Verweis darin zeigt auf eine vorhandene Phase und einen vorhandenen Stopp, sonst wird er verworfen.

## Von mir gesetzt

- Schlagzeile ist Pflichtfeld im Werkzeug, nicht optional — sonst liefern Stationen sie nicht (die 9 Schaubilder in 93 Phasen zeigen das Muster).
- Schaubilder ordnet Haiku nicht mehr in Stopps; sie stehen oben an der Phase, Schaubilder der Review-Station bleiben im Review-Abschnitt.
- Stopps aus dem Diff (ohne Erklärung der Station) gelten als „zu prüfen“: unerklärter Code ist prüfwürdig.
- Das Fazit liest nur geordnete Phasen, Schlagzeilen, Schaubilder und Dateilisten mit Zeilenzahlen, keine Patchs.
- Kennzahlen des Überblicks werden eine Zeile unter dem Titel statt fünf Kacheln.
- Der Abschnitt „Worauf achten“ des bisherigen Überblicks entfällt; „Was du tun musst“ ersetzt ihn, ohne Fazit die Liste „Risiken und Befunde“.

## Konfidenz

- 🟡 Sonnet erfindet im Gesamtbild Verbindungen, die es nicht gibt. Prüfung in Phase 3: Fazit für die Umsetzung „Bibliothek ansehen und bearbeiten“ per Probe erzeugen und das Bild mit den beiden Schaubildern der Station vergleichen.
- 🟡 Randnotizen messen ihre Höhe beim Zeichnen; in einer zugeklappten Karte ist alles 0 hoch. Phase 5 rendert den Karteninhalt erst beim Aufklappen; Prüfung: Karte aufklappen, Notizen stehen neben ihren Zeilen.
- 🟡 Haiku hält die Ein-Satz-Grenze nicht. Das Schema begrenzt `result` auf 160 Zeichen; Prüfung in Phase 2 per „Neu ordnen“ an einer vorhandenen Phase.

## Summary

Der Review-Bericht ist eine Präsentation: Stationen liefern je Notiz eine Schlagzeile und je Befund eine Schwere (Migration 030), Haiku gewichtet die Stopps in „zu prüfen“ und „Routine“ und setzt Schaubilder oben an die Phase, Sonnet schreibt nach der letzten Agenten-Station ein Fazit der Umsetzung (TL;DR, Änderungen, Aufgaben, Ansehen, Entscheidungen, Gesamtbild) mit geprüften Sprüngen auf Phase und Stopp. Überblick und Phasenseite zeigen das als Karten; ohne Fazit bleibt die Liste aller Risiken und Befunde. Finale AK 1–8 am Code abgeglichen; Prüfkette grün je Phase. Nicht in der laufenden App angesehen, der Anstoß des Fazits dort nicht erprobt.

## Files touched

Core: `src-tauri/src/report/` (`model.rs`, `mod.rs`, `summary.rs` neu, `tidy.rs`, `tools.rs`, `assemble.rs`, `raw.rs`), `db/report.rs`, Migration `030_report_presentation.sql`, `commands/report.rs`, `sessions/registry/report.rs`, `agents/claude/process.rs` (`report_prompt`), Review-Skill, `examples/report-probe.rs`. Oberfläche: `src/features/report/` (Überblick, Phasenseite, Stopp-Karten, `ReportRoutine`, `ReportSeverity`, `ReportSummary*`, `ReportStateBar`, `reportDigest.ts`, `reportTexts.ts`), `src/lib/report.ts`, Bindings. Doku: ADR 089 und 073, Glossar, Code-Map, Probes.

## Commits

84c99e7, 96ba270, 79331e8, 021ffb2, 3d052be; Abschluss: Archiv und Release v0.88.0.

## Deviations from plan

Keine Abweichung an den finalen AK gefunden. Das Fazit läuft in demselben Thread wie die Ordnung (`report-summary` hinter der Ordnung der letzten Phase), nicht als eigener Auslöser.

## Follow-ups

- In der laufenden App ansehen: Überblick mit Fazit, aufgeklappte Karte (Randnotizen stehen neben ihren Zeilen), Knopf „Fazit schreiben“.
- Sonnet erfindet im Gesamtbild womöglich Verbindungen; die Probe in Phase 3 bestand, ein zweiter Blick an einer echten Umsetzung steht aus.
