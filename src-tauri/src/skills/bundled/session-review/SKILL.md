---
name: session-review
description: Rückblick auf eine Session oder ein Vorhaben
disable-model-invocation: true
---

# Rückblick

Regeln des Projekts (`AGENTS.md`, `CLAUDE.md`) gehen allem vor, was hier steht. Bis zur Freigabe wird nichts geändert.

## Quelle

- Mit dem Argument `vorhaben <Ordner>`: im Ordner `befunde.md` (Befunde je Session), `werkzeuge.md` (wiederkehrende Werkzeug-Aufrufe) und `verbrauch.md` (Verbrauch) lesen. Fehlt eine davon, das nennen und mit den übrigen weiterarbeiten.
- Die übrigen Dateien des Ordners, vor allem die Verläufe `session-<N>.md`, nur gezielt öffnen, um einen Befund nachzuprüfen.
- Ohne Argument die laufende Session auswerten.

## Auswerten

- Befunde aus den Dateien sind Behauptungen. Worauf ein Vorschlag beruht, erst nachprüfen.
- Gleiche Befunde aus mehreren Sessions zusammenfassen; was wiederkehrt, wiegt schwerer als ein Einzelfall.

## Ergebnis

1. Was lief gut.
2. Was kostete Zeit oder Verbrauch.
3. Höchstens fünf Vorschläge, der wirksamste zuerst. Jeder mit Beleg (Datei und Zitat oder Zahl), Zieldatei und dem, was dort geändert würde. Ein Vorschlag, der das Verhalten eines Agenten nicht ändert, entfällt.

Keine Zugangsdaten wiedergeben.

## Umsetzen

Fragen, welche Vorschläge umgesetzt werden sollen. Dateien erst nach der Freigabe ändern, und nur die freigegebenen.

## Station

Ist diese Session eine Station (die Nachricht beginnt mit `Station:`), nach der Antwort des Benutzers `implementation_complete_station` mit einer Ergebniszeile aufrufen.
