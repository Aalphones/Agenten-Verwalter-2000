# Phase 1 — Fehlende Bauteile: Navigation und Struktur (Bibliothek 1.5.0)

## Kontext

- Bibliothek `_vault/design/README.md` (Bauregeln, ganz) und `baukasten/INDEX.md`
- `_vault/design/baukasten/kit/navigation.css`, `kit/struktur.css`; Galerie `galerie/navigation.html`, `galerie/struktur.html`; Katalog `bauteile/navigation.md`, `bauteile/struktur.md` — je nur den Abschnitt, an den angefügt wird (Grep auf `^## ` bzw. `<h3`)
- Katalog-Muster: Abschnitt „Schalter“ per `vault_search` „Schalter“ + `vault_get line`
- Vorbild Sprungleiste und Gruppenüberschrift: `C:\Users\smick\develop\easyfitness\facepass\app\docs\design\einstellungen-entschlacken\einstellungen-entschlacken.html` (Grep auf `jump` und `group`)
- Vorbild Plattform-Leiste: `facepass/docs/_design/verwaltung/galerie.html` (Grep auf „Plattform-Leiste“)
- Lückenliste: `facepass/docs/_design/README.md` → „Lücken“
- Werkzeuge: `_vault/design/werkzeuge/index.py`, `kontrast.py`, `bilder.py`

## Auftrag

Vorher `_vault/design/` als Zip ins Scratchpad sichern. Je Bauteil: Stil mit Kopfzeile `/* --- Name: Aufbau --- */` in die Gruppen-Datei, Abschnitt im Katalog (Wofür, Wann nicht, Aufbau, Varianten, Zustände, Tastatur und Barrierefreiheit, Do/Don't) nach dem Muster von „Schalter“, Beispiel mit Zuständen auf der Galerie-Seite.

1. **Plattform-Leiste** (`navigation`): `nav.platform > a[aria-current] > svg + span`; Symbol über Beschriftung, aktiver Eintrag = Primärfläche mit `--ui-on-primary`.
2. **Seitenleisten-Eintrag mit zweiter Zeile, Zustandspunkt, Abzeichen** (`navigation`): Erweiterung von `nav.sidebar a`: `a > span + small` (zweite Zeile), `span.dot(.ok|.warn|.danger)`, `span.badge`; Abzeichen eckig.
3. **Sprungleiste** (`navigation`): `nav.jump > a[href="#karte"] > svg + span (+ span.dot)`; Chips eckig, Farbe des Kartenkopfs über `--_c` am Chip; aktueller Chip `aria-current="true"`. Dazu `kit/sprungleiste.js` (höchstens 120 Zeilen, ohne Abhängigkeit): setzt `aria-current` beim Scrollen per `IntersectionObserver`; ohne Skript bleiben die Anker bedienbar.
4. **Gruppenüberschrift in Karten** (`struktur`): `.card h4.group` — klein, Großbuchstaben, Farbe `--ui-text-muted`, Abstand oben eine Stufe größer als unten.
5. **Zweispaltiges Kartenraster mit gestapelter Spalte** (`struktur`): `.cards.split2 > .card + .stack > .card + .card`; unter 860 px einspaltig.

Danach: Versionskopf in `tokens.css` und `kit.css` auf 1.5.0; `CHANGELOG.md` anlegen (Kopf, Abschnitt 1.4.0 „Ausgangsstand“, Abschnitt 1.5.0 mit je Bauteil einer Zeile); `python werkzeuge/index.py`. In `facepass/docs/_design/README.md` die fünf Lücken-Zeilen streichen (nur diese Datei in facepass, kein Commit — Phase 10 committet facepass).

## AK

- Jedes der fünf Bauteile steht mit Zuständen auf seiner Galerie-Seite; Bilder per `bilder.py` bei 390 und 1366, hell und dunkel, angesehen.
- `kontrast.py` für jede neue Text- und Randfarbe hell und dunkel bestanden.
- `INDEX.md` nennt die fünf Bauteile; `CHANGELOG.md` existiert.
- Keine Pille, kein Schatten auf ruhender Fläche, alle Regeln innerhalb `:where(.ui …)`.

## Report-Back

Status: complete. Bibliothek 1.5.0: fünf Bauteile in `kit/navigation.css` und `kit/struktur.css`, `kit/sprungleiste.js` (rund 70 Zeilen), Katalog-Abschnitte in `bauteile/navigation.md` und `bauteile/struktur.md`, Beispiele auf beiden Galerie-Seiten, `CHANGELOG.md` neu, `INDEX.md` neu erzeugt, Versionsköpfe angehoben. Sicherung vorher: `design-vor-1-5-0.zip` im Scratchpad. In facepass `docs/_design/README.md` die fünf Lücken-Zeilen gestrichen, nicht committet.

- Kontrast: `kontrast.py` für Primärfläche/`--ui-on-primary`, Text-Muted, Zustandsfarben als Punkt und Rand, `--ui-line-strong` hell und dunkel bestanden (Chip-Rand in Zustandsfarbe vor der 10-%-Tönung gerechnet).
- Bilder bei 390 und 1366, hell und dunkel, angesehen (Navigation und Struktur).
- Nicht gezeigt, weil nicht statisch: Überfahren-Zustände; Markierung beim Scrollen der Sprungleiste (Skript in der Galerie eingebunden, im Bild nur der Startzustand).
- Nebenbefund (bestehend, nicht Teil dieser Phase): `.rows > .row` (Einstellungszeile, `kit/eingabe.css`) lässt der Beschriftung bei 390 px in einer Karte keine Breite, sie bricht Buchstabe für Buchstabe — auch im bestehenden Beispiel „Kartenraster gleich hoch“. Gehört in Phase 2 oder einen Patch.
