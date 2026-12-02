# Phase 5 — Speicher-Fenster

Status: complete. Rating: standard. Ergebnis: Klick auf den RAM-Riegel öffnet das Speicher-Fenster mit Summe, Balken „Wer belegt“ und „Wo es liegt“, Sessions-Liste mit Beenden, Waisen, fremden Programmen und Fuß.

## Kontext (vorher lesen)

- Entwurf `artifacts/entwurf/entwurf-speicheranzeige.html` mit `?pop=1`, `?pop=1&state=critical`, `?pop=1&confirm=23656`, `?pop=1&memhot=Kassenmodul&scroll=400`, je hell und `theme=dark`. Verbindlich: `renderPopover`, `ownersHtml`, `renderProc`, CSS `.popover`, `.mem*`, `.owners*`, `.forecast__bar`/`__seg` (gemeinsamer gestapelter Balken), `.legend`, `.proc*`, `.proc__confirm`, Tokens `--own-app`, `--own-rest`, `--p1` … `--p9`.
- Vault-Bauteile `~/.claude/sync/_vault/design/bauteile/daten.md`: „Gestapelter Balken“ (Hervorheben per Klick, Dämpfen der übrigen auf 35 %) und „Zebra-Liste mit Gruppenlinie“ (Linie links, Ecken nur rechts gerundet, 3 px Abstand, Zeilen ≥ 42 px, jede zweite Zeile 4 % getönt).
- Do/Don't des Benutzers: Farblinie nie auf einer gerundeten Seite; dichte Listen mit Abstand und Zebra.
- Bestand: `src/components/Popover.tsx/.css` (Andocken, Schließen per Esc und Klick außerhalb), `src/features/usage/UsagePopover.tsx/.css` (Kopf, Fuß, Muster), `src/components/SeverityIcon.tsx`, `src/components/StatusIcon.tsx` (Zustandspunkte der Sessions).
- Phase 1/2: `loadMemoryDetails`, `retireAgent` (`session_retire_agent`), `killOrphan` (`memory_kill_orphan`); Phase 4: `SidebarTiles`, `useMemory`, `src/stores/memory.ts`.
- Vault-Fehlerklasse React wie in Phase 4.

## AK dieser Phase (Struktur nach Entwurf)

