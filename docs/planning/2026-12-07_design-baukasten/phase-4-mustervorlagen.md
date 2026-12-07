# Phase 4 — Mustervorlagen (Bibliothek 1.8.0)

## Kontext

- README dieses Plans → Kontrakt „Bibliothek“ (`muster/<name>/`) und „ui.dummy“
- `_vault/design/baukasten/vorlage.html` (Stand nach Phase 3); Bauteile per `vault_get`
- Vorbilder: `einstellungen-entschlacken.html` (Einstellungen), `facepass/docs/_design/verwaltung/beispiel-einstellungen.html`; Liste mit Detail: Katalog „Listen-Werkzeugleiste“, „Tabelle“, „Seitenblatt rechts“; Dashboard: Katalog „Kennzahlen-Leiste“, „Liste“
- Prüfmatrix: `~/.claude/skills/mode-design/references/entwurf.md` → „Prüfmatrix je Bildschirm“

## Auftrag

Vorher Zip sichern. Je Muster `muster/<name>/<name>.html` + `manifest.yaml` (`title`, `description` mit Einsatzfall, `kind: design`, `tags`, `entrypoint`, `status: ready`). Die Seite bindet `_baukasten/tokens.css`, `_baukasten/theme.css`, `_baukasten/kit.css`, `_baukasten/kit.js`, `_baukasten/symbole.js`, `_baukasten/kit/dummy.js` ein. Daten in `const DATEN = {…}` am Skriptkopf, Beispielwerte mit Klasse `beispiel`, `?variante=leer|laedt|fehler` zeigt die unbequemen Zustände. Je Muster höchstens 60 Zeilen eigenes CSS und 150 Zeilen eigenes Skript.

1. `einstellungen`: Karten mit Einstellungszeilen über `ui.dummy.zeilen`, Sprungleiste, Suche über alle Zeilen, Experten-Seitenblatt.
2. `liste-detail`: Werkzeugleiste mit Suche und Filter-Chips, Tabelle über `ui.dummy.tabelle`, Detail als Seitenblatt; ab 1408 px angedockt, unter 860 px Vollbild; Routen `#/liste`, `#/detail/<id>`.
3. `dashboard`: Kennzahlen-Leiste, dringende Fälle zuerst als Liste, zwei Diagramm-Karten mit SVG-Balken.
4. `muster/README.md`: je Muster ein Satz „wann“; Anlegen mit `design_create … muster=<name>`, ohne Verwalter: Ordner kopieren und daneben `_baukasten/` mit dem Kopiersatz plus `theme.css`.

Zum Ansehen je Muster im Scratchpad einen Ordner mit `_baukasten/` (Kopiersatz + leeres `theme.css`) aufbauen. `CHANGELOG.md` 1.8.0.

## AK

- Bilder je Muster bei 390, 860, 1366, 1440, hell und dunkel, angesehen; bei 390 keine waagerechte Bildlaufleiste.
- Grenzen eingehalten, belegt per Zeilenzählung des `<style>`- und `<script>`-Blocks.
- Jedes Muster hat ein `manifest.yaml`; `vault_search` mit „Muster Einstellungen“ findet `muster/einstellungen` (nach dem nächsten Abgleich der Bibliothek).

## Report-Back

Status: complete. Bibliothek 1.8.0: `muster/einstellungen`, `muster/liste-detail`, `muster/dashboard` (je `<name>.html` + `manifest.yaml`) und `muster/README.md`; Versionskopf aller Baukasten-Dateien 1.8.0, CHANGELOG und Bibliotheks-README nachgezogen. Zip vorher: `design-vor-phase4.zip` im Scratchpad.

- Bilder (Chrome über puppeteer-core): je Muster 390/860/1366/1440, hell und dunkel, dazu die Zustände leer/lädt/Fehler und Seitenblatt bzw. Detail — 52 Aufnahmen, angesehen; Überbreite überall 0, keine Konsolenfehler.
- Grenzen (Zeilen des `<style>`- und des Haupt-`<script>`-Blocks, Entwurfsleiste nicht mitgezählt): Einstellungen 5 CSS / 59 Skript, Liste-Detail 14 / 55, Dashboard 9 / 50.
- Per Klick belegt: Suche und „Keine Treffer“, Experten-Blatt, Route `#/detail/<id>`, Filter-Chips, Esc schließt das Detail; Detail ab 1408 px `sticky` angedockt, darunter `fixed` als Blatt, bei 390 px volle Breite.
- Funde beim Ansehen behoben: leerer Treffer-Block sichtbar, Segment sprengte die Karte, Experten-Blatt per `?blatt=` leer, Tabelle bei 1366 px schmal, Diagramme zu groß, Abzeichen abgeschnitten.
- Offen: `vault_search` findet die Muster erst nach dem nächsten Abgleich der Bibliothek (nicht ausgelöst). `ui.dummy.schritte` läuft weiter in keinem Muster. Bei 390 px scrollt die Tabelle von Liste-Detail im eigenen Rahmen waagerecht (Zahlenspalte angeschnitten).
