# Cloud-Modelle auch über Claude Code

| Phase | Titel | Stufe | Status |
|---|---|---|---|
| 1 | Übersetzer, Betriebsart und Auswahl | heikel | complete |

Der Plan entstand während der Umsetzung, die der Benutzer direkt beauftragt hat.

## Ziel

Modelle der Cloud-Anbieter lassen sich wahlweise mit Autark oder mit Claude Code (`claude.exe`) nutzen. Buchung, Kostengrenzen und Wiederholung gelten in beiden Fällen gleich. Entscheidung und Aufbau: [ADR 107](../../decisions/107-claude-code-mit-cloud-modell.md).

## Abnahmekriterien

1. Die Modellauswahl bietet beim Cloud-Anbieter „Claude Code“ und „Autark“ an; die Vorgabe bleibt Autark.
2. Werkzeugaufrufe, Denktext, Denkaufwand, Wiederaufnahme und strukturierte Hilfsaufrufe laufen über `claude.exe`.
3. Eine beim Anbieter abgebrochene Antwort wird wiederholt, ohne dass Claude Code davon erfährt. Ein Fehler erscheint einmal und löst keine weitere Anfrage aus.
4. Esc beendet die Anfrage beim Anbieter. Endet der Verwalter-Prozess, endet `claude.exe`.
5. Eine Antwort, die länger als fünf Minuten dauert, kommt an.
6. Migration 042 lässt vorhandene Werte unverändert.
7. Die Prüfkette ist grün.

## Checkliste

- [x] `claude_cloud/`: lokale Adresse, Übersetzer in beide Richtungen, Unterbefehl
- [x] Migration 042, Sessions, Stationen und Hilfsaufrufe mit Betriebsart
- [x] Modellauswahl, Hinweise, Einstellungen
- [x] ADR 107, ADR 104, Glossar, Code-Map, Rust-Konventionen
- [x] Lauf der echten `claude.exe` gegen einen nachgestellten Anbieter, Prüfkette

## Risiken

- Kein Lauf gegen einen echten Cloud-Anbieter, Oberfläche nicht in der laufenden App angesehen.
- Der Schlüssel der lokalen Adresse ist für Befehle des Agenten lesbar. Er gilt nur, solange der Prozess läuft, und nur im Rahmen der Kostengrenzen.
- Ein Update von Claude Code kann das Verhalten bei Status 409 oder die Zeitgrenzen ändern.
- Migration 042 lässt sich nicht zurücknehmen; eine ältere Version des Verwalters öffnet die Datenbank danach nicht mehr.

## Summary

`verwalter.exe claude-cloud` öffnet eine lokale Adresse, startet `claude.exe` dahinter und übersetzt zwischen Anthropic- und OpenAI-Format. Bestanden gegen den nachgestellten Anbieter: Werkzeugaufruf, Denktext im Folgeverlauf, Denkaufwand, Wiederholung nach Abbruch, Wiederaufnahme, strukturierter Hilfsaufruf, Guthaben-Fehler, Esc, hartes Beenden, Antwort nach 330 s. Migration 042 an einer Datenbank-Kopie: 975 Sessions und 591 Stationen unverändert. 85 Rust-Tests und `cargo check --release` grün.

## Files touched

`src-tauri/src/claude_cloud/`, `src-tauri/src/db/migrations/042_cloud_claude_code.sql`, `src-tauri/src/agents/claude/`, `src-tauri/src/sessions/`, `src-tauri/src/implementation/`, `src-tauri/src/standalone/`, `src-tauri/src/mcp_access/`, `src/components/ModelPicker.tsx`, `src/components/ModelPickerCloudPanel.tsx`, `src/lib/`

## Commits

`feat(sessions): Cloud-Modelle auch über Claude Code`, Release `v1.10.0`

## Deviations from plan

`CLAUDE_STREAM_IDLE_TIMEOUT_MS` kam nach der Messung dazu: ohne den Wert brach Claude Code nach 304 s ab, obwohl `API_TIMEOUT_MS` auf dem Höchstwert stand.

## Follow-ups

- Ersten Lauf gegen Venice ansehen: Wächst die Eingabe um mindestens die Ausgabe der vorigen Antwort?
- Websuche für Claude Code mit Cloud-Modell, zum Beispiel über die Brave Search API wie in Autark.
