# 105 — Offene Cloud-Kosten werden geschätzt angerechnet

## Kontext

Versuche ohne Kostenbeleg zählten mit ihrer Reservierung, also dem Höchstbetrag aus vollem Kontextfenster und maximaler Ausgabe. Nach abgebrochenen Anfragen blieb dieser Betrag bis zum Periodenende gebunden: 15 offene Versuche standen mit 1,77 USD in der Monatsgrenze, abgerechnet waren 0,08 USD.

## Optionen

Offene Versuche schätzen; nur getrennt anzeigen und die Grenze unverändert lassen; offene Buchungen von Hand verwerfen.

## Entscheidung

Eine versendete Anfrage ohne Beleg zählt mit dem höchsten abgerechneten Betrag desselben Anbieters, Modells und Tarifs, höchstens mit ihrer Reservierung. Ohne solchen Beleg zählt die Reservierung. Eine neue Anfrage muss weiterhin mit ihrer vollen Obergrenze unter die Grenze passen. Die Schätzung entsteht beim Lesen, gespeichert bleibt die Reservierung.

## Konsequenzen

Die Grenze ist nicht mehr garantiert: Teurere oder gleichzeitig laufende offene Anfragen können sie überschreiten. Laufende Anfragen zählen ebenfalls geschätzt, weil die Datenbank sie nicht von abgebrochenen unterscheidet.
