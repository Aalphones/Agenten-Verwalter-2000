# Phase 5 — Prüfregeln als Seitenskript, Prüfbeispiel, Terminal-Weg (Bibliothek 1.9.0)

## Kontext

- README dieses Plans → Kontrakt „Prüfergebnis“
- Regelquellen: `facepass/docs/_design/grundsaetze.md` → „Don't“, `facepass/docs/_design/pruefen.md` → „Qualitätstests“, `~/.claude/skills/mode-design/references/design-dos-donts.md` → „Don't“, Bibliotheks-README → „Bauregeln“
- Chrome-Weg (am 07.12. belegt): Rahmenseite mit `<iframe style="width:Wpx;height:Hpx">`, das Kind schreibt in `parent.document`; Aufruf `chrome --headless=new --disable-gpu --allow-file-access-from-files --user-data-dir=<scratch> --dump-dom <rahmen-url>`; Chrome `C:\Program Files\Google\Chrome\Application\chrome.exe`, Edge als Ersatz
- Muster für ein Werkzeug: `_vault/design/werkzeuge/bilder.py` (Aufbau, Fortschritt `[i/n]`, Pfadsuche)

## Auftrag

1. `baukasten/kit/pruefung.js` (nicht im Kopiersatz). Regeln mit Nummer und Satz:
   1 Text-Kontrast ≥ 4,5:1 (ab 24 px oder fett ab 18,66 px ≥ 3:1) gegen die erste nicht durchsichtige Fläche darunter · 2 keine Überbreite (`scrollWidth > clientWidth` am Dokument) · 3 kein Verlauf über mehrere Farbtöne (Farbtonabstand der Stopps > 30°) · 4 kein Glow (`box-shadow` mit Unschärfe ≥ 8 px und Sättigung > 20 %) · 5 kein `backdrop-filter` · 6 kein Schatten an `.card`, `article`, `section.card` · 7 `.badge`, `.chip` nicht pillenrund (Radius < halbe Höhe) · 8 keine seitliche Farblinie (≥ 2 px, nicht `--ui-line`) an gerundeter Ecke · 9 keine Karte in Karte (`.card .card`) · 10 keine Emoji in Textknoten (`\p{Extended_Pictographic}`) · 11 kein sichtbarer Rollbalken in `[role=tablist]`, `nav`, `ol.steps` · 12 keine Hebung beim Überfahren (`:hover` mit `translate`), kein gestaffeltes Einfliegen (`animation-delay` an Geschwistern), keine Daueranimation (`infinite`) — nur aus Stilen der Seite, nicht aus `_baukasten/` · 13 kein globaler `input`-Selektor ohne Attribut im Seiten-CSS · 14 Bedienelemente je `.rows` bzw. Karte auf einer linken Kante (±1 px) und gleich breit; Karten je Reihe in `.cards.even` gleich hoch · 15 kein Segment mit genau zwei Optionen „An“/„Aus“ · 16 `img` ohne `alt`, `button` ohne Text und ohne `aria-label` · 17 Menge: Zeilen eigenes CSS und Skript der Seite über den Grenzen.
   Ausnahmen und Grenzen aus `window.__uiPruefRegeln`.
2. `werkzeuge/testfaelle/schlecht.html`: je Regel genau ein Verstoß, mit Kommentar der Regelnummer.
3. `werkzeuge/pruefe.py <datei> [--regeln <json>] [--adresse "?…"]`: legt im Temp-Ordner je Breite × Thema eine Kopie der Seite (neben der Quelle, damit `_baukasten/` relativ auflöst; Name `.pruefe-<n>.html`, danach gelöscht) mit eingebettetem `pruefung.js` und gesetztem `data-theme` sowie eine Rahmenseite an, fährt Chrome mit `--dump-dom`, liest `#ui-pruefbericht`. Ausgabe je Befund eine Zeile `R<n> <breite> <thema> <selektor> — <satz>`, Exit 1 bei Befund. Nur Standardbibliothek, Fortschritt `[i/n]`.
4. Bibliotheks-README: Werkzeugtabelle um `pruefe.py`, Abschnitt „Prüfregeln“ (je Regel eine Zeile). `CHANGELOG.md` 1.9.0.

## AK

- `pruefe.py testfaelle/schlecht.html` meldet jede der 17 Regeln mindestens einmal, Exit 1.
- `pruefe.py` meldet für die drei Muster aus Phase 4 und für `facepass/docs/_design/verwaltung/beispiel-einstellungen.html` keinen Befund (Exit 0). Ein Befund wird an der Seite behoben oder als begründete Ausnahme in deren Regeln eingetragen.
- Laufzeit je Seite unter 30 s.

## Report-Back

- Bibliothek 1.9.0 (Zip vorher: Scratchpad `design-vor-phase5.zip`): `baukasten/kit/pruefung.js` (17 Regeln, rund 330 Zeilen), `werkzeuge/pruefe.py`, `werkzeuge/testfaelle/schlecht.html`, README-Abschnitt „Prüfregeln“ und Werkzeugzeile, `CHANGELOG.md`, Versionskopf von `tokens.css` und `kit.css`; `kit/pruefung.js` steht außerhalb des Kopiersatzes.
- Belegt mit Chrome headless: `schlecht.html` meldet alle 17 Regeln, Exit 1, 1 s; die drei Muster (auch mit `?variante=leer|laedt|fehler`) und `facepass/docs/_design/verwaltung/beispiel-einstellungen.html` melden nichts, Exit 0, höchstens 3 s.
- Abweichungen vom Auftrag: (a) `pruefe.py` liest ohne `--regeln` eine `pruefregeln.json` neben der Seite; (b) liegt kein `_baukasten/` neben der Seite (Mustervorlagen der Bibliothek), zeigt die Kopie auf `baukasten/` der Bibliothek; (c) Regel 1 nimmt Text im Inaktiv-Ton `--ui-text-disabled` aus (Einheit neben ausgeschaltetem Schalter ist absichtlich gedimmt, Kontrast 2,6:1 hell); (d) Ausgabe trägt den Messwert in Klammern hinter dem Satz.
- facepass-Beispiel: Befunde R7 (pillenrunde Abzeichen), R11 (Rollbalken in der Seitenleiste bei 390 px) und R17 (376 Zeilen CSS) stammen aus der alten 1.2.0-Fassung und stehen als begründete Ausnahmen in der neuen Datei `facepass/docs/_design/verwaltung/pruefregeln.json` (nicht committet, siehe FINDINGS).
