# Phasenkarte mit Auftrag, Abschluss und Verbrauch

Die große Karte der Kartei (`StationCard`) zeigt bisher nur Titel, Modell, Zustand und bei fertigen Stationen die Ergebniszeile. Dieser Plan ergänzt sie um den Auftrag (Kurzfassung, aufklappbar mit Startprompt), den Abschluss (Ergebniszeile plus aufklappbarer voller Bericht), Start- und Endzeit und den Verbrauch (eine Zeile). Pixel-Referenz ist der freigegebene Entwurf [artifacts/phasenkarte-entwurf.html](artifacts/phasenkarte-entwurf.html).

## Phasen

| Phase | Titel | Rating | Status |
|---|---|---|---|
| 1 | Speicher und Befehl: erste Nachricht und Bericht ablegen, `implementation_station_detail` | standard | complete |
| 2 | Karte: Auftrag, Abschluss, Zeiten | standard | complete |
| 3 | Karte: Verbrauch, Erwartung, Summenzeile, Doku | standard | complete |

Reihenfolge fest: Phase 2 braucht den Befehl aus Phase 1, Phase 3 baut auf der Karte aus Phase 2 auf.

## Entscheidungen (vom User getroffen)

- Langform des Auftrags = Auftrag und Phasenbeschreibung im Wortlaut plus der Startprompt (die erste Nachricht an die Session). Die Phasendatei des Plans wird nicht gelesen.
- Der volle Stationskommentar (`bericht`) wird künftig gespeichert und angezeigt. Alte, schon fertige Stationen haben ihn nicht.
- Kein „Auftrag bearbeiten“, keine weiteren Aktionen auf der Karte.

## Von mir gesetzt (bei der Freigabe kippbar)

- Die erste Nachricht wird beim Start gespeichert (Spalte), nicht aus dem Chatverlauf zurückgelesen. Grund: ein Wert, genau der gesendete Text, kein Parsen von Verlaufsereignissen.
- Bei noch nicht gestarteten Stationen zeigt der Reiter „Startprompt“ eine Vorschau mit den festen Teilen (Skill, Station, Umsetzung, Phase, Auftrag, Vorgänger). Git-Lage, Vault-Hinweise und Skript-Texte kommen erst beim Start dazu; die Vorschau sagt das in einem Satz.
- Bericht und Startprompt wandern nicht in `StationView`, sondern kommen über einen eigenen Befehl, nur beim Aufklappen. Grund: die Ansicht wird bei jeder Änderung an das Fenster gesendet, bis zu 20.000 Zeichen je Station würden sie aufblähen.
- Verbrauch kommt aus dem vorhandenen Befehl `consumption_implementation`. Keine Token-Summen (gibt es im Modell nicht); gezeigt werden Dollar, Aufrufe, Kontext-Spitze und Verdichtungen.
- „Faktor × Median“ = `1 + vsStage` (das Backend liefert `usd / median − 1`).
- Die Zeile „Vorgänger“ und „Hängt ab von“ aus dem Entwurf entfällt, soweit der Zustandstext der Karte den Grund schon nennt (Prüfung in Phase 2).
- Die „Spanne“ der Erwartung aus dem Entwurf entfällt: im Modell gibt es nur den Median.
- Neue ADR: Nummer 096 (nächste freie; `docs/planning/` reserviert keine).

## Finale Abnahmekriterien

1. Jede Karte einer Station zeigt den Block „Auftrag“: höchstens drei Zeilen Kurzfassung aus Phasenbeschreibung und Auftrag, darunter „Ganzen Auftrag und Startprompt lesen“ mit den Reitern „Auftrag“ (voller Wortlaut) und „Startprompt“.
2. Bei einer gestarteten Station zeigt „Startprompt“ exakt die an die Session gesendete erste Nachricht; bei einer noch nicht gestarteten die Vorschau samt Hinweissatz.
3. Eine fertige Station zeigt „Abschluss“: Ergebniszeile, darunter bei vorhandenem Bericht „Ganzen Bericht lesen“; bei Stationen ohne gespeicherten Bericht entfällt der Aufklapper.
4. Start- und Endzeit stehen in der Statuszeile (fertig: „Di 14:41 bis 15:36 · 55 min“, laufend: „seit 12 min · gestartet 16:02“).
5. Jede Station mit Verbrauchsdaten zeigt eine einzeilige „Verbrauch“-Zeile (Dollar, Mini-Balken mit Median-Strich, Faktor, Aufrufe, Kontext-Spitze, Verdichtungen); der Faktor ist amber, wenn `vsStageHigh` gilt. Offene Stationen zeigen „Erwartung ≈ $ X“, falls ein Median der Stufe vorliegt, sonst nichts.
6. Die Kartei-Leiste zeigt die Summe der Umsetzung (Dollar, Aufrufe, Opus-Anteil).
7. Jede neue Anzeige mit Zahlen oder Kürzeln hat einen Tooltip, der sie in einem Satz erklärt (Faktor × Median, Kontext-Spitze, Verdichtung, Erwartung, Startprompt-Vorschau).
8. Die Prüfkette (`scripts/check.ps1`) ist grün; Code-Map, Glossar und ADR 096 sind nachgezogen.

