# 094 — Stations-Skripte der Fertigmeldung im Hintergrund

**Status:** angenommen · **Datum:** 2026-12-09 · die Ablehnung bei laufendem Gate ist ersetzt durch [ADR 102](102-fertigmeldung-vormerken.md)

## Kontext

Gate- und Abschluss-Schritte liefen bisher im Aufruf `implementation_complete_station` selbst. Ein Skript-Schritt darf bis zu 600 s laufen; facepass wartet im Gate bis zu 9 min, bis die Pipelines grün sind. Claude Code bricht einen Aufruf an den MCP-Zugang aber nach 60 s ab („The operation timed out.“, gemessen am 2026-12-09). Folge: Jede Meldung lief ins Zeitlimit, der Grund der Ablehnung kam nie beim Agenten an, jede Wiederholung startete einen weiteren Gate-Lauf daneben (bis zu fünf gleichzeitig), und als ein später Lauf grün wurde, war die Station fertig gemeldet, ohne dass der Agent davon erfuhr. Dieselbe Falle gilt für langsame Abschluss-Schritte nach dem Speichern.

## Optionen

- Budget je Meldung unter 60 s; ein längerer Schritt wird abgebrochen.
- Skripte im Hintergrund: die Meldung startet sie, wartet kurz und liefert das Ergebnis bei einem späteren Aufruf.
- Zeitlimit des Clients anheben (Umgebungsvariable); unbelegt, ob Claude Code das für HTTP-Server beachtet, Codex bliebe offen.

## Entscheidung

- Gate und Abschluss laufen je Station höchstens einmal gleichzeitig in einem eigenen Thread (`implementation/background.rs`). Ein Aufruf wartet zusammen höchstens 40 s ab seinem Beginn auf sie.
- **Gate:** Ist es dann nicht fertig, lehnt die Meldung mit „läuft noch, in einer Minute erneut melden“ ab; gespeichert ist nichts. Eine spätere Meldung wartet auf denselben Lauf oder holt sein Ergebnis ab, ein abgeholtes Ergebnis gilt einmal, eines älter als 10 min wird verworfen und das Gate läuft neu. Der Thread speichert nie: fertig meldet nur ein Aufruf, dessen Antwort der Agent liest.
- **Abschluss:** Die Station ist gespeichert, bevor er startet. Läuft er bei der Antwort noch, sagt der Hinweis das; ein weiterer Aufruf von `implementation_complete_station` liefert dann sein Ergebnis statt „schon fertig gemeldet“, solange die Station fertig ist.
- Die Zustände der Läufe liegen nur im Speicher; ein Neustart des Verwalters verwirft sie.

## Konsequenzen

- Ein langes Gate kostet den Agenten mehrere Meldungen statt einer; jede Antwort kommt innerhalb des Zeitlimits.
- Ein Abschluss-Ergebnis, das niemand abholt, bleibt bis zum Neustart im Speicher.
