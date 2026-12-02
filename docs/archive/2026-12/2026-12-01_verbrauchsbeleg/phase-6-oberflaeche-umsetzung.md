# Phase 6 — Oberfläche: Verbrauch der Umsetzung

Rating: standard. Status: complete. Ergebnis: die Kopfzeile der Umsetzung bekommt ein Menü „Weitere Aktionen“ mit „Verbrauch“; die Ansicht zeigt Stationstabelle je Phase, Verteilung über alle Stationen, Kosten je Stufe und die Läufe des Verwalters; ein Klick auf eine Station öffnet ihren Beleg.

## Kontext (vorher lesen)

- Entwurf `artifacts/entwurf/entwurf-verbrauch.html`, Entwurfsleiste „Umsetzung“; `artifacts/README.md`.
- `src/features/implementation/ImplementationHeader.tsx` (Werkzeug-Bereich rechts, heute nur Terminal), `ImplementationView.tsx` (Weiche nach Ansicht), `src/stores/sessions.ts` (`IMPLEMENTATION_VIEWS`), `useOpenStation.ts` (Station öffnen), `StationTrail` (Rückweg-Leiste).
- Menü-Vorbild: `renderMoreMenu` in `src/app/SessionHeader.tsx` samt CSS-Klassen.
- Bausteine aus Phase 5 (`src/features/consumption/`).
- `docs/conventions/react.md`; Vault-Fehlerklassen wie Phase 5.

## Soll dieser Phase (Beschreibung des Ergebnisses, kein Nachweis, keine Abnahme) (Struktur nach Entwurf)

1. `ImplementationHeader`: rechts neben dem Terminal-Knopf ein Knopf „Weitere Aktionen“ (28 × 28, drei Punkte) mit Menü und einem Eintrag „Verbrauch“ (aktiv hinterlegt bei offener Ansicht). `IMPLEMENTATION_VIEWS` enthält `'consumption'`, ohne Reiter.
2. Überblick: Überschrift „Verbrauch der Umsetzung“, Stand, „Neu berechnen“, „Schließen“ (zurück zu „Ablauf“); Kennzahlen-Leiste: API-Gegenwert („n Stationen“), Aufrufe, Opus-Anteil („Sonnet …“), teuerste Station („Stufe · Anteil“), höchste Spitze, Grundlast-Anteil.
3. Stationstabelle gruppiert nach Phase: Gruppenkopf (Akzentlinie links, „Phase <n> · <Titel>“ bzw. Titel bei gleichem Schlüssel, Summe und Anteil), Zeilen je Station: Station („Stufe · #Nr“), Modell (Opus in Akzent-Textfarbe), Aufrufe, Kosten, Anteil, ggü. Stufe („+12 %“, Wartend-Farbe bei `vsStageHigh`, Tooltip mit Median und n), Start, Spitze, größter Posten („Thema 38 %“), Hinweise „zusammengefasst“ (Wartend-Fläche) und „Cache neu ×n“ (Cache-kalt-Fläche) nur wenn vorhanden. Stationen ohne Session: „noch nicht gestartet“ grau, ohne Zahlen; ohne Verlauf: „kein Verlauf“; andere Betriebsart: „andere Betriebsart“.
4. Klick auf eine Station mit Beleg öffnet ihre Session mit Ansicht `'consumption'`; die Rückweg-Leiste führt zurück in den Verbrauch der Umsetzung.
5. „Wohin die Kosten gingen · alle Stationen“: Balken, Legende und Baum (Thema → Untergruppe, ohne Einträge) wie in Phase 5; „Je Stufe“: Stufe · Stationen · Aufrufe · je Station · Kosten · Anteil; „Läufe des Verwalters für diese Umsetzung“ wie in Phase 5.
6. Breiten wie Phase 5; ≤ 900 entfallen die Spalten Start und die Anteils-Balken.

## Checkliste

- [x] `src/stores/sessions.ts`: `'consumption'` in `IMPLEMENTATION_VIEWS`; Navigation „Station mit Ansicht öffnen“ (`useOpenStation` um die Zielansicht erweitern oder `showView('consumption')` nach dem Öffnen).
- [x] `ImplementationHeader.tsx`: Menü-Knopf und Menü; Filter der Reiter schließt `'consumption'` aus.
- [x] `ImplementationView.tsx`: Weiche → `<ImplementationConsumption implementationId=…>`.
- [x] `src/features/consumption/ImplementationConsumption.tsx/.css`, `StationConsumptionTable.tsx`, `useImplementationConsumption.ts`; Wiederverwendung von `ConsumptionThemes` (Modus ohne Einträge) und `ConsumptionOwnRuns`.
- [x] `docs/code-map.md` Zeilen „Verbrauch“ und „Umsetzung“ (Menü in der Kopfzeile).
- [x] `powershell -File scripts/check.ps1` grün.
