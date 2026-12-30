# Phase 4 — Modellsuche, Einstellungen, Cloud-Reiter

Komplexität: standard

## Kontext

Verbindlich ist der Entwurf `artifacts/entwurf.html` (Bildschirme `?schirm=chat&offen=models`, `?schirm=catalog`, `?schirm=settings`; Zustände `?variante=laedt|fehler`). Aufbau, Reihenfolge, Beschriftungen und Maße kommen von dort; Farben und Abstände aus den Tokens der App. `artifacts/template.html` enthält CSS und Filterlogik im Klartext.

Lesen: `src/components/{ModelPicker,ModelPickerCloudPanel,ModelPickerTabs}.tsx` samt CSS, `src/features/settings/{ModelProvidersRow,ModelCatalogDialog,ModelProviderDialog}.tsx` samt CSS, `src/features/sessions/{useModelProviders,useProviderCatalog}.ts`, `src/features/settings/settingsCatalog.ts`, `docs/conventions/{react,tailwind,typescript}.md`.

Der heutige `ModelCatalogDialog` zeigt die Preistabelle, Fehlerzustände des Katalogs, eine Erklärung zu den Preisen und prüft bei Venice den Schlüssel. Nichts davon geht verloren: Preise und Fehlerzustände wandern in den neuen Dialog, die Schlüsselprüfung an die Anbieter-Karte.

## Abnahmekriterien

1. Dialog „Modell wählen“: Kopf mit Anbieter, Host, Stand und „Preise in USD je Million Token“, Neu laden, Schließen; Suche über Name, Kennung und Beschreibung (mehrere Wörter, alle müssen passen); Sortierung „Neueste zuerst“ (Vorgabe), „Günstigste zuerst“, „Größter Kontext“, „Name A–Z“; Filter „Privat (ohne Speicherung)“, „Bilder“, „Für Code“, „Denkaufwand wählbar“, „Unzensiert“, „ab 200 k Kontext“; „Zurücksetzen“; Zähler „x von y“; links die Anbieterfamilien (unter 900 px als Auswahlfeld); unter 600 px als Blatt von unten.
2. Zeilen mit Name, Marken (Standard, Bilder, Code, Privat, Unzensiert, Beta, Offline, „ohne Werkzeuge – für Agenten ungeeignet“), Kennung, Kontext, Preis Eingabe/Ausgabe und Knopf; Offline und ohne Werkzeuge nicht wählbar; Klick auf den Namen klappt Beschreibung, maximale Ausgabe, Cache-Preise, Stufen und Erklärung zur Privatsphäre auf; 40 Zeilen, dann „Weitere N zeigen“; Zustände Laden, Fehler (mit erneutem Versuch) und leer.
3. Cloud-Reiter: Anbieterwahl (bei mehr als einem), Zeile „Standard für <Anbieter>“, „Zuletzt benutzt“ (höchstens 3), Knopf „Alle N Modelle durchsuchen …“. Ein Klick auf eine Zeile wählt sofort; „Cloud-Modell übernehmen“ gibt es nicht mehr.
4. Ein Klick auf den Reiter „Cloud“ wählt das Standardmodell des angezeigten Anbieters, wenn die laufende Wahl kein Cloud-Modell ist, der Reiter nicht gesperrt ist und das Modell wählbar ist. Das Menü bleibt dabei offen. Ohne Standardmodell steht dort „Noch kein Standardmodell. Lege eins in den Einstellungen fest.“.
5. Modell-Chip: „Autark · <Modellname> · <Stufe>“, ohne Katalog die Kennung.
6. Anbieter-Karte in den Einstellungen wie im Entwurf: Name, Adresse, „Schlüssel gespeichert · N Modelle · Stand“, Bearbeiten, Schlüssel prüfen (nur Venice), Schlüssel ersetzen, Löschen, Zeile „Standardmodell“ mit Knopf, der den Dialog im Modus „Als Standard“ öffnet, Hinweis „Ist vorgewählt, sobald du „Cloud“ anklickst.“. „Modellkatalog“ gibt es nicht mehr. Ein Standardmodell, das im Katalog fehlt, steht dort als „Nicht mehr im Katalog: <Kennung>“.
7. Tastatur: Dialog schließt mit Esc, Fokus kehrt zurück, Filter sind als gedrückt/nicht gedrückt ausgezeichnet, Zeilenknöpfe tragen den Modellnamen im zugänglichen Namen.

## Checkliste

- [ ] `src/lib/modelCatalog.ts`: reine Funktionen für Suche, Sortierung (Günstigste: Eingabe- plus Ausgabepreis, ohne Preis ans Ende), Filter und Familien (Präfix der Kennung nach Abzug von `e2ee-`, Liste wie im Entwurf, Rest „Weitere“).
- [ ] `src/components/ModelCatalogDialog.tsx` + `.css` (BEM): Props `providerId`, `purpose: 'session' | 'settings'`, `selectedModelId`, `onChoose(model)`, `onClose`; baut auf `useProviderCatalog` auf, Neu laden mit `refresh: true`. Unter 300 Zeilen je Datei halten, Zeile und Filterleiste als eigene Komponenten.
- [ ] `ModelPickerCloudPanel.tsx` neu aufbauen (AK 3); `ModelPicker.tsx` um `onPreselect(choice, effort)` ergänzen, das ohne Schließen anwendet, und in `Composer`, `NewSession`, `StationModelChip` verdrahten (AK 4). Der Dialog liegt über dem Menü; das Menü darf ihn nicht durch Klick außerhalb schließen.
- [ ] `choiceParts` in `agentChoice.ts` bekommt den Modellnamen (AK 5).
- [ ] `ModelProvidersRow.tsx`: AK 6, Schlüsselprüfung samt `KEY_STATUS`-Texten aus dem alten Dialog übernehmen.
- [ ] `src/features/settings/ModelCatalogDialog.tsx` und CSS löschen; `settingsCatalog.ts` anpassen (Suchbegriffe „Standardmodell“, „Modellsuche“).
- [ ] Zustand beim Wechsel des Anbieters über `key` zurücksetzen, kein `setState` direkt im Effekt-Rumpf.
- [ ] `scripts/check.ps1` grün, Code-Map, Glossar („Standardmodell“), Commit, `scripts/phase-done.ps1 … -Phase 4`.

## Report-Back
