# Phase 7 — Oberfläche: Vergleich über alle Sessions

Rating: standard. Ergebnis: „Verbrauch vergleichen“ im Kontingent-Fenster öffnet die Vergleichsansicht im Hauptbereich: Filter, Kennzahlen, Wochenverlauf mit Marken, Marken-Tabelle mit Wirkung samt „Marke setzen“ und Entfernen, Skill-Größen, Fortschritt beim Nachrechnen.

## Kontext (vorher lesen)

- Entwurf `artifacts/entwurf/entwurf-verbrauch.html`, Entwurfsleiste „Vergleich“ (Filter, Kennzahl-Umschalter, Marke setzen, Zustand „lädt“ = Nachrechnen) und Kontingent-Fenster (Seitenleisten-Fuß anklicken); `artifacts/README.md`.
- `src/features/usage/UsagePopover.tsx/.css` (Fuß mit „Aktualisieren“), `src/stores/sessions.ts` und `src/app/App.tsx` (Muster `showLibrary`: Hauptbereich ersetzen, `isMainReplaced`).
- Rückgängig-Muster: `useReportAccept` mit `ReportAcceptToast` (`src/features/report/`).
- `src/lib/consumption.ts` (`loadConsumptionCompare`, `startConsumptionBackfill`, `addConsumptionMark`, `removeConsumptionMark`, `onConsumptionBackfill`).
- Bausteine aus Phase 5; `docs/conventions/react.md`; Vault-Fehlerklassen wie Phase 5.

## Soll dieser Phase (Beschreibung des Ergebnisses, kein Nachweis, keine Abnahme) (Struktur nach Entwurf)

1. Kontingent-Fenster: im Fuß links ein Link-Knopf „Verbrauch vergleichen →“ (Akzent-Textfarbe), rechts unverändert „Aktualisieren“; ein Klick schließt das Fenster und öffnet die Vergleichsansicht.
2. Kopf der Ansicht (48 px): Titel „Verbrauch über alle Sessions“, rechts „Schließen“ (zurück zur vorigen Ansicht). Abschnittsliste: Überblick, Verlauf, Marken, Skills (Verhalten wie Phase 5).
3. Überblick: rechts „<n> Sessions seit <Datum> · zuletzt nachgerechnet HH:MM“; Filterzeile: Zeitraum als Segment (30 Tage · 90 Tage · alles), Stufe als Auswahl (alle Sessions, alle Stationen, einzelne Sessions, je Stufe), Modell als Auswahl (alle, Opus, Sonnet, Fable, Haiku); Kennzahlen-Leiste: Sessions, API-Gegenwert, Median je Session, Median je Aufruf (Cent), Median Startkontext, Opus-Anteil. Voreinstellung: alles, Stufe „Umsetzung“, Modell alle; die Wahl wird je Nutzer gemerkt (Zustand im Store, flüchtig reicht).
4. Verlauf: Kennzahl-Segment (Kosten je Session · Kosten je Aufruf · Startkontext · Spitze · Aufrufe · Anteil Grundlast); Diagramm 240 px: Median je Woche als Linie mit Punkten (Tooltip: Woche, Median, mittlere Hälfte, n), mittlere Hälfte als Band, Marken als senkrechte Linien (automatisch gestrichelt in Akzentfarbe, von Hand durchgezogen in Primärtext), oben je Tag ein Fähnchen mit Nummer bzw. Nummernbereich („5–7“), Tooltip mit allen Marken des Tages; Legende.
5. Marken: Kopf „Marken · <Kennzahl> 7 Tage vorher und nachher“ mit Knopf „Marke setzen“ (Dialog: Datum, Text, „Abbrechen“, „Speichern“; Speichern ohne Text gesperrt). Tabelle: Marke („<Nr> · <TT.MM.>“ in Mono, dann Text) · Änderung (automatisch: „8,4k → 11,1k“ als zarte Akzentfläche; von Hand: „von Hand“ grau) · vorher · n · nachher · n · Wirkung („−16 %“ grün, „+12 %“ Wartend-Farbe, „zu wenig“) · Entfernen (×) nur bei Marken von Hand, mit 8 s Rückgängig. Hinweis darunter: Regel der automatischen Marken und „Marken am selben Tag teilen sich die Wirkung; der Vergleich zeigt einen Zusammenhang, keinen Beweis.“
6. Skills: Skill · Ladungen seit 1. des Vormonats · jetzt · vor der letzten Änderung · Änderung (%) · geändert am.
7. Nachrechnen: fehlen Kennzahlen, startet die Ansicht `startConsumptionBackfill`; solange es läuft, steht statt des Inhalts „Verläufe nachrechnen · <done> von <total> Sessions · einmalig, danach nur neue“ mit Fortschrittsbalken (Ereignis `consumption://backfill`); danach lädt die Ansicht neu.
8. Breiten wie Phase 5; ≤ 560 Marken als Karten (Marke und Wirkung in Zeile 1).

## Checkliste

- [x] `src/stores/sessions.ts`: `showConsumptionCompare`, `openConsumptionCompare`, `closeConsumptionCompare` analog `showLibrary`; Filterzustand des Vergleichs im Store.
- [x] `src/app/App.tsx`: Weiche und `isMainReplaced` erweitern.
- [x] `src/features/usage/UsagePopover.tsx/.css`: Link-Knopf im Fuß.
- [x] `src/features/consumption/ConsumptionCompare.tsx/.css`, `CompareFilters.tsx`, `CompareChart.tsx`, `CompareMarks.tsx` (Tabelle, Dialog, Entfernen mit Rückgängig), `CompareSkills.tsx`, `useConsumptionCompare.ts` (Laden, Nachrechnen-Abo, Filterwechsel lädt neu); zusätzlich `useMarkRemoval.ts` (8-s-Frist).
- [x] Texte (Abweichung: eigene Datei `compareTexts.ts` statt `consumptionTexts.ts`); „?“-Erklärungen an Wirkung und Änderung.
- [x] `docs/code-map.md` Zeilen „Verbrauch“ und „Kontingent“; `docs/glossary.md` braucht keine Ergänzung.
- [x] `powershell -File scripts/check.ps1` grün.
