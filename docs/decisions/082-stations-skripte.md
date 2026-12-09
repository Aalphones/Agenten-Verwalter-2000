# 082 — Projekteigene Stations-Skripte

**Status:** angenommen · **Datum:** 2026-12-02

## Kontext

Die Retro „MI Settings aufräumen“ zählte je Station rund sechs gleiche Aufrufe: Ticket, Kommentare, Wiki, Git-Stand, Abschluss, Kommentar. Der Verwalter soll projektunabhängig bleiben, das Projektwissen gehört ins Repository.

## Optionen

- Manifest mit Programm- und MCP-Schritten, vom Verwalter ausgeführt.
- Nur Programme aus dem Repo; MCP-Aufrufe bliebe beim Agenten.
- Manifest wie oben, aber erst nach Freigabe per Hash des Inhalts.

## Entscheidung

- `<Haupt-Checkout>/.verwalter/stationen.json` legt Schritte für `start`, `gate` und `abschluss` fest (`run` ohne Shell oder `mcp` über den MCP-Client des autarken Agenten). Format: [docs/stations-skripte.md](../stations-skripte.md).
- Ohne Freigabe: was im Repo liegt, läuft — wie `.mcp.json` und Repo-Hooks heute.
- Startet ein Schritt nicht, startet die Station trotzdem; die erste Nachricht nennt den Fehler. Ein unlesbares Manifest blockiert nie.
- Ein scheiternder Gate-Schritt lehnt jede Fertigmeldung ab, jedes Mal. Der Abschluss läuft nach dem Speichern; seine Fehler stehen in der Antwort, die Fertigmeldung bleibt gültig.
- Nur Stationen des Agenten lösen Hooks aus. `vars` an Umsetzung und Phase tragen den Ticketbezug, `bericht` an der Fertigmeldung den Kommentar für die Abschluss-Schritte (nicht gespeichert).
- Jeder Schritt schreibt eine Zeile ins Laufprotokoll (Migration 028); `station-hooks-probe stats` wertet es aus.

## Konsequenzen

- Code aus dem Repo läuft unbeaufsichtigt mit den Rechten des Benutzers.
- Die Fertigmeldung kann warten, solange Gate-Schritte laufen. Gemessen: Claude Code bricht nach 60 s ab; seitdem läuft das Gate im Hintergrund ([ADR 094](094-gate-im-hintergrund.md)).
- Das Laufprotokoll wird nicht aufgeräumt: rund 26 000 Zeilen im Jahr bei 10 Schritten × 50 Stationen je Woche.
