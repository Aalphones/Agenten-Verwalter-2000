# Review-Bericht: Plan-Ordner annehmen, Nachfrage begrenzen

| Phase | Inhalt | Rating | Status |
|---|---|---|---|
| 1 | Plan-Ordner als Ort, Nachfrage, Kürzung | standard | complete |

Auf Wunsch des Benutzers ohne vorab geparkten Plan direkt umgesetzt; Entscheidungen in [ADR 088](../../decisions/088-bericht-plan-ordner.md).

## Summary

`report_note`, `report_figure` und `report_screen` nehmen Dateien unter `docs/planning` im Arbeitsordner des Vorhabens an. Die Fertigmeldung fragt nur noch nach einer Erklärung, wenn eine geschriebene Datei in einem Repository der Session oder in diesem Ordner liegt. Bereiche über 80 Zeilen werden gekürzt.

Belegt per `report-probe` gegen eine präparierte Datenbank-Kopie: Ort relativ und absolut im Plan-Ordner, Kürzung auf 80 Zeilen, Fehlersatz außerhalb, Nachfrage bei Plan- und Repository-Datei, keine Nachfrage bei sonstiger Datei, Notiz im Bericht. Nicht in der laufenden App gelaufen. Die gemeldeten 38 Fehlaufrufe stammen aus einem Vorhaben, das in der Datenbank dieses Rechners fehlt.

## Files touched

`src-tauri/src/report/{anchor,assemble,mod,tools}.rs`, `src-tauri/examples/report-probe.rs`, `docs/decisions/088-bericht-plan-ordner.md`, `STATE.md`.

## Commits

`fix(implementation): Plan-Ordner im Review-Bericht annehmen`

## Deviations from plan

Keine.

## Follow-ups

- Notizen am Plan-Ordner haben keinen Code-Ausschnitt und kein Sprungziel.
