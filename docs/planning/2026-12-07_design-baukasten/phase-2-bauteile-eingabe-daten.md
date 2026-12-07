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

Status: complete. Bibliothek 1.6.0: Schalter mit Zahl oder Uhrzeit und Auswahl-Kachel in `kit/eingabe.css`, Füllstand mit Schwelle in `kit/daten.css`, Katalog-Abschnitte in `bauteile/eingabe.md` und `bauteile/daten.md`, Beispiele auf beiden Galerie-Seiten, `CHANGELOG.md`, `INDEX.md` neu, Versionsköpfe angehoben, README der Bibliothek (Stand-Zeile). Sicherung vorher: `design-vor-phase2.zip` im Scratchpad. In facepass `docs/_design/README.md` die drei Lücken-Zeilen gestrichen, nicht committet.

- Bauweise: `.row.swval` liegt in `.rows` (`.lbl + .ctl > Schalter + span.pre + Feld`, `.u`) statt flach wie im Auftrag skizziert, damit Spalten und Subgrid der Einstellungszeile gelten. Schalter aus → Feld, Vorsilbe, Einheit blass per `:has()`; im Bild belegt (hell und dunkel, 390 und 1366 px). Das Feld bleibt bedienbar (nur Optik).
- Füllstand: Füllung `--_v`, Schwelle `--_at`; Farbe über Klasse `warn`/`danger` am `.level` (gesetzt vom Entwurf, ohne Skript kein Vergleich möglich). Füllfarbe gegen Spur ≥ 3:1 (kontrast.py).
- Mit erledigt: Nebenbefund aus Phase 1 (Einstellungszeile bricht bei 390 px Buchstabe für Buchstabe) — unter 600 px steht der Name nun über der ganzen Zeile; auch an Zeilen mit `.blk` geprüft.
- Nicht gezeigt: Überfahren-Zustände. Kacheln im `touch`-Dichtegrad nicht gesondert angesehen.
