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

- [ ] `StationModelChip.tsx`: Menü durch `ModelPicker` ersetzen; Props um Verfügbarkeit; Plan-Wahl ruft `onPickPlan({ operatingMode, model, codexModel, localModel, effort })`; `implementationTexts.ts` `chipText` auf `choiceLabel` umbauen; `stationState.ts` `deviatesFromPlan` erweitern; `StationCard.tsx` Zustandszeile und Sperre von „Jetzt starten“ bei fehlender Betriebsart; `ImplementationView.tsx` Handler auf `setStationPlan` mit Objekt-Parameter.
- [ ] `SettingsView.tsx` + `settingsCatalog.ts`: Einträge `operatingMode` und Lokales Modell entfernen, Standardmodell nach AK, Infotexte nach AK; `OperatingModeSegment` und ggf. `LocalModelMenu` löschen (Suche nach Importen).
- [ ] `UsagePopover.tsx` + `.css`: zwei Abschnitte nach AK (Klassen `usage-popover__provider`, `__provider-head`); `UsageButton.tsx`: immer Claude, Tooltip nach AK; `useUsage.ts`: Öffnen ruft beide ab; `Sidebar.tsx`: Bedingung „nur bei Claude und Codex“ entfernen.
- [ ] Prüfseite, Bilder, Abgleich; Prüfseite danach entfernen.
- [ ] `docs/code-map.md` Zeilen Umsetzung, Einstellungen, Kontingent; ADR 079 Abschnitt „Oberfläche“ mit Verweis auf den Entwurf.
- [ ] `pnpm check` grün.

## Report-Back
