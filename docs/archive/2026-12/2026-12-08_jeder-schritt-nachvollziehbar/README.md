# Jeder Schritt nachvollziehbar — Befehl und Ausgabe für alle Aufrufe

Ziel: Zu jedem Schritt des Agenten lässt sich im Chat aufklappen, was genau aufgerufen wurde und was zurückkam: Hintergrundbefehle, laufende Befehle und die Schritte von Unteragenten. Normale Werkzeug-Aufrufe des Hauptagenten (Bash, PowerShell, MCP, Read, Grep …) können das schon (ADR 042) und bleiben unverändert.

| Phase | Titel | Rating | Status |
|---|---|---|---|
| 1 | Hintergrundbefehle: Befehl zeigen, Live-Ausgabe reparieren, PowerShell wie Bash | standard | complete |
| 2 | Laufende Befehle live im aufgeklappten Aufruf | standard | complete |
| 3 | Unteragenten-Schritte mit Eingabe und Ausgabe | heikel | complete |

## Befund (Stand 2026-12-08, gelesen im Code)

- `output_file_of` (`src-tauri/src/agents/claude/translate.rs:718`) nimmt die ganze Zeile hinter „Output is being written to: “. Claude Code schreibt dahinter „. You will be notified …“ in dieselbe Zeile (belegt in den Transkripten unter `~/.claude/projects/*/…jsonl`). Der Pfad endet dadurch auf `.output. You will be n…`, die Datei wird nie gefunden → „Ausgabe noch nicht verfügbar“.
- `BackgroundDetail.tsx` zeigt beim aufgeklappten Hintergrundbefehl keinen Befehl; in der Zeile (`BackgroundLine.tsx`) steht er nur einzeilig gekürzt neben der Beschreibung.
- `remember_bash` (`translate.rs:310`) kennt nur `Bash`. PowerShell-Aufrufe bekommen deshalb keinen Befehls-Eintrag, keine Live-Datei, und im Hintergrund wird ihr Titel die Beschreibung statt des Befehls.
- `ToolDetail.tsx` zeigt bei laufendem Aufruf nur „Läuft noch“; `useItemOutput` fragt nur Prozesse alle 2 s ab, keine laufenden Vordergrundbefehle.
- Unteragenten: `handle_user` (`translate.rs:362`) verwirft ihre Werkzeug-Ergebnisse, `subagent_events` (`translate.rs:630`) behält von einem Aufruf nur Werkzeugname und Kurzziel. Gespeichert wird nichts (ADR 042: „Schritte von Subagenten haben keine Details“).
- Codex meldet Unteragenten über `subAgentActivity` und ordnet ihre Schritte über die Thread-ID zu. Autark schreibt dasselbe Zeilenformat wie Claude Code und verwendet dessen Übersetzer.

## Kontrakt (Rust ↔ TypeScript, nach `pnpm bindings`)

- `BackgroundItem` bekommt `tool: Option<String>` (`#[serde(default)]`): Werkzeugname des auslösenden Aufrufs (`"Bash"`, `"PowerShell"`, `"Agent"`); alte Einträge `None`.
- `SubagentStep` bekommt `tool_use_id: Option<String>` (`#[serde(default)]`): Kennung des Aufrufs im Unteragenten; Textschritte und alte Einträge `None`.
- `tool_details` (Tabelle aus ADR 042) nimmt zusätzlich Zeilen für Unteragenten-Aufrufe auf, Schlüssel bleibt `(session_id, tool_use_id)`. Kein neues Kommando: `tool_detail` lädt sie wie bisher.
- Keine Migration: `background_items.payload` ist JSON, neue Felder fallen per `serde(default)` auf `None`.

## Finale AK

