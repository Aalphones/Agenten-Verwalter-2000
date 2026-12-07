# 091 — Design-Vorschläge: Kandidat lokal im Verwalter, Übernahme per Klick

**Kontext:** Der Design-Baukasten in der Bibliothek (`_vault/design/`) soll aus Entwurfs-Sessions wachsen: ein fehlendes Bauteil, eine allgemeine Rückmeldung, ein freigegebener Entwurf eines neuen Bildschirmtyps oder eine Abweichung in einer Projektkopie. Das ist ein auf Design zugeschnittener, vorgezogener Teil von Plan D aus `docs/konzept-vault.md` §20. Die Bibliothek liegt auf einem synchronisierten Laufwerk; was dort steht, ist sofort verteilt.

**Optionen:** (a) `design_propose` schreibt direkt in die Bibliothek: kein Zwischenstand, aber ein ungeprüfter Vorschlag wäre sofort für alle sichtbar, und eine Session könnte den Baukasten still verändern · (b) Der Vorschlag liegt als Kandidat lokal im Verwalter (Tabelle `design_candidates`, Migration 031). Die Bibliothek bleibt unberührt, bis Sascha den Kandidaten übernimmt; davor lässt sich die Wirkung über den Artefakt-Server ansehen (Weg `…/<token>/vorschlag/<id>/<pfad>`).

**Entscheidung:** (b). Ein Kandidat besteht aus Operationen (`neu`, `ersetzen` mit `alt`, `anhaengen`) auf Dateien unter `_vault/design/`. `design_propose` prüft sofort jede Operation gegen den heutigen Stand und speichert auch Unpassendes (Status `offen`, mit Prüfergebnis je Operation), damit nichts verloren geht. Übernahme prüft alle Operationen noch einmal, schreibt erst dann (je Datei über `vault::edit::write_text`) und erzeugt bei Berührung von `baukasten/kit/` oder `baukasten/galerie/` `INDEX.md` neu. Verwerfen ändert nur den Status. Die Auslöser für Vorschläge stehen im Feld `instructions` der `initialize`-Antwort des MCP-Zugangs (`ToolSet::instructions()`, nur bei angebotenem Werkzeugsatz), nicht in Skills.

**Folgen:**

- Rücknahme statt Papierkorb: Die Übernahme speichert den Stand jeder berührten Datei vorher (`before_json`) samt Hash nach der Übernahme. Die Rücknahme stellt ihn nur her, wenn jede berührte Datei noch diesen Hash hat; sonst lehnt sie ab und nennt die geänderten Dateien. Neu angelegte Dateien werden bei der Rücknahme gelöscht (leer gewordene Ordner bis `design/` ebenfalls).
- `INDEX.md` entsteht per Python (`werkzeuge/index.py`, 60 s Zeitlimit, Python aus dem PATH). Fehlt Python oder scheitert der Lauf, bleibt der Status `uebernommen`; der Hinweis steht in `result_text`, der Index ist dann von Hand neu zu erzeugen.
- Übernahme und Rücknahme laufen unter einer Sperre, damit nicht zwei gleichzeitig dieselben Dateien schreiben. Ein Fehler beim Schreiben setzt bereits geschriebene Dateien zurück.
- Pfade der Operationen sind nur unter `_vault/design/` zulässig und gehen durch `vault::edit::path_allowed`; Grenzen: höchstens 30 Operationen, zusammen höchstens 200 KB.
- Der Vorschau-Weg liefert die Datei mit angewandten Operationen aus dem Speicher (nichts wird geschrieben), sonst die Bibliotheksdatei; relative Links der Seite bleiben im Weg.
- 🟡 Nicht in der laufenden App gelaufen: Index-Lauf, Vorschau im Browser und der Text der Server-Anweisungen in einer Claude-Code-Session.