1. Fenster an der Speicher-Kachel angedockt, Breite wie `.popover` im Entwurf; lädt beim Öffnen `memory_details` und alle 5 s neu, solange offen; Esc und Klick außerhalb schließen. „Details“ in der Warnleiste öffnet es ebenfalls.
2. Kopf: „Speicher“ (Titel) und rechts Zustandssymbol plus „x GB von y GB · n %“ in Stufenfarbe.
3. „Wer belegt“ (Untertitel mit „Agenten x · n % der Zusage“): gestapelter Balken im Maßstab der Grenze, Abschnitte in dieser Reihenfolge: je Vorhaben (Summe seiner Session-Bäume, absteigend, Gruppenfarbe), Waisen (orange gestreift, `--color-status-waiting`), Verwalter-Fenster (`--own-app`), andere Programme (größte 5 zusammen, `--p7`), „Windows und weitere Programme“ (`rest_bytes`, `--own-rest`). Skala „0“ … „Grenze y GB“. Legende mit Farbfeld als `<i>`. Tooltip je Abschnitt „Name: Wert“. Klick auf einen Vorhaben- oder Waisen-Abschnitt bzw. dessen Legende hebt ihn hervor (übrige Abschnitte und Listenzeilen auf 35 %), klappt die Session-Liste ganz auf und scrollt zur ersten Zeile; zweiter Klick löst.
4. **Gruppenfarbe eines Vorhabens:** neue Tokens `--color-group-1` … `--color-group-8` in `src/styles/theme.css` (hell/dunkel = Werte `--p1`–`--p6`, `--p8`, `--p9` aus dem Entwurf) plus `--color-group-other`, `--color-memory-app`, `--color-memory-rest`. Zuordnung in `src/lib/groupColor.ts`: Index = einfacher Hash der Vorhaben-ID mod 8 — stabil, solange das Vorhaben existiert. Dieselbe Funktion nutzt Phase 6.
5. „Wo es liegt“: Balken RAM / ausgelagert / nur zugesagt im selben Maßstab, Legende mit Werten, „von x GB“ beim RAM, Info-Knopf beim Zugesagten mit dem Text aus dem Entwurf; bei `swap_measured = false` zeigt die Zeile „nicht messbar“.
6. „Sessions“ (Untertitel „n · Summe“): Zebra-Liste, Zeile = Zustandspunkt (Waise: Warn-Symbol) · Name und Zusatz (Vorhaben · antwortet / wartet auf dich / ruht n Min · Hintergrund-Aufgabe · +n Hilfsprozesse; Waise: „läuft seit HH:MM · ohne Verwalter“ in Warnfarbe) · Speicher rechtsbündig · Ausschalt-Symbol. Linie links in Gruppenfarbe, Ecken nur rechts gerundet, `min-height: 42px`, 3 px Abstand, jede zweite Zeile 4 % getönt; Überfahren und Hervorhebung überstimmen das Zebra. Nach Speicher absteigend, acht sichtbar, „n weitere anzeigen“ / „Weniger anzeigen“.
7. Beenden: Tooltip „Agent beenden — die Session bleibt und läuft bei der nächsten Nachricht wieder an“ bzw. bei Waisen „Prozess samt Hilfsprozessen beenden“; `aria-label` „<Name> beenden“. Läuft eine Antwort oder Hintergrund-Aufgabe, erscheint in der Zeile die Rückfrage („Antwort läuft und bricht ab.“ bzw. „Hintergrund-Aufgabe endet mit.“, Knöpfe „Agent beenden“ destruktiv und „Abbrechen“ leise); sonst wirkt der Klick sofort. Danach steht an der Stelle „<Name>: Agent beendet, Session bleibt · x frei“ bzw. „Waise beendet · x frei“ bis zum nächsten Neuladen. Fehlersatz aus dem Core erscheint rot in der Zeile.
8. „Andere Programme“ (Untertitel „größte 5“): Zeilen ohne Linie und ohne Knopf: Name, Zusatz („n Prozesse“), Speicher; das Verwalter-Fenster steht nur im Balken, nicht hier.
9. Fuß: „Ruhende Agenten enden nach 30 Min.“ bzw. ab Gelb „Speicher knapp: ruhende Agenten enden schon nach 15 Min.“ (Minuten aus `idle_minutes`), rechts „Stand HH:MM“.
10. Hell und dunkel, 860 / 1366 / voll; Fokus wandert beim Öffnen in das Fenster und beim Schließen zurück zur Kachel.

## Checkliste

- [x] `src/styles/theme.css`: Gruppen- und Speicher-Tokens (AK 4); `src/lib/groupColor.ts`.
- [x] `src/features/memory/MemoryPopover.tsx/.css` (Rahmen, Kopf, Fuß), `MemoryOwnersBar.tsx` (Wer belegt, Hervorheben), `MemoryPlacementBar.tsx` (Wo es liegt), `MemoryProcessRow.tsx` (Zeile, Rückfrage, Ergebniszeile), `memoryTexts.ts` (alle Texte), `formatBytes.ts` (MB unter 1 000, sonst GB mit einer Nachkommastelle, deutsches Komma).
- [x] `SidebarTiles.tsx`: Speicher-Kachel öffnet das Fenster (`aria-expanded`); `MemoryAlertBar` „Details“ öffnet es über `src/stores/memory.ts`.
- [x] `docs/glossary.md`: „Speicherzusage“.
- [x] `powershell -File scripts/check.ps1` ohne Fehler.
