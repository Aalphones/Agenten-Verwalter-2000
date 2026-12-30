# ADR 107 — Claude Code mit einem Cloud-Modell

**Status:** ersetzt durch [ADR 108](108-cloud-nur-autark.md) · **Datum:** 2026-12-29 · erweitert [ADR 104](104-agent-und-modellanbieter.md)

## Kontext

Cloud-Anbieter liefen nur mit Autark. Claude Code bringt mehr Werkzeuge, Hooks und Skills mit, spricht aber nur das Anthropic-Format (`/v1/messages`). Venice bietet nur das OpenAI-Format an. Die Venice-Doku verweist für Claude Code auf einen fremden Übersetzer.

## Entscheidung

- Eine Cloud-Auswahl gilt für die Betriebsarten Autark (`standalone`) und Claude Code (`claudeCodeLocal`). Ohne Angabe bleibt es Autark. Migration 042 lockert dafür die Prüfregel in Sessions und Stationen.
- Der Verwalter startet sich mit dem Unterbefehl `claude-cloud`. Dieser Prozess öffnet eine Adresse auf `127.0.0.1` mit zufälligem Port und Schlüssel, startet `claude.exe` dahinter und reicht Ein- und Ausgabe durch. Er übersetzt jede Anfrage und sendet sie über `CloudConnection`. Damit gelten Buchung, Kostengrenzen, Warteschlange, Wiederholung und Cloud-Protokoll wie in Autark. Endet der Prozess, endet `claude.exe` mit ihm.
- Die Antwort an `claude.exe` beginnt erst, wenn der Anbieter fertig ist. Nur so trägt ein Fehler einen HTTP-Status, und ein Abbruch lässt sich wiederholen, ohne dass schon Text angezeigt wurde. `API_TIMEOUT_MS` und `CLAUDE_STREAM_IDLE_TIMEOUT_MS` stehen deshalb auf dem Höchstwert; ohne den zweiten bricht Claude Code nach fünf Minuten ohne Daten ab (gemessen). Die Grenze liegt damit bei 30 Minuten je Antwort, Wiederholungen eingerechnet.
- Fehler gehen mit Status 409 zurück. Gemessen: bei 400 stellt Claude Code dieselbe Anfrage bis zu vier weitere Male, bei 409 nicht. `CLAUDE_CODE_MAX_RETRIES=0` und das Abschalten des Rückfalls ohne Stream verhindern weitere eigene Versuche.
- Der Denktext geht als Denkblock mit fester Signatur an `claude.exe` und kommt mit der nächsten Anfrage als `reasoning_content` zurück ([ADR 106](106-denktext-und-wiederholung.md)).
- Schließt `claude.exe` die Verbindung (Esc), bricht der Prozess die Anfrage beim Anbieter ab.

## Verworfen

- Fremder Übersetzer (claude-code-router): eigene Installation, und Buchung und Kostengrenzen lägen außerhalb.
- Übersetzer im App-Prozess: Das Cloud-Protokoll läuft über die Fehlerausgabe des Agenten, und ein Neustart der Anzeige träfe laufende Anfragen.

## Folgen

Die Websuche von Claude Code entfällt, sie läuft auf den Servern von Anthropic. PDF-Dateien ersetzt ein Hinweis. Alle MCP-Werkzeuge gehen in jeder Anfrage mit, weil das Nachladen nur Anthropic kennt. Text erscheint je Antwort am Stück. Einen neuen Denkaufwand übernimmt Claude Code erst mit einem Neustart bei der nächsten Nachricht. Der Schlüssel der lokalen Adresse steht in der Umgebung von `claude.exe` und damit auch für Befehle des Agenten lesbar; er gilt nur bis zum Ende des Prozesses und nur im Rahmen der Kostengrenzen.
