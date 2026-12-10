# Phase 3: Verbrauch, Erwartung, Summenzeile, Doku

Rating: standard. Oberfläche plus Doku; verbindliche Optik ist `artifacts/phasenkarte-entwurf.html`.

## Kontext (vor dem Start lesen)

- Alles aus Phase 2, dazu `src/features/consumption/useImplementationConsumption.ts`, `src/lib/consumption.ts` (`loadImplementationConsumption`)
- `src/lib/bindings/StationConsumption.ts`, `ImplementationConsumption.ts`
- `src-tauri/src/consumption/implementation.rs` (`station_line`: Bedeutung von `state` und `vsStage`), `src-tauri/src/consumption/` (`receipt_for_session`, Feld `comparison`)
- `src/features/implementation/ImplementationView.tsx` (rendert `CardStack`; ruft heute den Verbrauchs-Hook nicht auf), `CardStack.tsx`
- `docs/code-map.md`, `docs/glossary.md`

## Abnahmekriterien

1. **Messung zuerst:** Dauer von `loadImplementationConsumption` für die Umsetzung mit den meisten Stationen in einer Datenbank-Kopie ermitteln (`scripts/db-copy.ps1`, Probe nach `docs/probes.md`; nie gegen die echte Datenbank). Ergebnis in den Report-Back. Regel: unter 1 Sekunde → die Karte lädt bei Fokuswechsel, bei Zustandswechsel der Station und alle 60 Sekunden, solange die fokussierte Station läuft. 1 Sekunde oder mehr → nur bei Fokuswechsel und Zustandswechsel, kein Zeitgeber.
2. **Verbrauchszeile** („Verbrauch“, eine Zeile, Umbruch erlaubt) auf jeder Station mit `state == "done"`: Dollar fett (deutsches Format, `$ 4,92`), Mini-Balken (72 × 6 px) mit Median-Strich, Faktor „× Median“, Aufrufe, „Kontext-Spitze 142k“, „n Verdichtung(en)“. Der Faktor = `1 + vsStage`; amber, wenn `vsStageHigh`; grün, wenn der Faktor höchstens 1 beträgt; sonst Standardfarbe. Fehlt `vsStage` (kein Median), entfallen Balken und Faktor. Der Balken endet bei `max(usd, median) * 1,25`, der Median-Strich sitzt bei `median / Skala`.
3. Zahlenformat: Kontext in k (`142k`, Ganzzahl), Dollar mit Komma und zwei Nachkommastellen, `font-variant-numeric: tabular-nums`.
4. Stationen mit `state` `not_claude` oder `no_transcript`: statt der Zeile ein Satz „Kein Verbrauch ermittelbar (andere Betriebsart oder kein Verlauf).“ in gedämpfter Farbe. Stationen mit `not_started` und Zustand offen/wartend/bereit: Zeile „Erwartung ≈ $ X · Median der Stufe · n Läufe“, wenn irgendeine Station derselben Stufe (`stage`) ein `vsStageMedianUsd` hat; sonst keine Zeile.
5. Tooltips: an der Zeile „Kontext-Spitze …, Verdichtungen …, Hauptthema … (Anteil)“ aus den Feldern; am Faktor „So viel teurer oder billiger als der mittlere Lauf dieser Stufe (Median aus n Läufen).“; an „Verdichtung“ „Der Agent hat seinen Kontext zusammengefasst, weil er voll war.“; an „Erwartung“ „Mittlerer Preis bisheriger Läufe dieser Stufe.“
6. **Summenzeile** in der Kartei-Leiste (`CardStack`, neben dem Etikett „Kartei“): „$ 9,41 bisher · 127 Aufrufe · Opus-Anteil 78 %“ aus `ImplementationConsumption.usd`, `calls`, `opusShare` (gerundet auf ganze Prozent). Fehlen die Daten oder schlägt das Laden fehl, bleibt die Leiste wie bisher, ohne Fehlermeldung.
7. Ein Fehler beim Laden des Verbrauchs verändert die Karte sonst nicht (alles andere bleibt sichtbar).
8. Doku: `docs/code-map.md` (Zeile „Umsetzung“ und „Stationsstufe“ um die neuen Dateien und den Befehl ergänzen), `docs/glossary.md` (Begriffe „Startprompt“, „Median der Stufe“ falls noch nicht vorhanden), ADR 096 verlinkt aus der Code-Map.
9. Prüfkette grün.

## Checkliste

- [ ] Messung nach Kriterium 1; Median-Annahme prüfen: in `src-tauri/src/consumption/` nachlesen, ob `comparison.median` für alle Stationen derselben Stufe gleich ist. Ist er es nicht, wird für „Erwartung“ der Median der Station mit der niedrigsten Sitzungsnummer derselben Stufe genommen (festgelegt, nicht neu entscheiden)
- [ ] `ImplementationView.tsx`: `useImplementationConsumption(implementation.id)` aufrufen und `data` an `CardStack` reichen; Nachladen nach Kriterium 1 (`recalculate()`)
- [ ] `StationCost.tsx` + `StationCost.css` (neu): Verbrauchszeile, Sätze für die Sonderfälle, Erwartungszeile; Rechenhelfer (Faktor, Skala, Formate) als reine Funktionen in `implementationTexts.ts` oder einer neuen `consumptionText.ts` nach Muster der vorhandenen Textdateien
- [ ] `StationCard.tsx`: Prop `consumption: StationConsumption | null` und `expectedMedianUsd: number | null` entgegennehmen und `StationCost` vor `StationActions` rendern; `CardStack.tsx` berechnet beides aus `ImplementationConsumption`
- [ ] Summenzeile in `CardStack.tsx` und `CardStack.css`
- [ ] Doku nach Kriterium 8
- [ ] `scripts/check.ps1` grün, Commit

## Report-Back

(Umsetzer füllt aus)
