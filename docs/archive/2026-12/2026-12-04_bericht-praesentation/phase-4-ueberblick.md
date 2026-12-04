# Phase 4 — Oberfläche: Überblick

## Kontext

- Entwurf `artifacts/bericht-praesentation.html` (verbindlich): Funktionen `overview()`, `overviewState()`, `ilist()`, `phaseRows()`, `figure()`; Stile in `artifacts/_bericht-praesentation/entwurf.css` (Abschnitte TL;DR, Kennzahlen-Leiste, `.ilist`/`.ilink`, `.steps`, `.ov__grid`, `.fig`, `.plist`/`.prow`). Zustände über die Entwurfsleiste „Fazit“: fertig, wird geschrieben, Umsetzung läuft, älterer Bericht.
- Bestand: `src/features/report/ReportOverview.tsx` + `.css`, `reportDigest.ts` (`overviewFacts`, `checksSummary`, `lookItems`, `riskItems`, `openFindings`), `reportTexts.ts`, `ReportToc.tsx`, `ReportView.tsx`, `ReportFigure.tsx`/`ReportDiagram.tsx` (Mermaid), `ReportTidyState.tsx` (Muster der Zustandsleiste mit Knopf), `src/stores/report.ts` (`jumpToStop`), `src/lib/report.ts`.
- `docs/conventions/react.md`, `typescript.md`, `tailwind.md`.
- Verstanden (Chesterton): `lookItems` füllt heute „Worauf achten“ aus `look` aller Stopps; der Abschnitt entfällt, weil „Was du tun musst“ (Fazit) und ohne Fazit „Risiken und Befunde“ ihn ersetzen. `riskItems`/`openFindings` bleiben für den Zustand ohne Fazit.
- Fehlerklassen geprüft (React, TypeScript): keine einschlägig.

## AK

1. Kopf: Kicker und Titel wie heute, darunter eine Kennzahlen-Zeile (`.facts`: Phasen, Commits, Dateien +/−, Prüfkette) statt der fünf Kacheln.
2. Mit Fazit, in dieser Reihenfolge: TL;DR (18 px, Marke „TL;DR“ in Akzent-Textfarbe), Herkunftszeile „Sonnet · Fazit“ mit Zeitpunkt; „Was sich geändert hat“ (`ilink--change`, Pfeil grün); „Gesamtbild“ mit Kopf (Bildsymbol, `caption`, Schild „Ablauf“ oder „Aufbau“) und Legende neu/geändert, nur wenn `picture` da ist; zweispaltig ab 901 px Inhaltsbreite: links „Was du tun musst“ (Symbol je `kind`: must rot Kreis, risk Bernstein Dreieck, note grau Info) und „In der App ansehen“ als nummerierte Liste ohne Häkchen, rechts „Entschieden“; darunter „Phasen“.
3. Jeder Punkt ist ein Knopf und ruft `jumpToStop({ implementationId, phaseKey, stopIndex })`; ohne `stop` springt er auf die Phase.
4. Phasenzeile: Schlüssel, Titel, TL;DR (`result`), Zeile „n Stopps zu prüfen · m Routine · Schaubilder · Bildschirme“, rechts die Station; nicht begonnene Phasen gedämpft mit „folgt“.
5. Ohne Fazit: Zustandsleiste statt TL;DR — „Sonnet schreibt das Fazit.“ mit Laufzeit und „Abbrechen“; „Fazit folgt nach der letzten Station.“ mit „Fazit jetzt schreiben“; „Kein Fazit.“ mit primärem „Fazit schreiben lassen“; bei `summary_error` „Fazit fehlgeschlagen.“ mit Grund und „Neu schreiben“. Darunter „Risiken und Befunde“ (alle Risiken und Befunde aus `riskItems`/`openFindings`, Schlagzeile statt Text), dann „Phasen“.
6. Inhaltsverzeichnis: „Überblick“ zeigt ohne Fazit den Zustand als kleine Zeile; jede Phase „n zu prüfen“.
7. Schmal (bis 820 px Inhaltsbreite): eine Spalte, Ziele mindestens 44 px hoch, keine waagerechte Bildlaufleiste der Seite bei 390 px.

## Checkliste

- [x] `ReportOverview.tsx` neu aufbauen nach AK 1–5; neue Bauteile `ReportSummaryList.tsx` (Liste aus `SummaryItem`/`SummaryTodo`) und `ReportSummaryState.tsx` (Zustandsleiste) in `src/features/report/`.
- [x] Gesamtbild mit dem vorhandenen Mermaid-Bauteil zeichnen (`ReportDiagram`), Legende als eigenes kleines Element.
- [x] `reportDigest.ts`: `lookItems` entfernen (keine anderen Aufrufer — vorher per Grep belegen), Kennzahlen-Zeile aus `overviewFacts`.
- [x] Texte nach `reportTexts.ts`; Stile in `ReportOverview.css` nach `entwurf.css` (Tokens der App, keine neuen Farben).
- [x] `ReportToc.tsx` nach AK 6; Store hört auf `summarizing` aus `report://changed`.
- [x] `scripts/check.ps1` grün.
- [ ] In `pnpm tauri dev` den Überblick einer fertigen Umsetzung bei 1366 px hell und dunkel und bei 390 px ansehen und mit dem Entwurf vergleichen — nicht gelaufen (Phase 5 oder Betrieb).

## Report-Back
