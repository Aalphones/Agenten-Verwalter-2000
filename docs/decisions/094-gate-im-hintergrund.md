# 094 — Gate der Fertigmeldung im Hintergrund

**Status:** angenommen · **Datum:** 2026-12-09

## Kontext

Das Gate lief bisher im Aufruf `implementation_complete_station` selbst. Ein Gate-Schritt darf bis zu 600 s laufen; facepass wartet dort bis zu 9 min, bis die Pipelines grün sind. Claude Code bricht einen Aufruf an den MCP-Zugang aber nach 60 s ab („The operation timed out.“, gemessen am 2026-12-09). Folge: Jede Meldung lief ins Zeitlimit, der Grund der Ablehnung kam nie beim Agenten an, jede Wiederholung startete einen weiteren Gate-Lauf daneben (bis zu fünf gleichzeitig), und als ein später Lauf grün wurde, war die Station fertig gemeldet, ohne dass der Agent davon erfuhr.

## Optionen

- Gate-Budget je Meldung unter 60 s; ein längerer Schritt wird abgebrochen und lehnt ab.
- Gate im Hintergrund: die Meldung startet es, wartet kurz und holt das Ergebnis bei einer späteren Meldung ab.
- Zeitlimit des Clients anheben (Umgebungsvariable); unbelegt, ob Claude Code das für HTTP-Server beachtet, Codex bliebe offen.

## Entscheidung

- Die Meldung startet das Gate je Station höchstens einmal in einem eigenen Thread (`implementation/gate.rs`) und wartet höchstens 40 s. Ist es dann nicht fertig, lehnt sie mit „läuft noch, in einer Minute erneut melden“ ab; gespeichert ist nichts.
- Eine spätere Meldung wartet auf denselben Lauf oder holt sein Ergebnis ab, ein abgeholtes Ergebnis gilt einmal. Ein Ergebnis, das älter als 10 min ist, wird verworfen und das Gate läuft neu.
- Der Thread speichert nie: fertig meldet nur ein Aufruf, dessen Antwort der Agent liest. Die Prüfungen vor dem Gate (Station offen, Berichtslücke) laufen bei jeder Meldung.
- Die Zustände der Läufe liegen nur im Speicher; ein Neustart des Verwalters verwirft sie.

## Konsequenzen

- Ein langes Gate kostet den Agenten mehrere Meldungen statt einer; jede Antwort kommt innerhalb des Zeitlimits.
- Abschluss-Schritte laufen weiter im Aufruf, nach dem Speichern. Dauern sie über 60 s, sieht der Agent ein Zeitlimit, die Station ist aber gültig fertig.
