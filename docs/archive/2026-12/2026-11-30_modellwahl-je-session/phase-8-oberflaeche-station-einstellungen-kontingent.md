# Phase 8 — Oberfläche: Station, Einstellungen, Kontingent

## Kontext

Lesen: [README.md](README.md), **Entwurf (verbindlich):** [artifacts/entwurf-modellwahl.html](artifacts/entwurf-modellwahl.html) — Ansichten „Station“, „Einstellungen“, „Kontingent“. `phase-7-oberflaeche-menue.md` (AK des `ModelPicker`, Texte je Ort). Code: `src/components/ModelPicker.tsx` (Phase 7), `src/features/implementation/StationModelChip.tsx` + `.css`, `StationCard.tsx`, `ImplementationView.tsx` (Handler `onPickPlan`/`onPickModel`/`onPickEffort`), `implementationTexts.ts` (`chipText`, `CHIP_*`), `stationState.ts` (`deviatesFromPlan`), `src/lib/implementation.ts` (`setStationPlan`, Phase 6); `src/features/settings/SettingsView.tsx` (Zeilen `operatingMode`, Lokales Modell, Standardmodell), `settingsCatalog.ts` (Einträge und Infotexte, Kategorie „Agent“ mit Zusammenfassung „Betriebsart · Modelle · Modus · Claude Code“), `OperatingModeSegment.tsx`, `LocalModelMenu.tsx`; `src/features/usage/UsageButton.tsx`, `UsagePopover.tsx` + `.css`, `useUsage.ts`, `usageTexts.ts`, `src/app/Sidebar.tsx` (Zeile ~110: Kontingent nur bei Claude/Codex).

Fehlerklassen geprüft (Vault: `frameworks/react`): keine einschlägig.

## Akzeptanzkriterien

- **Station:** Chip-Text „<Betriebsart> · <Modell> · <Denkaufwand>“ (Denkaufwand nur Claude und Codex, klein geschrieben wie heute), vor dem Start mit „(Plan)“ und gestricheltem Rahmen; Klick öffnet `ModelPicker` `place="station"` mit den Denkaufwand-Punkten als `leading` (lokal statt der Punkte die Zeile „Denkaufwand — entfällt bei lokalen Modellen“). Vor dem Start schreibt eine Wahl über `setStationPlan`; gestartet wirkt sie auf die Session wie heute, die übrigen Reiter sind gesperrt. Fehlt die geplante Betriebsart: Chip gelb (Klasse `--warn`), Zustandszeile der Karte „Codex fehlt hier — Betriebsart am Chip ändern, dann starten.“ bzw. „LM Studio läuft nicht — …“, „Jetzt starten“ gesperrt. „Auf Plan zurücksetzen“ setzt auch Betriebsart und Modell der Betriebsart zurück; `deviatesFromPlan` vergleicht sie.
- **Einstellungen:** Kategorie „Agent“ ohne die Zeilen „Betriebsart“ und „Lokales Modell“; Zusammenfassung „Modelle · Modus · Claude Code“. „Standardmodell“ ist ein Auswahl-Knopf (volle Spaltenbreite, 32 px, `choiceLabel` + Pfeil) und öffnet `ModelPicker` `place="settings"` mit Fuß „Gilt für neue Vorhaben; weitere Sessions übernehmen den Stand der letzten.“; die Wahl speichert Betriebsart, Claude-Modell, Codex-Modell bzw. lokales Modell als Standard (bestehende `SettingsChange`-Varianten `OperatingMode`, `DefaultModel`, `DefaultCodexModel`, `LocalModel`). Infotext Standardmodell: „Mit dieser Betriebsart und diesem Modell startet die erste Session eines neuen Vorhabens; weitere Sessions übernehmen den Stand der letzten. In der Session vor dem Start über die Eingabeleiste änderbar.“ Infotext Codex-Konto: „Meldet Codex mit deinem ChatGPT-Konto an. Erst dann bietet der Verwalter Codex in der Modellwahl an.“
- **Kontingent:** Schnellansicht im Fuß der Seitenleiste immer mit dem Claude-Kontingent (5-Stunden-Fenster), Tooltip „Claude-Kontingent (5-Stunden-Fenster) — Klick zeigt Claude und Codex“. Geöffnet: Titel „Kontingent“, Abschnitt „Claude“ (fett, rechts „Abo: …“) mit den Fenstern wie heute, darunter — nur wenn `overview.codex` gesetzt — durch eine Linie getrennt Abschnitt „Codex“ mit eigenem Abo und Fenstern; ein Fehler steht im Abschnitt seines Anbieters („Codex-Kontingent nicht abrufbar: …“). Der Bereich „Was treibt den Verbrauch?“ bleibt im Claude-Abschnitt. „Aktualisieren“ ruft beide ab; Öffnen ruft beide ab (Codex nur wenn nutzbar), die Schnellansicht nur Claude.
- `OperatingModeSegment.tsx`/`.css` und, falls danach ohne Aufrufer, `LocalModelMenu.tsx`/`.css` sind gelöscht.
- `pnpm check` grün; Abgleich mit dem Entwurf bei 390, 860 und 1366 px hell und dunkel auf einer Prüfseite, Bildpfade im Report-Back.

