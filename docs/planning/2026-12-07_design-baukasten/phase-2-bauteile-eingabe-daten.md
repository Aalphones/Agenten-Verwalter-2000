# Phase 2 — Fehlende Bauteile: Eingabe und Daten (Bibliothek 1.6.0)

## Kontext

- wie Phase 1 (README, INDEX, Werkzeuge, Katalog-Muster)
- `kit/eingabe.css`, `kit/daten.css`, `galerie/eingabe.html` (48 KB — nur per Grep die Abschnitte „Schalter“ und „Einstellungszeile“ lesen), `galerie/daten.html`, `bauteile/eingabe.md`, `bauteile/daten.md`
- Vorbild: `einstellungen-entschlacken.html` (Grep auf `swnum`, `swtime`, `tiles`)

## Auftrag

Vorher Zip sichern. Bauweise wie Phase 1.

1. **Schalter mit Zahl oder Uhrzeit in einer Zeile** (`eingabe`): `.row.swval > label(Schalter) + span.pre + input[type=number|time] + span.u`; Vorsilbe gleich breit über alle Zeilen (Variable `--_pre` in `ch`); das Feld wirkt nicht verfügbar, solange der Schalter aus ist (`:has(input[role=switch]:not(:checked))`), ohne Skript.
2. **Auswahl-Kachel** (`eingabe`): `fieldset.tiles > legend + label > input[type=radio|checkbox] + b (Wert) + small (Zweitzeile)`; gewählt = Primärrand 2 px, eckig, kein Schatten.
3. **Füllstand mit Schwelle und Streifen** (`daten`): `div.level[role=meter][aria-valuenow][aria-valuemax] > span.fill + span.mark(style="--_at: …%")` plus Text daneben; Bereich über der Schwelle schraffiert (`repeating-linear-gradient` innerhalb einer Farbfamilie).

Danach Version 1.6.0, `CHANGELOG.md`, `index.py`; in `facepass/docs/_design/README.md` die drei Lücken-Zeilen streichen.

## AK

- Wie Phase 1 für die drei Bauteile.
- Schalter aus → Zahlfeld zeigt die Nicht-verfügbar-Optik ohne Skript (im Bild belegt).

## Report-Back
