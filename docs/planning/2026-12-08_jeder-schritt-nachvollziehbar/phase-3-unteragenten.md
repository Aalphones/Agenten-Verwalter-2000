# Phase 3 — Unteragenten-Schritte mit Eingabe und Ausgabe

## Kontext

- Plan-README (Kontrakt, Konfidenz-Punkt 2 zuerst prüfen).
- `docs/decisions/042-werkzeug-details.md` (wird durch ADR 093 in einem Punkt abgelöst).
- `src-tauri/src/agents/claude/translate.rs`: `handle_assistant` (Z. ~252), `subagent_events` (Z. ~630), `handle_user` (Z. ~341, Filter bei Z. ~362), `translate_tool_use` (liefert heute `input`/`input_truncated` für den Hauptagenten), `input_text`, `head_text`/`tail_text`, `MAX_TOOL_OUTPUT_BYTES`, Deckel der Eingabe.
- `src-tauri/src/agents/event.rs`: `SubagentStep`, `ToolOutput`.
- `src-tauri/src/sessions/registry.rs`: Ereignis `SubagentStep` (Z. ~3681), `ToolOutput` (Z. ~3492), `outbox.tool_inputs`/`tool_outputs`, Schreiben in `tool_detail_rows` (Z. ~4403).
- `src-tauri/src/background/model.rs` (`SubagentStep`).
- `src/features/chat/SubagentTrail.tsx`, `src/features/chat/ToolDetail.tsx`, `src/features/chat/useToolDetail.ts`.

## AK

1. Jeder Werkzeug-Schritt in der Schrittliste eines Unteragenten mit `toolUseId` ist ein Knopf mit Chevron; aufgeklappt zeigt er „Befehl“ (Shell) bzw. „Eingabe“ (JSON) und „Ausgabe“ — dieselbe Darstellung wie `ToolDetail` beim Hauptagenten.
2. Solange das Ergebnis fehlt: „Läuft noch — die Ausgabe erscheint, sobald der Aufruf endet.“; nach dem Eintreffen lädt der Schritt beim nächsten Aufklappen bzw. nach Änderung des Unteragenten neu.
3. Alte Schritte ohne `toolUseId` bleiben reine Textzeilen wie heute.
4. Ergebnisse von Unteragenten lösen weiterhin kein `ToolFinished`, keinen Befehls-Abschluss und keinen Eintrag in `turn_sources` aus — nur das Speichern der Ausgabe ist neu.
5. ADR 093 liegt vor.

## Checkliste

- [ ] Konfidenz-Check 2 aus der README fahren; schlägt er fehl → Phase anhalten, Befund ins Report-Back, Rückfrage an den Benutzer.
- [ ] `AgentEvent::SubagentStep` um `tool_use_id: String`, `input: String`, `input_truncated: bool` erweitern; `subagent_events` füllt sie aus `ContentBlock::ToolUse { id, name, input }` mit derselben Funktion und demselben Deckel wie der Hauptagent (`input_text` + Kürzung wie in `translate_tool_use`).
- [ ] `subagent_events` merkt Shell-Aufrufe (`is_shell_tool`) in `self.shell_calls` — dazu die Funktion zur Methode machen (`&mut self`).
- [ ] `handle_user`: für `parent_tool_use_id.is_some()` je `ToolResult` nur `AgentEvent::SubagentToolOutput { tool_use_id, detail, truncated }` (neue Variante) mit derselben Kürzung wie für `ToolOutput` (Ende bei Shell, Anfang sonst) erzeugen, dann wie bisher `return events`.
- [ ] `background::model::SubagentStep` + `tool_use_id: Option<String>` (`#[serde(default)]`); `registry.rs` setzt es beim Ereignis und schiebt `(tool_use_id, input, input_truncated)` in `outbox.tool_inputs`; neue Variante schiebt in `outbox.tool_outputs`. Textschritte setzen `None`.
- [ ] `pnpm bindings`.
- [ ] `ToolDetail.tsx`: Kern in `ToolIoDetail({ sessionId, toolUseId, toolName, isRunning })` auslagern; `ToolDetail` ruft ihn mit den Werten aus `tool` auf (Phase-2-Live-Zweig bleibt in `ToolDetail`). `useToolDetail` bekommt statt `ToolState` einen `reloadKey: string` (Aufrufer übergeben `tool.state` bzw. Zahl der Schritte + Zustand des Unteragenten).
- [ ] `SubagentTrail.tsx`: Werkzeug-Schritt mit `toolUseId` als `<button aria-expanded>` mit Chevron (Muster `ToolGroup.ToolLine`); offene Schritte als lokaler `Set<string>`-State; aufgeklappt `ToolIoDetail` mit `isRunning` = Unteragent läuft und Schritt ist der letzte Werkzeug-Schritt. `title`-Hinweis „Eingabe und Ausgabe dieses Aufrufs ein-/ausblenden“.
- [ ] ADR `docs/decisions/093-unteragenten-details.md`: Kontext (ADR 042 schloss Unteragenten aus), Entscheidung (gleiche Tabelle, gleiche Deckel, keine Live-Ausgabe), Konsequenz (Datenbank wächst je Unteragenten-Aufruf um höchstens 160 KiB). In ADR 042, Konsequenzen, Satz anhängen: „Schritte von Subagenten bekommen Details mit ADR 093.“
- [ ] `docs/glossary.md`/`docs/code-map.md` nachziehen, falls `ToolIoDetail` dort eingetragen gehört (code-map listet Bauteile je Feature).
- [ ] `pnpm check` grün.

## Report-Back