## Checkliste

- [x] `StationModelChip.tsx`: Menü durch `ModelPicker` ersetzen; Props um Verfügbarkeit; Plan-Wahl ruft `onPickPlan({ operatingMode, model, codexModel, localModel, effort })`; `implementationTexts.ts` `chipText` auf `choiceLabel` umbauen; `stationState.ts` `deviatesFromPlan` erweitern; `StationCard.tsx` Zustandszeile und Sperre von „Jetzt starten“ bei fehlender Betriebsart; `ImplementationView.tsx` Handler auf `setStationPlan` mit Objekt-Parameter.
- [x] `SettingsView.tsx` + `settingsCatalog.ts`: Einträge `operatingMode` und Lokales Modell entfernen, Standardmodell nach AK, Infotexte nach AK; `OperatingModeSegment` und ggf. `LocalModelMenu` löschen (Suche nach Importen).
- [x] `UsagePopover.tsx` + `.css`: zwei Abschnitte nach AK (Klassen `usage-popover__provider`, `__provider-head`); `UsageButton.tsx`: immer Claude, Tooltip nach AK; `useUsage.ts`: Öffnen ruft beide ab; `Sidebar.tsx`: Bedingung „nur bei Claude und Codex“ entfernen.
- [x] Prüfseite, Bilder, Abgleich; Prüfseite danach entfernen.
- [x] `docs/code-map.md` Zeilen Umsetzung, Einstellungen, Kontingent; ADR 079 Abschnitt „Oberfläche“ mit Verweis auf den Entwurf.
- [x] `pnpm check` grün.

## Report-Back

Stand 02.12.2026.

**Belegt:** `pnpm check` grün (Exit 0 samt Build, `cargo fmt --check` und `clippy -D warnings`; einzige Meldung ist der Vite-Hinweis zur Chunk-Größe). Oberfläche auf einer Prüfseite (Vite) mit nachgestelltem Core in Chrome, inzwischen wieder entfernt, bei 390, 860 und 1366 px hell und dunkel für Station, Einstellungen und Kontingent sowie 14 Zustände (u. a. Betriebsart fehlt, gestartet mit gesperrten Reitern, lokal ohne Denkaufwand-Punkte, Codex-Kontingent mit Fehler). **Nicht in der laufenden App ausprobiert**, nicht gegen echtes Codex-Konto oder LM Studio; der `report_*`-Bericht war in den Einstellungen ausgeschaltet, deshalb steht die Sichtabnahme hier.

