# 072 — Bibliothek ansehen und bearbeiten

**Status:** angenommen · **Datum:** 2026-11-29 · ergänzt [ADR 069](069-bibliothek.md) (der Verwalter schrieb bisher nur das Grundgerüst in die Bibliothek) und [ADR 038](038-umgebung.md) (Spiegeln)

## Kontext

Skills, Befehle, Ausgabestile, `CLAUDE.md`, Gedächtnis und Wissen liegen in der Bibliothek, zum Bearbeiten brauchte es aber ein fremdes Programm; danach musste der Benutzer von Hand abgleichen, damit Agenten die neue Fassung sehen. Der Suchdialog zeigt Treffer und eine Vorschau, mehr nicht. Die Bibliothek liegt oft auf einem synchronisierten Laufwerk, und andere Programme und Agenten ändern sie jederzeit.

## Optionen

- **Editor:** (a) CodeMirror 6 — gewählt: modular, klein, Farben aus den Tokens der App; (b) Monaco — verworfen: mehrere Megabyte und eigene Worker für Dateien, die meist Markdown sind.
- **Nach dem Speichern:** (a) Hinweis „bitte abgleichen“ — verworfen: eine gespeicherte Regel, die noch nicht wirkt, merkt niemand; (b) eine gespiegelte Datei sofort mit demselben Lauf wie „Abgleichen“ nach `~\.claude` kopieren — gewählt. Der Lauf kopiert damit alles, was in der Bibliothek neuer ist, nicht nur die gespeicherte Datei.
- **Umfang:** (a) nur Ändern — verworfen; (b) Ändern, Anlegen in vorhandenen Ordnern und Löschen mit Papierkorb — gewählt (Löschen: Entscheidung des Benutzers 2026-11-25); (c) Dateimanager mit Ordnern und Umbenennen — verworfen: dafür gibt es „Im Ordner zeigen“.
- **Suchdialog:** (a) neben dem Bereich behalten — verworfen: zwei Wege zu denselben Dateien; (b) entfernen, der Bereich übernimmt die Suche — gewählt (Entscheidung des Benutzers 2026-11-25).
- **Schreibgrenze:** (a) beschreibbar ist, was im Suchindex steht — verworfen: eine gerade angelegte Datei wäre bis zum nächsten Abgleich nicht speicherbar, und der Index hinkt der Platte nach; (b) Regeln, die bei jedem Zugriff auf der Platte geprüft werden — gewählt.

## Entscheidung

- **Eine Pfadregel** (`vault::edit::path_allowed`) für Lesen zum Bearbeiten, Speichern, Löschen und Zurückholen: Trenner nur `/`; kein `..`, Laufwerk oder absoluter Pfad; kein Name mit Punkt am Anfang oder mit Punkt oder Leerzeichen am Ende (Windows streicht sie); in einer Bibliothek nur die Erlaubnisliste aus ADR 069; nichts, was `.gitignore` oder `.vaultignore` der Wurzel ausschließt; nach dem Auflösen von Verknüpfungen innerhalb des Ordners — bei einer noch fehlenden Datei zählt der tiefste vorhandene Ordner. Die Regeln gelten für den genannten und für den aufgelösten Pfad, damit eine Verknüpfung im Ordner nicht in `hooks/` führt.
- **Aufbau des Ordners** kommt beim Schreiben von der Platte, nie aus dem Index: vor dem ersten Abgleich gälte sonst jeder Ordner als reiner Vault und damit alles als beschreibbar.
- **Bearbeitbar** sind feste Textendungen bis 2 MiB; Zeilenenden (`CRLF`, sobald eines vorkommt) und UTF-8-BOM bleiben.
- **Konfliktprüfung:** Beim Öffnen merkt sich die Oberfläche den Sha256 der Datei. Weicht die Platte beim Speichern ab, wird nichts geschrieben, außer der Benutzer wählt „Meine Fassung speichern“.
- **Atomar:** Temp-Datei mit Punkt am Anfang im selben Ordner, `sync_all`, dann `rename` auf das Ziel.
- **Spiegel-Meldung:** „gespiegelt“ steht nur da, wenn die Kopie in `~\.claude` denselben Inhalt hat. Der Abgleich übergeht Konfliktkopien und Skill-Ordner ohne `SKILL.md`; sein „keine Abweichung“ allein genügt dafür nicht.
- **Löschen** nur einzelne Dateien, in den Papierkorb `<Datenordner>\bibliothek-papierkorb\<ms>-<Zufall>\` (`datei\<relativer Pfad>` und `eintrag.json`): erst kopieren und vergleichen, dann entfernen. Einträge, die älter als 30 Tage sind, räumt der Start der App weg. Eine Kopie in `~\.claude` mit gleichem Inhalt geht mit, eine abweichende oder hinter einer Verknüpfung liegende bleibt. Zurückholen überschreibt nichts und behält die Änderungszeit.
- **Vorschau** kommt vom Artefakt-Server (ADR 026) unter `/<token>/bibliothek/<pfad>`, jede Anfrage durch dieselbe Pfadregel; keine Dateiliste, keine Ordner-Ziele. Der Token ist ein eigener, nur für die Bibliothek: nach einer Umleitung prüft die CSP den Pfad nicht, und mit dem Token der Artefakte könnte jede Seite einer anderen Vorschau die ratbaren Pfade der Bibliothek lesen. Die CSP erlaubt einer Seite den ganzen Bereich der Bibliothek, nicht nur ihren Ordner, damit auch Verweise in ein Verzeichnis höher laden; Session-Ordner und einzelne Dateien bleiben außen.

## Konsequenzen

- Die Skripte einer HTML-Datei der Bibliothek, die in der Vorschau läuft, können jede freigegebene Datei lesen, deren Pfad sie kennen oder raten (etwa `CLAUDE.md`), und über https verschicken. Fremde HTML-Dateien in der Bibliothek sind damit wie fremder Code zu behandeln.

- Der Verwalter schreibt jetzt in die Bibliothek; ADR 069 beschränkte das auf das Grundgerüst.
- Speichern einer gespiegelten Datei kann weitere, in der Bibliothek neuere Dateien nach `~\.claude` mitkopieren.
- Geprüft werden nur die Ignorier-Dateien der Wurzel. Eine tiefer liegende `.gitignore` achtet der Abgleich, die Schreibprüfung nicht: die Datei wird gespeichert, erscheint aber nicht im Baum.
- Zwischen Prüfen und Umbenennen liegt ein kurzer Moment, in dem eine fremde Änderung verloren gehen kann; eine Sperre über Programme hinweg gibt es nicht.
- Dateien mit gemischten Zeilenenden werden beim Speichern auf `CRLF` vereinheitlicht.
- Der Papierkorb liegt außerhalb von Bibliothek und Synchronisation: er ist nur auf dem Rechner vorhanden, auf dem gelöscht wurde, und hat noch keine eigene Ansicht — zurück geht es über „Rückgängig“.
