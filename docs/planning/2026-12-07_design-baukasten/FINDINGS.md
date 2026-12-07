# Findings

Getaggte Erkenntnisse für spätere Phasen: `- [ ] → Phase N: <Erkenntnis>`

- [ ] → Phase 10: `facepass/docs/_design/verwaltung/pruefregeln.json` liegt ungetrackt im facepass-Arbeitsbaum (Phase 5 hat auf master nicht committet). Mitnehmen und committen; nach dem Wechsel von `baukasten/` auf die Bibliotheks-Kopie entfallen die Ausnahmen R7, R11 und die Grenze `css: 400`, Datei dann löschen oder leeren.
- [ ] → Phase 6: Der Chrome-Weg liest den Bericht über `#ui-pruefbericht` im Elternfenster (je Lauf ein `<div>` mit JSON, Felder `meta {breite, thema}`, `regeln`, `befunde`, `menge`); `pruefung.js` startet selbst 500 ms nach `load`, `window.__uiPruefAuto = false` schaltet das ab, `window.uiPruefe()` läuft von Hand und liefert dasselbe Ergebnis. Seiten mit Routen brauchen dieselbe Wartezeit in der Prüf-Ansicht.
- [ ] → Phase 7: `design_check` ruft am einfachsten `werkzeuge/pruefe.py` auf (liest `pruefregeln.json` neben der Seite selbst; bei `regeln` mit `--regeln`). Bilder kommen weiter von `bilder.py`.
