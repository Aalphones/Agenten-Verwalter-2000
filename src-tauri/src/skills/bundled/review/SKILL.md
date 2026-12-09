---
name: review
description: Änderungen prüfen, ohne etwas zu ändern
disable-model-invocation: true
---

# Änderungen prüfen

Regeln des Projekts (`AGENTS.md`, `CLAUDE.md`) gehen allem vor, was hier steht. Ein Review ändert nichts: kein Code, keine Doku, kein Commit.

## Umfang

- Beginnt die Nachricht mit `Station:`, nennt sie Phase, Quelle des Plans und Auftrag; geprüft wird, was diese Phase geändert hat (`git log`, `git diff`).
- Sonst gilt das Argument (Branch, Commits, Dateien, Pull Request).
- Ohne beides die offenen Änderungen im Arbeitsbaum samt neuer Dateien. Gibt es keine, das sagen und fragen, was gemeint ist.

## Prüfen

1. Zuerst die Prüfbefehle des Projekts laufen lassen. Ein Befehl, der Dateien umschreibt, läuft nur in seiner prüfenden Form. Was nicht lief, wird als nicht geprüft genannt.
2. Dann den Diff lesen, dazu so viel vom umliegenden Code, dass sich jeder Befund belegen lässt:
   - Akzeptanzkriterien: jedes einzeln, erfüllt oder nicht, mit Beleg.
   - Korrektheit: falsche Bedingungen, vergessene Aufrufer, Fehlerwege, gleichzeitige Zugriffe.
   - Sicherheit: ungeprüfte Eingaben, Rechte, Zugangsdaten im Code.
   - Randfälle: leer, sehr groß, doppelt, abgebrochen, alter Datenbestand.
   - Vergessene Doku.

## Befunde

- Nach Schwere ordnen: muss behoben werden, sollte behoben werden, Hinweis.
- Jeder Befund mit `datei:zeile` und einem konkreten Fehlerfall: welche Eingabe oder Lage führt zu welchem falschen Verhalten. Was sich so nicht begründen lässt, ist höchstens ein Hinweis und als Vermutung gekennzeichnet.
- Keine Zugangsdaten wiedergeben; die Fundstelle genügt.
- Keine Befunde ist ein gültiges Ergebnis. Dann sagen, was geprüft wurde.

## Station

- Gibt es die Werkzeuge `report_*` (ist das Schema noch nicht geladen, zuerst laden), je Befund ein Eintrag in `notes` der Fertigmeldung (`implementation_complete_station`; `report_note` nur, wenn ein Befund unterwegs festgehalten werden soll) mit `kind: "finding"`, `headline` (eine Zeile, höchstens 80 Zeichen), `severity` (`must`: blockiert die Abnahme, `should`: vor dem Merge beheben, `minor`: Kleinkram) und `at: "<pfad>:<zeile>"`.
- Zum Schluss `implementation_complete_station` aufrufen, mit `result` als einer Zeile von höchstens 200 Zeichen; gibt es Befunde, die behoben werden müssen, zusätzlich `fix_needed: true`.
- Nennt die erste Nachricht Abschluss-Skripte, den vollen Stationskommentar als `bericht` mitgeben und deren Schritte nicht selbst ausführen.
- Lässt sich das Review nicht abschließen, nicht melden, sondern fragen.
