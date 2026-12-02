# 080 — Verbrauchsbeleg aus dem Transkript

**Status:** angenommen · **Datum:** 2026-12-02

## Kontext

Der Verwalter soll je Session zeigen, wohin die Kosten gingen (Grundlast, Lesen, Schreiben, Befehle, Denken, Unteragenten) und wie sie sich gegen vergleichbare Sessions verhalten. Die App kennt nur Summen; die Aufschlüsselung steht allein im Transkript der Claude-Kommandozeile.

## Optionen

- **(a) Transkript nachträglich lesen** (`~/.claude/projects/<Ordner>/<Session-ID>.jsonl`, Unteragenten unter `<Session-ID>/subagents/`) — gewählt: wirkt rückwirkend auf alle vorhandenen Sessions und braucht keine Änderung am Lauf.
- **(b) stream-json selbst mitschreiben** — verworfen: nur für künftige Sessions, doppelte Ablage neben dem Transkript, und das Format der Kommandozeile bliebe trotzdem die Quelle.

## Entscheidung

- Das Modul `consumption` im Core rechnet den Beleg zur Laufzeit aus dem Transkript (`receipt_from_transcript`); es speichert nichts. Das Prüfprogramm `consumption-probe` ruft dasselbe.
- Der Betrag ist der API-Gegenwert: Gewichte je Token-Art (Eingabe 1, Cache 1 h 2, Cache 5 min 1,25, Lesen 0,1, Ausgabe 5) mal Dollar je Gewichts-Token des letzten `cost-state`; ohne `cost-state` gelten Ersatzfaktoren je Modellfamilie und der Beleg nennt den Betrag geschätzt.
- Die Tokens je Block sind geschätzt aus dem Zuwachs des Kontexts zwischen zwei Aufrufen, verteilt nach Zeichen; ein Block trägt seine Lesekosten bis zur nächsten Zusammenfassung, die Grundlast bis zum Ende.

## Konsequenzen

- Das Transkript ist ein internes Format der Kommandozeile ([claude-stream-json.md](../knowledge/claude-stream-json.md#transkript-datei)); ändert es sich, muss `consumption` nachziehen. Unlesbare Zeilen werden übersprungen.
- Die Verteilung je Block ist eine Schätzung; Summe und Kopfzahlen stimmen mit dem Betrag der Aufrufe überein, die Aufteilung nicht auf den Cent.
- Räumt die Kommandozeile oder die Aufbewahrung ein Transkript weg, gibt es für die Session keinen Beleg mehr.