1. Ein `run_in_background`-Befehl (Bash und PowerShell) zeigt aufgeklappt den vollständigen Befehl und, während er läuft, seine Ausgabe, die sich alle 2 s erneuert.
2. Ein laufender Vordergrundbefehl (Bash und PowerShell) zeigt aufgeklappt den Befehl und die bisherige Ausgabe, alle 2 s erneuert; nach dem Ende die gespeicherte Ausgabe wie heute.
3. Jeder Werkzeug-Schritt eines Unteragenten lässt sich in der Schrittliste aufklappen und zeigt Eingabe (bei Shell: Befehl) und Ausgabe mit denselben Deckeln wie beim Hauptagenten.
4. Nicht-Shell-Werkzeuge (MCP, Read, Grep …) zeigen beim Laufen weiter „Läuft noch“ — sie liefern ihr Ergebnis nur am Stück.
5. `pnpm check` grün.

## Von mir gesetzt

- Live nur für Shell-Befehle: andere Werkzeuge haben technisch keine Zwischenausgabe.
- Abfragetakt 2 s wie bei Prozessen (`POLL_INTERVAL_MS`), kein neuer Wert.
- Deckel für Unteragenten wie beim Hauptagenten (32 KiB Eingabe, 128 KiB Ausgabe): die Datenbank wächst damit je Unteragenten-Aufruf um höchstens 160 KiB, wie schon je Hauptaufruf.
- Laufende Ausgabe eines Unteragenten-Befehls wird nicht live gezeigt, nur nach Ende — die Kommandozeile meldet für Unteragenten-Befehle keine Ausgabedatei (in Phase 3 nicht weiter verfolgt).
- Die Zeile eines Hintergrundbefehls nennt das Werkzeug (`Bash`/`PowerShell`) statt fest „Bash“.
- ADR 093 (092 ist vom geparkten Plan `2026-12-08_notizen-in-fertigmeldung.md` reserviert).

## Konfidenz

- Claude Code 2.1.334 meldet für PowerShell im Hintergrund `task_type: "local_bash"`. Die Übersetzer-Probe mit der Aufzeichnung übernahm Befehl und Werkzeugname und trennte den Pfad vom Folgesatz. 🟡 Für einen kurzen Vordergrundaufruf erschien kein `task_started`. Länger laufende Vordergrundaufrufe gehören zur Prüfung in Phase 2.
- 🟡 Ob Unteragenten-`tool_result`-Blöcke in `user`-Zeilen mit gesetztem `parent_tool_use_id` vollständig ankommen, ist nur aus dem Code (`handle_user` filtert sie heute aktiv weg) abgeleitet. Check zu Beginn von Phase 3: in einer Aufzeichnung einer Session mit Unteragent nach `"parent_tool_use_id":"toolu_` in `"type":"user"`-Zeilen suchen.
- Fehlerklassen aus dem Vault: Abschnitte `## Fehlerklassen` für Rust/React/TypeScript/Tauri waren in dieser Umgebung nicht auffindbar (kein Treffer unter `~/.claude/knowledge/`); nicht geprüft.

## Summary

Hintergrund- und Vordergrundbefehle zeigen Befehl und verfügbare Live-Ausgabe. Unteragenten-Schritte laden ihre gespeicherte Eingabe und Ausgabe beim Aufklappen.

## Files touched

Claude-Übersetzer, Codex-Adapter, Sitzungsverwaltung, Hintergrundmodell, generierte Bindings und Chat-Komponenten. Die Speicherung verwendet die bestehende Detailtabelle.

## Commits

Hintergrundbefehle in `c7ec0f6`, Vordergrundbefehle in `291554e`, Unteragenten-Details im Archivierungscommit dieses Plans.

## Deviations from plan

Der Nutzer hat den Abschluss ohne weitere Laufzeitprobe freigegeben. Codex wurde als eigener Datenweg ergänzt. Jeder Schritt trägt seinen Abschlusszustand, damit auch parallele und leere Ergebnisse korrekt angezeigt werden können.

## Follow-ups

Die Darstellung in der laufenden App und die vollständige Lieferung der Kindereignisse durch die jeweiligen Laufzeiten bleiben ungeprüft.
