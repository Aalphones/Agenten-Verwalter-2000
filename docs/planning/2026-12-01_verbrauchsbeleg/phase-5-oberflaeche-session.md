# Phase 5 — Oberfläche: Verbrauch der Session

Rating: standard. Ergebnis: Eintrag „Verbrauch“ im Menü „Weitere Aktionen“ der Session öffnet die Verbrauchs-Ansicht im Hauptbereich, gebaut nach dem freigegebenen Entwurf.

## Kontext (vorher lesen)

- Entwurf `artifacts/entwurf/entwurf-verbrauch.html` (im Browser öffnen; Entwurfsleiste: Ansicht „Session“, Beispiele, Zustände, Breiten, Thema) und `artifacts/README.md`. Der Entwurf ist verbindlich; Werte für Abstände, Größen und Farben stehen in seinem `<style>`-Block und stammen aus `src/styles/theme.css`.
- `src/app/SessionHeader.tsx` (`renderMoreMenu`, `views`-Filter) und `SessionHeader.css` (`__menu-item`, `--active`, Container-Stufen 1400/1200/900/560), `src/stores/sessions.ts` (`SESSION_VIEWS`), `src/app/App.tsx` (Weiche nach `activeView`).
- Bausteine zum Wiederverwenden: `src/features/context/formatTokens.ts`, `src/components/Popover`, Tabellen- und Diagramm-Muster im Review-Bericht (`src/features/report/`).
- `src/lib/consumption.ts` und Bindings aus Phase 4; `src/lib/context.ts` (Abo auf `context://changed`).
- `docs/conventions/react.md`, `typescript.md`, `tailwind.md`.
- Vault-Fehlerklassen: `~/.claude/knowledge/frameworks/react.md` → `## Fehlerklassen`, Bullet „`setState` direkt im Effect-Körper bricht die Lint-Prüfung“; `~/.claude/knowledge/sprachen/typescript.md` → `## Fehlerklassen` (nichts Einschlägiges).

## Soll dieser Phase (Beschreibung des Ergebnisses, kein Nachweis, keine Abnahme) (Struktur nach Entwurf)

