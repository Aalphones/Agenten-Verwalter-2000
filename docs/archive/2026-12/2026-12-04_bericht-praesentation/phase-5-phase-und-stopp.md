# Phase 5 — Oberfläche: Phase und Stopp

## Kontext

- Entwurf `artifacts/bericht-praesentation.html` (verbindlich): Funktionen `phasePage()`, `card()`, `routine()`, `findings()`, `screens()`, `way()`, `codeBlock()`, `split()` (Schlagzeile aus dem ersten Satz); Stile in `artifacts/_bericht-praesentation/entwurf.css` (`.card`, `.rcard`/`.rlist`, `.weight`, `.sev`, `.note__head`/`.note__kind`, `.group`, `.shots`, `.disc--wide`).
- Bestand: `src/features/report/ReportPhasePage.tsx`, `ReportStop.tsx`, `ReportCode.tsx` (misst Randnotizen per `useLayoutEffect`), `ReportResult.tsx`, `ReportChecks.tsx`, `ReportWay.tsx`, `ReportScreens.tsx`, `ReportReviewSection.tsx`, `ReportFigure.tsx`, `ReportDisclosure.tsx`, `reportCommentsContext.ts`, `src/stores/report.ts` (`focus`, `jumpToStop`).
- `docs/conventions/react.md`.
- Fehlerklasse (React, „eingeklapptes Inneres nicht im DOM“) und Befund der Bibliothek-Umsetzung (versteckter Baum maß Zeilen mit Höhe 0): Randnotizen in einer zugeklappten Karte messen 0. Deshalb rendert die Karte ihren Inhalt erst, wenn sie offen ist.

## AK

1. Reihenfolge der Seite: Kicker, Titel, Meta-Zeile, Zustand der Ordnung (wie heute), TL;DR (`result`, 18 px mit Marke), Herkunft „Haiku“, Prüfzeile, Schaubilder aus `ReportPhase.figures` (je eines mit Kopf „<caption> · von <Station>“ und Legende), Gruppe „Zu prüfen“, darin als letzte Karte „n weitere Stellen“, Gruppe „Befunde“, dann zugeklappt „Sichtabnahme“ und „Arbeitsweg“, Fuß mit zurück/weiter.
2. Stopp-Karte (`<details>`): Seitenlinie Bernstein bei „zu prüfen“, grau bei Routine, gerade Linienseite; zugeklappt Symbol der Art, Titel (13,5 px fett), `look` darunter, rechts bis zu zwei Dateinamen; offen die Code-Blöcke wie heute mit Randnotiz.
3. Randnotiz: oben Art (Warum/Risiko/Befund in der Tonfarbe), darunter fett die Schlagzeile (`headline`, sonst erster Satz bis 90 Zeichen), darunter grau der übrige Text; bei Befunden das Schild der Schwere (muss rot, sollte Bernstein, Kleinkram grau, immer mit Wort).
4. „n weitere Stellen“: zugeklappt die Titel aller Routine-Stopps mit „·“ getrennt; offen je Routine-Stopp eine Zeile, die selbst aufklappt.
5. Phase ohne Gewicht (ältere Ordnung): eine Gruppe „Stopps“ mit allen Stopps als zugeklappte Karten, ohne „weitere Stellen“.
6. `jumpToStop` öffnet die Zielkarte (und bei Routine die Sammelkarte), scrollt sie nach oben und hebt sie 1,6 s hervor; ein Sprung aus einem Review-Kommentar öffnet die Karte mit der Stelle ebenfalls.
7. Karteninhalt wird erst beim Öffnen gerendert; danach stehen die Randnotizen neben ihren Zeilen (geprüft durch Aufklappen in der App).
8. Sichtabnahme zugeklappt mit „n Bildschirme, m mit Abweichung“; offen wie heute. Arbeitsweg zugeklappt mit „n Etappen der Station“.
9. Schmal (bis 640 px): Dateinamen der Karte unter den Titel, Ziele mindestens 44 px.

## Checkliste

- [x] `ReportStop.tsx` als Karte nach AK 2, 7; offen/zu als lokaler Zustand, von `focus` geöffnet (AK 6).
- [x] Neues Bauteil `ReportRoutine.tsx` nach AK 4.
- [x] `ReportCode.tsx`: Randnotiz nach AK 3 (`headline` aus `ReportNote`, Fallback wie `split()` im Entwurf, als Funktion `headlineOf` in `reportDigest.ts`).
- [x] `ReportReviewSection.tsx`: Befunde als Karten mit Schwere; Review-Schaubilder bleiben dort.
- [x] `ReportPhasePage.tsx` nach AK 1, 5, 8; `ReportResult.tsx` zeigt das TL;DR mit Marke.
- [x] Stile nach `entwurf.css` in die jeweiligen `Report*.css`.
- [ ] (nur Prüfkette grün, App nicht angesehen) `scripts/check.ps1` grün; in `pnpm tauri dev` Phase 4 der Bibliothek-Umsetzung öffnen: Karten zu, eine Karte auf (Notizen neben den Zeilen), Sprung aus dem Überblick, 390 px.
- [x] `docs/code-map.md`: neue Bauteile `ReportRoutine`, `ReportSummaryList`, `ReportSummaryState`.

## Report-Back
