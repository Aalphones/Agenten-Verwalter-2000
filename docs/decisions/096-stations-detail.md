# ADR 096 — Startprompt und Bericht je Station speichern

**Status:** angenommen · **Datum:** 2026-12-10

## Kontext

Die Karte einer Station soll den Startprompt (die erste Nachricht an die Session) und den vollen Stationskommentar (`bericht`) zeigen. Beides war bisher nirgends als Wert gespeichert: die erste Nachricht lag nur im Chatverlauf der Session, der Bericht ging in die Abschluss-Skripte und danach verloren.

## Optionen

- **(a) Startprompt aus dem Chatverlauf zurücklesen** — verworfen: Ereignisse parsen, bei gelöschten oder verdichteten Verläufen unzuverlässig.
- **(b) Spalten `first_message` und `bericht` an `implementation_stations`** — gewählt: ein Wert, genau der gesendete Text.
- **(c) Beides als Felder in `StationView`** — verworfen: die Ansicht geht bei jeder Änderung ans Fenster, bis zu 20.000 Zeichen je Station würden sie aufblähen.

## Entscheidung

Migration 33 legt beide Spalten (nullbar) an. `first_message` wird beim Start geschrieben, vor dem Senden; scheitert das Speichern, wird es protokolliert und der Start läuft weiter. `bericht` schreibt `implementation_complete_station` (getrimmt, nur nichtleer); der Weg „Erledigt“ durch den Benutzer übergibt keinen. Der eigene Befehl `implementation_station_detail(implementation_id, station_id)` liefert `StationDetail { prompt, promptIsPreview, bericht }`; ohne gespeicherte erste Nachricht ist `prompt` die Vorschau aus den festen Teilen (ohne Git-Lage, Vault-Hinweise und Skript-Texte) und `promptIsPreview` wahr. `StationView` bleibt unverändert.

## Konsequenzen

- Bestehende Zeilen bleiben `NULL`: alte Stationen haben weder gespeicherten Startprompt (die Karte zeigt die Vorschau) noch Bericht (der Aufklapper entfällt).
- Das Datenvolumen der Datenbank wächst um bis zu 20.000 Zeichen Bericht und den Startprompt je Station.
- 🟡 Die Vorschau kann vom später gesendeten Text abweichen, weil Git-Lage und Vault-Hinweise erst beim Start entstehen.
