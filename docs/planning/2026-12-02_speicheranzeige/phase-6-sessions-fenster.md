# Phase 6 — Sessions-Fenster

Rating: standard. **Start erst nach Phase 3.** Ergebnis: Schalter „Session-Übersicht“; dritte Kachel mit der Zahl laufender Agenten; ihr Fenster zeigt Kennzahlen, Prognose bis zum Reset mit Balken nach Vorhaben, Sortierung und Vorhaben-Karten mit aktiven Sessions als Karten und heute beendeten als gedämpfte Zeilen.

## Kontext (vorher lesen)

- Entwurf `artifacts/entwurf/entwurf-speicheranzeige.html` mit `?sess=1&spop=1`, `&tempo=hot`, `&sort=mb|usd|rate|ctx`, `&open=Kassenmodul` (Karte aufgeklappt), `&scroll=<px>`, hell und dunkel. Verbindlich: `renderSessionsPopover`, `forecastHtml`, `projectStats`, `renderProjectCard`, `renderCard`, `renderInactiveRow`, `ring`, `miniStick`, `effortDots`, CSS `.popover--wide`, `.kpis`, `.forecast*`, `.seg`, `.cards`, `.card*`, `.nested*`, `.irows`, `.irow`, `.metric*`, `.ring-*`, `.pie-fill*`, `.dot--ended`, `.foot__ended`, `.cache--*`.
- Vault-Bauteile `~/.claude/sync/_vault/design/bauteile/daten.md`: „Objekt-Karte mit Messwerten“ (Gruppenkarte mit Linie links und Ecken nur rechts, `dl.metrics` mit Bild links über Wert und Bezeichnung, verschachtelte Kinder, beendete als gedämpfte Zeilen) und „Gestapelter Balken“ (mit Hochrechnung und Grenze).
- Phase 3: `loadSessionOverview` (`SessionOverview`); Phase 4/5: `SidebarTiles`, `RamStick` (Mini-Fassung), `groupColor.ts`, `MemoryProcessRow` (Rückfrage-Muster), `retireAgent`, Einstellungen `sessionOverview`.
- Session-Daten aus dem Store `src/stores/sessions.ts` (`SessionSummary`: Name, Vorhaben, Zustand, `contextUsed`/`contextWindow`, `promptCache`, `model`, `effort`, `runningMs`), Anzeigenamen der Modelle wie im Modellmenü (`src/components/ModelMenu.tsx`), Denkstufe als `src/components/EffortDots.tsx`, Speicher je Session aus `memory_details` (Phase 1), solange das Fenster offen ist.
- Vault-Fehlerklasse React wie in Phase 4.

## AK dieser Phase (Struktur nach Entwurf)

