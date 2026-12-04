# Artefakte

| Datei | Bildschirm | Phase | Ansehen |
|---|---|---|---|
| `bericht-praesentation.html` | Reiter „Review“ einer Umsetzung: Überblick, Phasenseite, aufgeklappter Stopp | 4 (Überblick), 5 (Phase, Stopp); 1–3 (welche Daten die Seiten brauchen) | im Browser öffnen; Leiste oben schaltet den Zustand des Fazits und das Gesamtbild (Ablauf/Aufbau), „Hell/Dunkel“, ⓘ zeigt Aufgabe und Herkunft der Daten. Adresse: `?fazit=done\|writing\|pending\|missing&thema=light\|dark#/p/<Phase>/s/<Stopp>` |
| `_bericht-praesentation/bestand.css` | Tokens und Bestands-Bauteile | 4, 5 | 1:1 aus dem Entwurf von 2026-11-27 (Tokens aus `src/styles/theme.css`, Bauteile nach den `Report*.css`) |
| `_bericht-praesentation/entwurf.css` | neue Bauteile | 4, 5 | TL;DR, Kennzahlen-Leiste, Listen, Gesamtbild, Stopp-Karten, Routine, Schwere |
| `_bericht-praesentation/daten.js` | Daten | — | echt: Bericht der Umsetzung „Bibliothek ansehen und bearbeiten“ (6 Phasen, 48 Einträge) |
| `_bericht-praesentation/beispiel.js` | Daten | 2, 3 | Beispiel: Fazit, TL;DR je Phase, Gewichte, Schwere, Gesamtbild, Kennzahlen |
| `_bericht-praesentation/bilder/` | Fotos der Sichtabnahme | 5 | erstes Foto je Bildschirm aus dem Bericht-Ordner der Umsetzung |

- Design-System: Theme des Verwalters (`src/styles/theme.css`); keine neuen Farben.
- Platzhalter: alles in `beispiel.js` und die Kennzahlen im Kopf (im Entwurf als „Beispiel…“ markiert); Codezeilen sind der Wortlaut beim Eintrag, im echten Bericht der Diff aus Git.
- Neu erzeugen: `daten.js` und `bilder/` mit einem Skript, das `report_entries`/`report_phases` der Umsetzung `bc1ef815-4aa4-468d-ad0e-ba805943d505` aus einer Datenbank-Kopie liest (nicht im Repo); Mermaid lädt aus jsdelivr (10.9.1).
