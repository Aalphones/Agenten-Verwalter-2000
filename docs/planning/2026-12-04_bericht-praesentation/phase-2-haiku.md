# Phase 2 — Kern: Haiku gewichtet, Schaubilder an die Phase

## Kontext

- Plan-README (Kontrakt), Phase 1 (Felder `headline`, `severity`).
- `src-tauri/src/report/tidy.rs` (`TIDY_SYSTEM`, `TIDY_SCHEMA`, `TidyStop`, `to_order`, `check`, `tidy_markdown`), `src-tauri/src/report/raw.rs` (`raw_markdown`: Rohfassung, die Haiku liest), `src-tauri/src/report/assemble.rs` (Stopps, Review-Schaubilder, `ReportPhase`), `src-tauri/src/report/model.rs`.
- `docs/decisions/073-review-bericht.md` Abschnitt „Ordnung durch Haiku“.
- Verstanden (Chesterton): Schaubilder stehen heute in Stopps, damit ein Bild neben dem Code steht, den es erklärt. Sie wandern nach oben, weil sie laut Station Abläufe und Modulgrenzen zeigen, also die Phase als Ganzes — Schaubilder der Review-Station bleiben im Review.
- Fehlerklassen geprüft (Rust): keine einschlägig.

## AK

1. `TIDY_SCHEMA`: `result` höchstens 160 Zeichen; `way` höchstens 5 Etappen; jeder Stopp verlangt `weight` mit `enum` `check`/`routine`.
2. `TIDY_SYSTEM` ersetzt den Satz zu `result` durch „result: was die Phase für Benutzer oder System bewirkt, genau ein Satz, Klartext.“ und ergänzt nach dem Satz zu `look`: „weight check für alles, was der Prüfer ansehen muss (Risiko, Sicherheit, Datenverlust, ungeprüftes Verhalten, Entscheidung mit Folgen), sonst routine. Nimm die Schlagzeile eines Eintrags als Titel, wenn sie passt.“; die Etappen-Zahl im Text heißt fünf.
3. `raw_markdown` gibt je Eintrag die Schlagzeile als erste Zeile aus (`**<headline>**`), sofern vorhanden.
4. `to_order` nimmt keine `EntryTool::Figure` mehr auf. `ReportPhase.figures` enthält die Schaubilder der Spur-Stationen in Nummernfolge; Schaubilder von Review-Stationen bleiben in `ReportReview.figures`.
5. `ReportStop.weight` kommt aus der Antwort; enthält der Stopp einen Eintrag `kind: risk`, ist es `check`. Stopps aus dem Diff (`derived`) sind `check`. Ältere Ordnungen ohne `weight` ergeben `None`.
6. `tidy_markdown` schreibt das Gewicht in die Stopp-Zeile (`## <Titel> {<kind>} [check]`).

## Checkliste

- [x] `TidyStop.weight: Option<StopWeight>` (`#[serde(default)]`, damit gespeicherte Antworten lesbar bleiben); `StopWeight` mit `TS` in `model.rs`; `ReportStop.weight`.
- [x] Schema und Systemtext nach AK 1–2.
- [x] `raw_markdown` nach AK 3.
- [x] `to_order` und `assemble` nach AK 4–5; `ReportPhase.figures` ergänzen.
- [x] `tidy_markdown` nach AK 6.
- [x] `pnpm bindings`; `scripts/check.ps1` grün.
- [x] Probe gegen eine Datenbank-Kopie (`scripts/probe.ps1`, Zeile `report-probe` in `docs/probes.md`): `<Kopie> bc1ef815-4aa4-468d-ad0e-ba805943d505 tidy 4 --haiku` (Umsetzung „Bibliothek ansehen und bearbeiten“, Phase 4) — `result` ist ein Satz, jeder Stopp trägt `weight`, die Prüfung meldet keinen Fehler.
- [x] `docs/glossary.md`: Begriffe „Gewicht“ (zu prüfen, Routine) und „Schlagzeile“.

## Report-Back