1. Einstellungen → App → „Speicher“: Zeile „Session-Übersicht“ unter „Speicheranzeige“ mit `Switch`, Text („An: Session-Zahl in der Seitenleiste“ / „Aus: keine Session-Zahl in der Seitenleiste“) und Info-Knopf mit dem Tooltip aus dem Entwurf; Eintrag im `settingsCatalog`.
2. Kachel 3 in `SidebarTiles` bei `sessionOverview`: Roboter-Symbol und Zahl der Sessions mit laufendem Agenten; Tooltip „n Sessions mit laufendem Agenten — Klick für Übersicht“. Hat die Prognose `kind = critical`, trägt die Kontingent-Kachel zusätzlich das rote Zustandssymbol mit Tooltip „Prognose: Limit um HH:MM, vor dem Reset“.
3. Fenster (breite Fassung, angedockt an Kachel 3), lädt beim Öffnen und alle 15 s; Kopf „Sessions“. Kennzahlen-Leiste: „Laufen“ (n · m antworten), „Kosten heute“ (Summe aller Vorhaben samt beendeten), „Tempo gerade“ (Summe $/min).
4. Prognose-Block in Stufenfarbe: Kopfzeile mit Symbol, „Reicht bis zum Reset“ / „Wird knapp“ / „Läuft vor dem Reset ins Limit“ und rechts „Tempo x %/min“; gestapelter Balken bis 100 % mit Abschnitten je Vorhaben (Summe der `quotaShare`, Gruppenfarbe), Abschnitt „Andere Geräte und claude.ai“ (`foreignShare`, `--color-group-other`), schraffierte Hochrechnung bis zum Reset, Strich am Limit; Skala „jetzt n %“ … „Limit“; Legende mit Werten; Satz darunter („Bei diesem Tempo ist das Limit um **HH:MM** erreicht, **n Min** vor dem Reset.“ bzw. „… stehen am Reset um HH:MM etwa **n %** auf der Uhr.“). Ohne Tempo entfallen Hochrechnung und Satz. Klick auf Abschnitt oder Legende hebt das Vorhaben hervor (Balken und zugehörige Karte), zweiter Klick löst.
5. Sortierung als Segment-Schalter „RAM · Kosten · Tempo · Kontext“, Vorgabe „Kosten“. Waisen-Karte immer zuerst, dann Vorhaben-Karten nach dem gewählten Wert absteigend.
6. Vorhaben-Karte (Linie links in Gruppenfarbe, Ecken nur rechts gerundet): Kopf mit Farbpunkt, Name, „n aktiv · m beendet · k antwortet“; vier Messwerte: RAM (Mini-Riegel, nur aktive), Kontext max. (Ring, gelb ab 60, rot ab 80), Kosten (Münze, Summe aller Sessions des Tages, darunter „+x $/min“ wenn > 0), Kontingent (Ring, Anteil am aktuellen Stand); Fuß mit Zustandspunkten der aktiven Sessions, „+ m beendet“ und Knopf „N Sessions zeigen“ / „Weniger“.
7. Aufgeklappt, eingerückt mit Linie in Gruppenfarbe: Abschnitt „Aktiv“ (Anzahl) mit Session-Karten, Abschnitt „Beendet heute“ (Anzahl · $ · %) mit gedämpften Zeilen. Beide Abschnitte nach dem gewählten Sortierwert absteigend, Gleichstand nach Kosten. Von den beendeten fünf sichtbar, darunter „n weitere beendete zeigen“ / „Weniger“. Ausgelegt auf 50 Sessions je Vorhaben: Karten und Zeilen ohne Layoutsprung, das Fenster scrollt in sich.
8. Session-Karte: Kopf mit Zustandspunkt, Name, „Vorhaben · antwortet / wartet auf dich / ruht n Min“, Ausschalt-Knopf (gleiche Rückfrage-Regel wie Phase 5); Messwerte RAM, Kontext, Kosten (+$/min), Kontingent; Fuß mit Zwischenspeicher (Flamme „warm · n Min“ bzw. Schneeflocke „kalt“ mit Tooltip), Modell-Kurzname mit Denkstufen-Punkten (Tooltip voller Name), Laufzeit. Codex- und lokale Sessions zeigen „—“ bei Kosten und Kontingent. Nach dem Beenden wandert die Session in „Beendet heute“ („beendet gerade eben“).
9. Beendete Zeile: grauer Ring-Punkt, Name, „beendet HH:MM · Modell“, Kosten, Kontingent-Anteil mit kleinem grauen Ring; Tooltip mit Modell und Laufzeit.
10. Fuß: „Kosten = API-Gegenwert · Anteil = Näherung“ und „Stand HH:MM“. Hell und dunkel, 860 / 1366 / voll.

## Checkliste

- [ ] `SettingsView.tsx`, `settingsCatalog.ts` (AK 1).
- [ ] `src/features/sessions-overview/SessionsPopover.tsx/.css`, `QuotaForecastBar.tsx`, `ProjectCard.tsx`, `SessionCard.tsx`, `EndedRow.tsx`, `MetricRing.tsx`, `useSessionOverview.ts` (Laden, Takt, Verknüpfen mit Session-Store und Speicher; Gruppieren und Sortieren beim Rendern), `overviewTexts.ts`.
- [ ] `SidebarTiles.tsx`: Kachel 3 und Prognose-Symbol an der Kontingent-Kachel.
- [ ] `docs/code-map.md` Zeile „Speicher“ um `src/features/sessions-overview/`.
- [ ] `powershell -File scripts/check.ps1` ohne Fehler.