**Bilder:** `C:\Users\sasch\.verwalter\workspaces\6d389218\.scratchpad\714448aa-69c0-4e7d-87e7-0d674ab9f7f6\shots-phase8\` (`app-<Szenario>-<Breite>-<Thema>.png` gebaut, `entwurf-…` Vorlage, `zustand-…` für die Einzelzustände).

**Gebaut:**

- **Station:** `StationModelChip` zeigt „<Betriebsart> · <Modell> · <Denkaufwand>“, vor dem Start mit „(Plan)“ und gestricheltem Rahmen, und öffnet `ModelPicker` (`LiveModelPicker` vor dem Start, `SessionModelPicker` danach; gestartet sind die übrigen Reiter gesperrt). Der ganze Plan geht über `setStationPlan`; `stationState.ts` leitet Plan, Aufwand und fehlende Betriebsart ab. Fehlt die Betriebsart einer ungestarteten Station: gelber Chip und Kartenrand, ein Warnsatz statt der Zustandszeile, „Jetzt starten“ gesperrt. Die Betriebsart der Station ohne Plan erbt von der letzten Session; ohne Session gibt es keinen Chip.
- **Einstellungen:** „Betriebsart“ und „Lokales Modell“ entfallen, „Standardmodell“ ist ein Auswahlknopf mit `ModelPicker` (`DefaultModelRow`). Die Zeile „Nach Kontingent-Limit automatisch weiter“ und die übrigen früher nach Betriebsart ausgeblendeten Zeilen stehen jetzt immer da. Gelöscht: `OperatingModeSegment`, `LocalModelMenu` (+ CSS), `ModelMenu`, `CacheAwareModelMenu`.
- **Kontingent:** Seitenleiste zeigt immer das Claude-Kontingent; das Fenster hat einen Abschnitt je Anbieter (`UsageProviderSection`), Codex nur bei vorhandenem Kontingent, Fehler im Abschnitt seines Anbieters. `useUsage` ruft je Anbieter ab (`requestRefresh(provider)`); Codex nur bei offenem Fenster.
- **Nebenbefunde aus Phase 7 (auf Antwort des Benutzers mitgefixt):** `/`-Menü zeigt bei lokalen Sessions „Denkaufwand — entfällt bei lokalen Modellen“ (Text `EFFORT_LOCAL_NOTE`); Einstellungszeilen immer sichtbar; „Neues Vorhaben“ bei 390 px: die Knopfzeile im Abschnitt Repositories bricht um.
- **Schmale Fläche:** Unter 520 px Hauptfläche füllt das Chip-Menü die Karte (`@container main`, `.station-card` ist `position: relative`) statt links aus dem Fenster zu ragen; ein eigener Container auf der Karte hätte einen Stacking-Kontext erzeugt und spätere Karten über das Menü gelegt.

**Chesterton:** `LocalModelMenu` hatte den Knopf „Neu laden“ (das Menü lädt jetzt bei jedem Öffnen neu) und den Satz „Gilt ab der nächsten Nachricht jeder Session.“ (entfällt, die Wahl gilt je Session). Die entfernte Beschreibung nannte `VERWALTER_LMSTUDIO_URL`; sie steht weiter in `README.md`, `AGENTS.md`, ADR 016 und `lmstudio/mod.rs`.

**Abweichungen von Phasen-Datei und Entwurf**

- Kleine Karteieinträge (CardStack) haben im Bau keine Chips; der Entwurf zeigt sie an Karte 1 und 3.
- Die Denkaufwand-Zeile im Menü zeigt den Wert in Klammern am Titel statt rechts; Codex hat vier statt fünf Stufen (Folge von `codexEfforts`, richtig).
- Zustandstext der Station „wartet auf Start“ statt „Bereit — Vorgänger fertig.“.
- Kontingent bei 390 px: das Fenster ist 380 px breit und hat dort 0 statt 8 px Rand. In der echten App (Mindestbreite 900 px) tritt das nicht auf; nicht geändert. Die Farbschwelle der Balken (Rot bei 81 %) stammt aus den Mockdaten der Prüfseite.
- Einstellungen bei 860 px: der Wert des Auswahlknopfs („Claude · …“) wird abgeschnitten, weil `SettingRow` die Label-Spalte auf 230 px festlegt; ich habe nicht in `SettingRow` eingegriffen und dem Knopf einen Tooltip (`title`) mit dem vollen Wert gegeben.
- Die Prüfseite warnte vor „nicht nachgestellt“ für Befehle, die sie nicht brauchte; harmlos.

**Offen:** 🟡 Das `/`-Menü bietet bei Codex-Sessions weiter alle Denkaufwand-Stufen (Eingabeleiste und „Neues Vorhaben“ filtern per `codexEfforts`); als Eintrag für Phase 9 in `FINDINGS.md`. 🟡 Die Karte fragt die Verfügbarkeit beim Erscheinen mit `refresh` ab und danach bei jedem `availability://changed` (`useAgentAvailability`); ob der Core den späteren Wegfall von LM Studio oder Codex als Ereignis meldet, habe ich nicht geprüft. Meldet er ihn nicht, zeigt der gelbe Chip den Wegfall erst beim nächsten Erscheinen der Karte.
