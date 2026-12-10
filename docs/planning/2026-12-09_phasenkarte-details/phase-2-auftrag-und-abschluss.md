# Phase 2: Karte mit Auftrag, Abschluss und Zeiten

Rating: standard. Nur Oberfläche; verbindliche Optik ist `artifacts/phasenkarte-entwurf.html` (Pixel-Referenz für Aufbau, Abstände und Reihenfolge; Farben kommen aus den Tokens der App, nicht aus dem Entwurf).

## Kontext (vor dem Start lesen)

- `docs/conventions/react.md`, `docs/conventions/typescript.md`, `docs/conventions/tailwind.md` (BEM-CSS pro Komponente, Tokens aus `src/styles/theme.css`)
- `src/features/implementation/StationCard.tsx` und `StationCard.css` (die Karte; Bezug für alles Neue)
- `src/features/implementation/CardStack.tsx` (reicht Props an `StationCard`)
- `src/features/implementation/implementationTexts.ts` (alle Texte der Karte; neue Texte kommen hierher), `stationState.ts`, `implementationOrder.ts` (`blockingStation`)
- `src/lib/implementation.ts` (Tauri-Aufruf-Wrapper) und `src/lib/bindings/StationDetail.ts` (aus Phase 1)
- `src/components/Markdown.tsx` (vorhandene Markdown-Darstellung; Props dort lesen)
- Muster eines Laden-Hooks: `src/features/consumption/useImplementationConsumption.ts`

## Abnahmekriterien

1. **Auftrag** (jede Karte): Block mit Überschrift „Auftrag“; Text = Phasenbeschreibung und Auftrag der Station, nur nichtleere Teile, durch Leerzeile getrennt, auf höchstens drei Zeilen gekürzt (`line-clamp: 3`). Sind beide leer, entfällt der Kurztext, der Aufklapper bleibt.
2. Unter dem Kurztext eine Metazeile: „Skill“ (nur wenn `station.skill` gesetzt, Schrift Mono), „Welle“ (nur wenn `phase.wave` nicht `null`). Fehlt beides, entfällt die Zeile.
3. Aufklapper „Ganzen Auftrag und Startprompt lesen“ (`<details>`), rechts die Zeichenzahl des Startprompts. Zwei Reiter: „Auftrag“ (Beschreibung und Auftrag im vollen Wortlaut, mit `Markdown`) und „Startprompt“ (Text in Mono, `white-space: pre-wrap`). Der Befehl `implementation_station_detail` wird erst beim ersten Aufklappen aufgerufen; während des Ladens steht „lädt …“, bei Fehler der Fehlertext (`commandErrorText`). Ist `promptIsPreview` wahr, steht über dem Text: „Vorschau: Git-Lage, Vault-Hinweise und Skript-Texte kommen beim Start dazu.“
4. **Abschluss** (nur Zustand `done`): Block „Abschluss“ mit der Ergebniszeile (`station.result`) als normaler Text über die ganze Kartenbreite, ohne farbige Fläche. Darunter, nur wenn `StationDetail.bericht` nicht leer ist, der Aufklapper „Ganzen Bericht lesen“ (Inhalt mit `Markdown`, maximal 340 px hoch, scrollbar). Der Bericht wird beim ersten Aufklappen geladen; ob einer existiert, ist vorher nicht bekannt, deshalb zeigt der Aufklapper beim Laden „lädt …“, und verschwindet, wenn sich zeigt, dass keiner vorliegt.
5. **Zeiten:** Statuszeile (`stateText`): laufend „seit 12 min · gestartet 16:02“; fertig „Di 14:41 bis 15:36 · 55 min“ (Wochentag kurz, Uhrzeit 24 h, deutsch, über `Intl.DateTimeFormat('de-DE')`; Dauer wie bisher aus `runningMs`). Wartende und offene Stationen unverändert.
6. Tooltip (`title`) am Aufklapper „Startprompt“: „Die erste Nachricht, die der Agent beim Start bekommt.“
7. Grenzfälle: Station ohne Session und ohne Auftrag zeigt trotzdem die Vorschau im Aufklapper; mehrere Aufklapper (Auftrag, Bericht) lassen sich unabhängig öffnen; ein Wechsel der Karte im Fokus setzt die Aufklapper zurück (Schlüssel `station.id`).
8. Die Prüfkette ist grün; die Karte bricht bei 400 px Breite nicht aus.

## Checkliste

- [x] `src/lib/implementation.ts`: `loadStationDetail(implementationId, stationId): Promise<StationDetail>` (nach dem Muster der Nachbarn, `invoke('implementation_station_detail', { implementationId, stationId })`)
- [x] `useStationDetail.ts` (neu, `src/features/implementation/`): `useStationDetail(implementationId, stationId, enabled)` lädt nur bei `enabled`, hält Ergebnis, Fehler und Ladezustand, setzt sich bei neuem `stationId` zurück
- [x] `StationOrder.tsx` + `StationOrder.css` (neu): Block „Auftrag“ (Kurztext, Metazeile, Aufklapper mit Reitern); BEM-Klassen `station-order__*`; Reiter als `role="tablist"`, Tastatur erreichbar
- [x] `StationReport.tsx` + `StationReport.css` (neu): Block „Abschluss“
- [x] Texte in `implementationTexts.ts` ergänzen (alle Beschriftungen, Hinweissatz der Vorschau, Tooltips); neue Hilfsfunktion `timeSpanText(station, now)` für die Zeiten
- [x] `StationCard.tsx`: Props um `implementationId: string` erweitern; `StationOrder` hinter der Statuszeile, `StationReport` an Stelle des bisherigen `renderResult()`; `CardStack.tsx` reicht `implementation.id` durch
- [x] Prüfen: nennt `stateText`/`blockedText` bei wartenden Stationen den Grund (z. B. „wartet auf Phase 3“)? Wenn nicht, `blockedText(blockingStation(...))` als Satz in die Statuszeile
- [x] `scripts/check.ps1` grün, Commit

## Report-Back

- Umgesetzt wie geplant; Prüfkette (`scripts/check.ps1`) grün, nicht in der laufenden App angesehen (400-px-Breite nur am CSS geprüft: Zeilen umbrechen, Texte brechen mit `overflow-wrap`).
- Statuszeile: laufend „läuft seit 12 min · gestartet 16:02“, fertig „fertig · Di 14:41 bis 15:36 · 55 min“ (das Zustandswort bleibt vorn, weil die Karte keinen Zustands-Chip hat; endet die Station an einem anderen Tag, steht dort auch der Wochentag; fehlen Zeiten, gilt der alte Text).
- Prüfung „Grund bei wartenden Stationen“: `stateText` sagt bei `pending`/`ready` nur „wartet auf Start“, nennt keinen Grund. `blockedText` aus `implementationTexts.ts` gehört zum Abbrechen und passt nicht; einen Grund („wartet auf Phase 3“) ließe sich wegen der Wellen (parallele Phasen) nur im Core sauber bestimmen. Nicht eingebaut; gehört in Phase 3 oder einen eigenen Plan, falls gewünscht.
- Startprompt und Bericht werden je Block getrennt geladen (zwei gleiche Aufrufe, wenn beide offen sind); der Hook lädt neu, wenn die Station eine Session bekommt (Vorschau → gesendete Nachricht) bzw. fertig gemeldet wird.
