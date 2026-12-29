# ADR 106 — Denktext zurückschicken, abgebrochene Cloud-Antworten wiederholen

**Status:** angenommen · **Datum:** 2026-12-29

## Kontext

Venice brach laufende Antworten eines Denkmodells nach rund 291 Sekunden mit einer Fehlermeldung im Stream ab. Eine Höchstdauer dokumentiert Venice nicht. Autark ließ den Denktext der vorigen Antworten im Verlauf weg. Das Modell plante deshalb in jedem Werkzeugschritt neu und kam so an diese Grenze. DeepSeek verlangt den Denktext bei Anfragen mit Werkzeugen zurück, das Venice-Schema nimmt `reasoning_content` in Assistant-Nachrichten an. Unbekannte Fehlercodes erschienen als „abgelehnt“, der Code ging verloren.

## Entscheidung

- Bei einem Cloud-Ziel behält jede Assistant-Nachricht ihren Denktext in `reasoning_content`, auch im Transkript. Bei LM Studio bleibt der Verlauf unverändert. Der Platzhalter für verschlüsselte Denktexte geht nicht zurück.
- Der Denktext zählt in der Kontextschätzung mit. Beim Zusammenfassen entfällt er. Reicht das Verdichten nicht, entfällt er vor dem nächsten Versand.
- Ein Abbruch nach Beginn der Antwort, ein Stream ohne `[DONE]`, eine unterbrochene Verbindung und HTTP 5xx führen zu höchstens zwei weiteren Versuchen. Jeder Versuch hat seine eigene Buchung und Budgetprüfung. Fehler zu Schlüssel, Guthaben, Anfrage und Inhaltsregeln werden nicht wiederholt.
- Ein unbekannter Fehlercode gilt nach bereits empfangenem Inhalt als Abbruch, davor als Ablehnung.
- Die Fehlermeldung nennt den Fehlercode. Den Meldungstext des Anbieters zeigt nur das Cloud-Protokoll im Chat, weil er Teile der Anfrage zitieren kann. Die übrigen Protokollzeilen stehen auch in `logs/verwalter.log`.

## Folgen

Der Kontext füllt sich schneller. Eine Wiederholung kann ein zweites Mal kosten. Drei Versuche, die alle an der Grenze scheitern, dauern rund 15 Minuten. Nach einem Modellwechsel beim selben Anbieter bekommt das neue Modell den Denktext des alten.