1. Menü „Weitere Aktionen“: Eintrag „Verbrauch“ mit Beleg-Symbol (12 px) nach „Nebenfragen“, nur bei `session.operatingMode === 'claude'`; aktiv hinterlegt (`--active`), solange die Ansicht offen ist; ein Klick öffnet die Ansicht und schließt das Menü. Kein Reiter, kein Symbol in der Kopfzeile.
2. `SESSION_VIEWS` enthält `'consumption'`, der Reiter-Filter in `SessionHeader` blendet ihn aus; bei offener Ansicht ist kein Reiter aktiv; ein Klick auf einen Reiter oder „Schließen“ führt zurück.
3. Aufbau: links eine Abschnittsliste (180 px, angeheftet, aktive Zeile mit Akzentlinie links) ab Hauptbereich > 1200 px, darunter als Leiste oben (angeheftet, Linie unten), unter 560 px nur Symbole. Abschnitte: Überblick, Verteilung, Verlauf, Teuerste Blöcke, Mehrfach gelesen (nur mit Treffern), Unteragenten (nur mit Unteragenten), Läufe des Verwalters.
4. Überblick: Überschrift „Verbrauch“ (18 px, 600), rechts Stand („berechnet HH:MM aus dem Verlauf der Kommandozeile“ bzw. „läuft · Stand nach Aufruf #n“ in Laufend-Farbe), Knöpfe „Neu berechnen“ und „Schließen“ (28 px). Kennzahlen als eine Leiste (Raster `repeat(auto-fit, minmax(128px, 1fr))`, 1 px Trennlinien): API-Gegenwert (Zusatz „davon n Unteragenten x $“, „geschätzt“ bei `usdEstimated`), Aufrufe, Modell (Anzeigename, bei mehreren Modellen Anteile als Zusatz), Startkontext („davon Grundlast …“), Spitze, Zusammenfassungen („bei …“), Cache neu geschrieben (Betrag). Unter API-Gegenwert, Aufrufe, Startkontext und Spitze die Vergleichszeile „Median … · n …“; bei `high` davor fett „über dem Üblichen“ und Wert in Wartend-Farbe; Tooltip nennt die Gruppe. Darunter die Abrechnungszeile (Cache lesen fett, Cache schreiben, Ausgabe mit Denk-Anteil, Eingabe) mit „?“ und Erklärung.
5. Verteilung: Überschrift „Wohin die Kosten gingen“, gestapelter Balken (10 px, rund), Farben `--color-chart-1` … `-6` für die sechs größten Themen, `-7` für den Rest; Legende aller Themen ab 0,5 %. Darunter der Baum als Tabelle auf eigener Fläche (Kopfband, Zebra): Spalten Posten · Tokens · ab Aufruf · mitgeschleppt (mit „?“) · Kosten · Anteil (Prozent und 60-px-Balken); Ebenen Thema (fett, Farbpunkt, Aufklapper) → Untergruppe (Einzug 30 px, „· n×“) → Einträge (Einzug 52 px, 12 px, Titel = Detail), „… weitere n“.
6. Verlauf: Diagramm 260 px hoch: Fläche des Kontexts je Aufruf (Diagrammfarbe 1, Füllung 16 %), darunter Balken der Kosten je Aufruf (Diagrammfarbe 2), Rasterlinien mit Beschriftung in Mono 10,5 px, gestrichelte Marken für Zusammenfassungen (Wartend-Farbe, „zusammengefasst“) und Neu-Schreiben (Cache-kalt-Farbe, Grund), nummerierte Punkte für die fünf teuersten Blöcke außerhalb der Grundlast; beim Überfahren Hilfslinie und Tooltip „Aufruf #i · Modell / Kontext … · Kosten …“. Legende darunter.
7. Teuerste Blöcke (20), Mehrfach gelesen (10), Unteragenten, Läufe des Verwalters (mit Summenzeile und Hinweis „Läufe, die der Verwalter selbst startet …“) als Tabellen wie im Entwurf.
8. Breiten (Container `main`): ≤ 1200 Abschnittsleiste oben; ≤ 900 entfallen in „Teuerste Blöcke“ die Spalten Art und ab Aufruf sowie die Anteils-Balken; ≤ 560 Tabellen als Karten (Name und Kosten in Zeile 1, übrige Werte mit Beschriftung darunter), Kennzahlen zweispaltig.
9. Zustände: lädt („Beleg wird berechnet“ mit Drehkreis), Fehler (Satz aus dem Core, rot, „Neu berechnen“), läuft (Aktualisierung auf `context://changed` derselben Session, höchstens alle 10 s).

## Checkliste

- [ ] `src/stores/sessions.ts`: `'consumption'` in `SESSION_VIEWS`; `SessionHeader.tsx`: Filter schließt `'consumption'` aus, Menüeintrag in `renderMoreMenu` (Icon als Inline-SVG wie im Entwurf, Text „Verbrauch“).
- [ ] `src/app/App.tsx`: Weiche `activeView === 'consumption'` → `<ConsumptionView sessionId=… onClose=…>`.
- [ ] `src/features/consumption/`: `ConsumptionView.tsx/.css` (Rahmen, Abschnittsliste mit Scroll-Beobachtung), `ConsumptionOverview.tsx` (Kopf, Kennzahlen, Abrechnung), `ConsumptionThemes.tsx` (Balken, Legende, Baum; Aufklapp-Zustand lokal), `ConsumptionCurve.tsx` (SVG, Größe über `ResizeObserver`), `ConsumptionTopBlocks.tsx`, `ConsumptionRepeated.tsx`, `ConsumptionSubagents.tsx`, `ConsumptionOwnRuns.tsx`, `useConsumption.ts` (Laden, Neu berechnen, Live-Abo; abgeleitete Werte beim Rendern statt `setState` im Effect), `consumptionTexts.ts` (alle Texte), `formatConsumption.ts` (Dollar, Cent; Tokens und Prozent aus `features/context/formatTokens.ts`). BEM-CSS je Komponente, nur semantische Tokens.
- [ ] Jede Erklärung als dezentes „?“ mit Tooltip: „mitgeschleppt“, Abrechnungszeile, Vergleichszeile, API-Gegenwert.
- [ ] `docs/code-map.md` Zeile „Verbrauch“: Oberfläche; `docs/glossary.md` ggf. ergänzen.
- [ ] `powershell -File scripts/check.ps1` grün.
