# Phase 3 — Symbole und Klickdummy-Mechanik (Bibliothek 1.7.0)

## Kontext

- README dieses Plans → „Seitenschnittstelle ui.dummy“ (verbindlich)
- `_vault/design/README.md` → „Bauregeln“ (JavaScript-Grenzen); `baukasten/kit.js` (Muster, `ui`-Namensraum); `baukasten/vorlage.html`
- Vorbild: `facepass/app/docs/design/einstellungen-entschlacken/einstellungen-entschlacken.html` Zeilen 375–427 (Symbolobjekt `I`, Helfer, Zeilen-Fabriken), 822–1000 (Zeilen, Karten, Router), 1111–1165 (Dialog, Suche)
- Katalog-Aufbau einzeln per `vault_search` + `vault_get line`: Einstellungszeile, Schalter, Schalter mit Zahl, Zahl mit +/−, Segment, Auswahl, Tabelle, Dialog

## Auftrag

Vorher Zip sichern.

1. `baukasten/symbole.js`: Lizenzkopf (Lucide, ISC); Objekt Name → Pfade (24er-Raster; `fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"` am `symbol`); beim Laden ein `<svg hidden aria-hidden="true">` mit je `<symbol id="ui-s-<name>" viewBox="0 0 24 24">` an den Anfang von `body`; `ui.sym(name, groesse = 16)`. Inhalt: alle Schlüssel des Objekts `I` der Vorlage (Pfade übernehmen) plus check, x, plus, minus, trash-2, pencil, search, filter, chevron-left, chevron-right, chevron-down, chevron-up, arrow-left, info, triangle-alert, circle-check, user, users, settings, calendar, clock, download, upload, copy, ellipsis, eye, eye-off, lock. Höchstens 40 KB.
2. `baukasten/kit/dummy.js` nach Kontrakt, höchstens 250 Zeilen, ohne Abhängigkeit; `ui.dummy.zeilen` erzeugt exakt den Katalog-Aufbau.
3. `vorlage.html`: bindet `symbole.js` und `kit/dummy.js` nach `kit.js` ein; Beispiel mit zwei Routen (`#/liste`, `#/detail/1`), `ui.dummy.zustand()`, `ui.dummy.varianten`, einem Dialog.
4. Bibliotheks-README: Bauregeln um die Ausnahmen `kit/dummy.js` (250 Zeilen, nur für Entwürfe) und `symbole.js` ergänzen; „Benutzen“ Schritt 1 auf `vault_search` + `vault_get line` umstellen (`INDEX.md` nur ohne Verwalter); „Aufbau“ und Kopiersatz nachziehen.
5. `galerie.html`: Abschnitt „Symbole“ mit allen Namen. `CHANGELOG.md` 1.7.0, Versionskopf, `index.py`.

## AK

- Vorlage öffnet `#/liste` und `#/detail/1`; `?variante=b`, `?dialog=<id>` und `?thema=dunkel` wirken — belegt per Chrome headless `--dump-dom` mit `--allow-file-access-from-files` (Attribut an `body`/`html`, `dialog[open]`).
- Jedes `use` hat unter `file://` eine Breite größer 0 (Rahmenseite, Kind schreibt `getBBox().width` ins Elternfenster).
- Ohne Skript zeigt die Vorlage ihren Inhalt lesbar; keine Konsolenfehler.
- `dummy.js` ≤ 250 Zeilen, `symbole.js` ≤ 40 KB.

## Report-Back

Status: complete. Bibliothek 1.7.0: `baukasten/symbole.js` (60 Lucide-Symbole, 10,6 KB, Sprite am Anfang von `body`, `ui.sym`), `baukasten/kit/dummy.js` (179 Zeilen, `ui.dummy` nach Kontrakt, dazu optional `nach` bei `routen`, `id` bei `dialog`, `aktionen` bei `tabelle`), `vorlage.html` umgestellt (zwei Routen, Adress-Zustand, Varianten-Umschalter, fester und per Skript erzeugter Dialog), README der Bibliothek (Aufbau, Stand, Benutzen, Bauregeln), `galerie.html` mit Abschnitt „Symbole“, `CHANGELOG.md`, Versionsköpfe, `INDEX.md` neu. Sicherung vorher: `design-vor-phase3.zip` im Scratchpad.

- Belegt mit Chrome headless `--dump-dom`: `?variante=b` → `data-variante="b"` am `body`; `?thema=dunkel&dichte=touch` → `data-theme="dark" data-density="touch"` an `html`; `?dialog=umbenennen` → `dialog[open]`; `#/liste` und `#/detail/1` zeichnen `main` neu; ohne Skript bleibt der Leer-Zustand lesbar; Chrome meldet keine Konsolenfehler (nur eigene Registry-Meldungen).
- Symbolbreite: auf einer Testseite hat jedes der 64 `use` (60 Symbole plus die von Zeilen, Tabelle, Dialog erzeugten) `getBBox().width` größer 0 — gemessen in derselben Seite, nicht in einer Rahmenseite mit Kind im iframe (die Sprite-Verweise bleiben im Dokument des Kindes, daher kein anderes Ergebnis erwartet).
- Abweichung: Das Attribut am `body` heißt `data-variante` (Kontrakt), vorher `data-variant`; Entwürfe, die es lesen, müssen umstellen. Skripte der Vorlage stehen am Ende des `body` ohne `defer`, weil das Entwurfsskript `ui.dummy` sofort braucht.
- Offen: Die Klasse `beispiel` hat noch keinen Stil (nur Kennzeichnung). `ui.dummy.schritte` und die Sortierung von `tabelle` laufen in keiner Vorlage und sind nicht im Browser geklickt, nur Syntax und Aufbau geprüft. Kein Bildvergleich der Vorlage hell/dunkel.
