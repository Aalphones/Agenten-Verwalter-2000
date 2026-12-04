# Phase 3 — Kern: Fazit der Umsetzung durch Sonnet

## Kontext

- Plan-README (Kontrakt `ReportSummary`, AK 8), Entwurf `artifacts/bericht-praesentation.html` und `artifacts/_bericht-praesentation/beispiel.js` (Beispiel einer Antwort: `fazit`).
- `src-tauri/src/report/mod.rs`: `on_station_completed`, `phase_finished_by`, `TidyRuns`/`TidyClaim`/`start_phase_end`/`run_phase_end`/`tidy_phase` (Muster für Lauf, Abbruch, Speichern, `emit_changed`), `order_session_id` (Betriebsart).
- `src-tauri/src/agents/claude/print.rs`: `ask_model`, `HaikuRequest`, `OwnRun`, `OWN_RUN_*`; `src-tauri/src/consumption/classify.rs` (Bezeichnung je Zweck).
- `src-tauri/src/report/mermaid_check.rs` (`problems`), `src-tauri/src/report/tidy.rs` (`check` als Muster der Antwortprüfung), `src-tauri/src/commands/report.rs`, `src-tauri/src/db/report.rs`.
- Fehlerklassen geprüft (Rust): keine einschlägig.

## AK

1. Neues Modul `src-tauri/src/report/summary.rs` ohne App und Datenbank: `SUMMARY_SYSTEM`, `SUMMARY_SCHEMA` (einzeilig wie `TIDY_SCHEMA`), `SUMMARY_TIMEOUT` = 180 s, `summary_input(view: &ReportView, files: &[RepoFiles]) -> String`, `check(answer, view) -> Result<ReportSummary, String>`.
2. Eingabe: je geordneter Phase Schlüssel, Titel, `result`, je Stopp Index, Titel, Gewicht, `look` und die Schlagzeilen seiner Einträge (sonst erster Satz), Risiken und Befunde mit Schwere, die Mermaid-Quellen aus `ReportPhase.figures`, je Repository die geänderten Dateien mit +/−. Keine Patchs.
3. `SUMMARY_SYSTEM` verlangt: `tldr` ein Satz über die ganze Umsetzung; `changes` höchstens 8 Verhaltensänderungen (je Satz, `sub` höchstens ein Halbsatz); `todo` alles, was der Prüfer tun oder wissen muss, jedes Risiko und jeder Befund mit Schwere `must` kommt vor (`kind` must/risk/note); `check` höchstens 6 Schritte in der App; `decisions` höchstens 5 Entscheidungen mit Grund; jeder Punkt nennt `phase_key` und `stop`. `picture` nur, wenn Schaubilder vorliegen: ein Mermaid-Flussdiagramm, zusammengesetzt aus deren Knoten und Kanten, keine neuen Bauteile; `classDef add`/`chg` für neu/geändert; sonst `null`.
4. `check` verwirft einen Punkt, dessen `phase_key` keine geordnete Phase oder dessen `stop` keinen Stopp dieser Phase nennt (der Punkt fällt weg, das Fazit bleibt); `picture` mit Befund aus `mermaid_check::problems` fällt weg. Ist `tldr` leer, gilt das Fazit als gescheitert.
5. `run_summary(app, implementation_id, cancel)` in `report/mod.rs`: lädt den Bericht (`load`), fragt `ask_model(.., ModelId::Sonnet, ..)` mit `OwnRun { purpose: OWN_RUN_REPORT_SUMMARY, .. }` in der Betriebsart von `order_session_id` der letzten Phase, speichert in `report_summaries` (`summary_json`, `summary_at`, bei Fehler `summary_error`), sendet `report://changed` mit `summarizing`.
6. Automatisch: `on_station_completed` startet nach der Phasen-Ordnung das Fazit, wenn danach keine Agenten-Station der Umsetzung mehr offen ist — im selben Thread hinter `run_phase_end`, damit das Fazit die frische Ordnung liest. Läuft schon ein Fazit, startet keins (eigenes `SummaryRuns` nach Bauart `TidyRuns`, Schlüssel = Umsetzung).
7. Befehle `report_summarize` und `report_cancel_summary` in `commands/report.rs`, Wrapper in `src/lib/report.ts`. `load` füllt `ReportView.summary`, `summarizing_since`, `summary_error`.
8. `OWN_RUN_REPORT_SUMMARY = "report_summary"` mit Bezeichnung „Bericht-Fazit“ in `consumption/classify.rs`.
9. Schalter „Review-Bericht“ aus → kein Fazit (`is_switched_off`).

## Checkliste

- [ ] `summary.rs` nach AK 1–4; Typen `ReportSummary`, `SummaryItem`, `SummaryTodo`, `SummaryPicture` in `model.rs` (Kontrakt der README).
- [ ] DB-Funktionen `store_summary`, `store_summary_error`, `load_summary` in `db/report.rs`, Durchreichung im `SessionRegistry` wie `store_report_tidy`.
- [ ] `SummaryRuns`, `run_summary`, Anstoß aus `on_station_completed` nach AK 5–6.
- [ ] Befehle, Registrierung in `lib.rs`, Wrapper, `ReportChangedEvent.summarizing`.
- [ ] `report-probe` um `<Kopie> <Umsetzungs-ID> summary [--sonnet]` erweitern (ohne `--sonnet`: Eingabe drucken; mit: Aufruf, Antwort, Prüfergebnis, ohne zu speichern); Zeile in `docs/probes.md` ergänzen.
- [ ] Probe `summary --sonnet` für `bc1ef815-4aa4-468d-ad0e-ba805943d505` fahren: jeder Verweis gültig, Gesamtbild nur mit Knoten aus den Schaubildern der Phasen 1 und 2; Ergebnis im Report-Back festhalten.
- [ ] `pnpm bindings`; `scripts/check.ps1` grün; `docs/code-map.md` Zeile „Review-Bericht“ um `summary.rs` ergänzen.

## Report-Back
