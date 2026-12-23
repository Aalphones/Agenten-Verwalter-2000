# ADR 101 — Pflicht-Werte der Stations-Skripte im Manifest

**Status:** angenommen · **Datum:** 2026-12-23 · ergänzt [ADR 082](082-stations-skripte.md)

## Kontext

Fehlt einer Phase ein `{vars.…}`-Wert, den ein Schritt nennt, überspringt der Verwalter den Schritt. Beim Anlegen gab es dafür nur eine Warnung. Sperren eines Projekts liefen dadurch in mehr als der Hälfte der Läufe nicht. Eine begonnene Phase konnte fehlende Werte zudem nicht nachgetragen bekommen.

## Optionen

- **(a) Jeder Platzhalter ist Pflicht** — verworfen: Schritte wie „Kontrakt“ brauchen `{vars.wiki}`, den schlanke Pläne zu Recht nicht haben; solche Pläne wären ausgesperrt.
- **(b) Liste `required_vars` im Manifest** — gewählt: das Projekt legt fest, ohne welche Werte keine Phase gespeichert werden darf.
- **(c) Nur die Warnung** — verworfen: sie wurde überlesen.

## Entscheidung

Das Manifest nimmt auf oberster Ebene `required_vars` an (Liste von Schlüsseln, Muster wie `vars`). Gültig ist die Vereinigung über die Manifeste aller Repositories des Vorhabens aus den Haupt-Checkouts, also dieselbe Quelle wie die Warnung. `implementation_create` und `implementation_set_phases` speichern nichts, wenn einer Phase nach dem Zusammenführen von Umsetzung und Phase ein Pflicht-Wert fehlt oder leer ist.

Eine nicht begonnene Phase mit einem Schlüssel aus den Ziffern einer vorhandenen Phase plus Buchstaben (`3b` zu `3`) übernimmt deren fehlende Pflicht-Werte; die übernommenen Werte stehen in ihrer Zeile. Das gilt auch, wenn dieselbe Änderung Phase `3` streicht.

Eine begonnene Phase kann über `implementation_set_phases` Werte bekommen oder ändern: die genannten legen sich über ihre bisherigen. Eine nicht begonnene Phase wird samt Werten ersetzt. Geprüft werden nur die genannten Phasen.

Für Platzhalter außerhalb von `required_vars` bleibt die Warnung.

## Konsequenzen

- Ein älterer Verwalter lehnt ein Manifest mit `required_vars` ganz ab (`deny_unknown_fields`): erst den Verwalter aktualisieren, dann das Feld eintragen.
- 🟡 Ein ungültiges Manifest zählt nicht; seine Pflicht-Werte werden dann beim Anlegen nicht verlangt. Der Fehler erscheint erst als Hinweis im Ausgabe-Block der Station.
- `implementation_set_phases` mit einer bestehenden, nicht begonnenen Phase ohne ihre Pflicht-Werte wird abgewiesen, auch wenn sie vorher welche hatte.