## Konfidenz und Wackelstellen

Fehlerklassen (Vault): die Einträge zu Rust, React und SQLite waren unter den erwarteten Pfaden nicht auffindbar und sind nicht gelesen; keine Fehlerklasse ist eingeplant.

- 🟡 Wie teuer ist `consumption_implementation`? Es parst Transkripte. Check in Phase 3 (Messung, Schwelle und Folge stehen dort), bis dahin kein Zeitgeber im Plan fest.
- 🟡 Ob der Median je Stufe für alle Stationen derselben Stufe gleich ist (Voraussetzung für „Erwartung“ aus der Nachbarstation). Check in Phase 3: `receipt_for_session` und das Feld `comparison` in `src-tauri/src/consumption/` lesen.
- 🟡 `state == "done"` heißt in der Auswertung „Transkript vorhanden“, nicht „Station fertig“ (`consumption/implementation.rs`, `station_line`). Für laufende Stationen liefert die Auswertung also Werte; ob das Transkript einer laufenden Session vollständig lesbar ist, zeigt der Messlauf in Phase 3.

Von der Annahme zum Beleg: Die Migration gilt als „Länge von `MIGRATIONS` + 1“ (zuletzt 31 Einträge, Stand vor dem Pull; Phase 1 liest die Länge erneut).

## Summary

Die große Stationskarte zeigt jetzt Auftrag (Kurzfassung, aufklappbar mit vollem Wortlaut und Startprompt), Abschluss (Ergebniszeile, aufklappbar mit dem vollen Bericht), Start- und Endzeit und eine einzeilige Verbrauchsanzeige mit Median-Vergleich. Offene Stationen zeigen die Erwartung aus dem Median der Stufe, die Kartei-Leiste die Summe der Umsetzung. Erste Nachricht und Bericht werden seit Migration 033 gespeichert und über den Befehl `implementation_station_detail` nur beim Aufklappen geladen (ADR 096). Der Verbrauch kommt aus `consumption_implementation`; gemessen 241 ms für die größte Umsetzung (14 Stationen), deshalb lädt die Karte bei Fokuswechsel, bei Zustandswechsel der fokussierten Station und alle 60 Sekunden, solange sie läuft. Prüfkette grün, nicht in der laufenden App angesehen.

## Files touched

- Backend: `src-tauri/src/db/migrations/033_station_detail.sql`, `db/migrations.rs`, `db/implementations.rs`, `implementation/{mod,model,start}.rs`, `commands/implementation.rs`, `sessions/registry/implementation.rs`, `lib.rs`, `examples/{gen-bindings,implementation-probe}.rs`
- Frontend: `src/features/implementation/{StationCard,StationOrder,StationReport,StationCost,CardStack,ImplementationView}.tsx` mit CSS, `useStationDetail.ts`, `useCardConsumption.ts`, `consumptionText.ts`, `implementationTexts.ts`, `src/lib/implementation.ts`, `src/lib/bindings/StationDetail.ts`
- Doku: `docs/code-map.md`, `docs/glossary.md`, ADR 096, `STATE.md`

## Commits

- `e730a2e` feat(implementation): Startprompt und Bericht einer Station speichern
- `ea5ee44` feat(implementation): Auftrag, Abschluss und Zeiten auf der Stationskarte
- `2554276` feat(implementation): Verbrauch, Erwartung und Summenzeile auf der Stationskarte
- Release `v0.94.0` (Versionsanhebung und Tag)

## Deviations from plan

- Der Median der Stufe ist nicht für alle Stationen derselben Stufe gleich (Vergleichsgruppe nach Stufe, Modellfamilie und Zeitfenster). Die Erwartung nimmt deshalb den Median der Station mit der niedrigsten Sitzungsnummer derselben Stufe, die einen hat (Rückfallregel des Plans).
- Die Karte bekommt `expected` (Median und Läufe) statt `expectedMedianUsd`, weil der Satz „n Läufe“ beides braucht.
- Die „Spanne“ der Erwartung und die Grund-Anzeige bei wartenden Stationen (Vorgänger, Hängt ab von) sind nicht gebaut; der Zustandstext der Karte nennt den Grund.

## Follow-ups

- 🟡 Nicht in der laufenden App angesehen: Optik der Karte gegen `artifacts/phasenkarte-entwurf.html`, Aufklappen von Auftrag und Bericht, Summenzeile.
- 🟡 Die Erwartung kann daneben liegen, wenn die Vergleichsgruppe der Nachbarstation eine andere Modellfamilie hat.
- 🟡 `state == "done"` heißt „Transkript vorhanden“; der Verbrauch einer laufenden Station ist ein Zwischenstand.
- Ältere fertige Stationen haben weder Startprompt noch Bericht (die Spalten gibt es erst ab Migration 033); die Karte lässt die Aufklapper dann weg.
