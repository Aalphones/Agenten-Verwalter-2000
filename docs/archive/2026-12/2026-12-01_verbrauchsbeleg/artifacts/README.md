# Artefakte: Verbrauchsbeleg

## Entwurf

| Datei | Bildschirme | Phase |
|---|---|---|
| `entwurf/entwurf-verbrauch.html` | Session: Menü „Weitere Aktionen“ mit „Verbrauch“, Verbrauchs-Ansicht (Überblick, Verteilung, Verlauf, Teuerste Blöcke, Mehrfach gelesen, Unteragenten, Läufe des Verwalters); Umsetzung: Menü, Stationstabelle, Verteilung, Je Stufe; Vergleich: Kontingent-Fenster mit „Verbrauch vergleichen“, Vergleichsansicht | 5, 6, 7 |
| `entwurf/_entwurf-verbrauch/daten.js` | Belege von drei Sessions und 15 Stationen | — |
| `entwurf/_entwurf-verbrauch/vergleich.js` | Kennzahlen von 1 174 Sessions, Marken, Skill-Größen | — |

- **Ansehen:** `entwurf-verbrauch.html` im Browser öffnen. Die dunkle Leiste oben gehört nicht zur App: Ansicht (Session, Umsetzung, Vergleich), Beispiel, Zustand (fertig, läuft, lädt, Fehler), Breite (390, 860, 1366, Voll), Thema, Werkzeug (zeigt den passenden MCP-Aufruf), ⓘ Aufgabe.
- **Startzustand per Adresse:** `?view=impl|compare`, `sample=session2`, `state=live|loading|error`, `w=390|860|1366`, `theme=dark`, `menu=1` (Menü offen), `quota=1` (Kontingent-Fenster offen), `x=<Thema>,<Thema>/<Untergruppe>` (aufgeklappt), `c_stage=…&c_metric=…` (Vergleichsfilter), `scroll=<px>`.
- **Werte:** Farben, Schrift, Radien und Abstände sind die Hex-Werte der Tokens aus `src/styles/theme.css` (Stand 2026-12-01); Kopfzeile, Menü und Rückweg-Leiste nachgebaut aus `SessionHeader.css` und `StationTrail.css`.
- **Daten:** echte Zahlen aus Transkripten des Rechners des Benutzers, gerechnet mit `referenz/beleg.py` und `referenz/basis.py`. Für dieses öffentliche Repository sind Session- und Vorhaben-Namen, Dateinamen, Pfade, Befehle und Ticket-Bezüge ersetzt (`datei-17.html`, „Befehl 12“, `TICKET`). Beispielwerte (nicht gemessen): Seitenleiste, Chat-Inhalt, Kontingent-Prozente, Laufzeit, Zustand „läuft“, „Läufe des Verwalters“ und die Marke von Hand „Zusammenfassen in Stationen ab 160k“.
- **Neu erzeugen:** `python -I referenz/beleg.py session <Transkript.jsonl> <ausgabe.json>` je Session, `python -I referenz/basis.py <Datenbank-Kopie> <basis.json>` für den Vergleich; danach dieselbe Anonymisierung anwenden, bevor etwas ins Repository kommt.

## Referenz-Rechnung

| Datei | Inhalt |
|---|---|
| `referenz/beleg.py` | Beleg einer Session aus dem Transkript: Aufrufe, Gewichte, Zuordnung zu Themen, Mitschleppen, Neu-Schreiben, Unteragenten (Vorlage für Phase 1) |
| `referenz/basis.py` | Kennzahlen-Zeile je Verwalter-Session (Vorlage für Phase 3) |
| `referenz/marken.py` | automatische Marken und Wirkung (Vorlage für Phase 3) |
| `referenz/marken.txt` | erwartete automatische Marken auf dem Rechner des Benutzers, Stand 2026-12-01 |
