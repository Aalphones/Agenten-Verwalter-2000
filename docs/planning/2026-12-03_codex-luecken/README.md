# Codex-Lücken: Hooks bei Dateiänderungen, Aufgabenliste, unsichtbare Elemente

Unter Codex laufen die Hooks des Benutzers nur vor Shell-Befehlen, die Aufgabenliste bleibt leer, und Unteragenten, „Bild ansehen“ und „Warten“ erscheinen nicht im Chat. Alle drei Lücken sind am 2026-12-03 mit `codex-cli 0.173.0-alpha.4.1` live geprüft und schließbar.

| Phase | Inhalt | Rating | Status |
|---|---|---|---|
| 1 | [Hooks vor und nach Dateiänderungen](phase-1-edit-hooks.md) | heikel | complete |
| 2 | [Aufgabenliste einschalten](phase-2-aufgabenliste.md) | mechanisch | complete |
| 3 | [Unteragent, Bild und Warten im Chat](phase-3-chat-zeilen.md) | standard | pending |

## Belegte Grundlagen (Probe `artifacts/probe-hooks.cjs`, 2026-12-03)

- `PreToolUse` und `PostToolUse` feuern für Dateiänderungen: `tool_name: "apply_patch"`, `tool_input.command` ist der Patch-Text (`*** Begin Patch` … `*** Add File: erlaubt.txt` / `+a` … `*** End Patch`), `cwd` steht dabei.
- `permissionDecision: "deny"` im `PreToolUse` verhindert die Datei; es entsteht kein `fileChange`-Element.
- Die Hooks feuern auch für Shell-Befehle eines Unteragenten (Eingabe trägt `agent_id`, `agent_type`).
- `config.tools.update_plan = { enabled: true }` in `thread/start` bringt `update_plan` zurück, Codex meldet `turn/plan/updated`. `tools.update_plan: true` weist Codex als Konfigurationsfehler ab.
- Elemente: `subAgentActivity` (`kind`: `started`/`interacted`/`interrupted`/`completed`, `agentPath`, `agentThreadId`, `model`), `collabAgentToolCall` (`tool`, `status`), `imageView` (`path`), `sleep` (`durationMs`). Für `kind: "completed"` kam nur `item/started`.

## Finale AK

- Ein Hook des Benutzers mit Matcher `Edit|Write|MultiEdit` sperrt unter Codex eine Dateiänderung, die er unter Claude sperrt; der Grund erreicht das Modell.
- `PostToolUse`-Hooks mit diesem Matcher laufen nach jeder Dateiänderung je Datei einmal; eine `systemMessage` steht als „Hinweis des Verwalters“ im Chat.
- Eine Codex-Session führt eine Aufgabenliste, die der Verwalter wie bei Claude anzeigt.
- Start und Ende eines Unteragenten, „Bild ansehen“ und „Warten“ stehen als Werkzeug-Zeilen im Chat.
- `pnpm check` grün.

## Von mir gesetzt

- Entscheidung des Benutzers in Phase 1: Codex übernimmt Benutzer-Hooks automatisch. Für eine Projektgruppe braucht es eine Freigabe im Benutzerprofil, gebunden an Einstellungsdatei, Ereignis und Gruppeninhalt. Das gilt auch für Shell-Hooks.

- **Nicht lesbarer Patch sperrt** (nur `PreToolUse`): eine Wache, die nichts versteht, soll nicht durchwinken. Preis: ändert Codex das Patchformat, steht jede Dateiänderung, bis der Übersetzer nachzieht.
- **Eine gesperrte Datei sperrt den ganzen Patch:** Codex kann nicht teilweise ausführen.
- **Kein neues ADR:** Nachtrag in ADR 079, Abschnitt „Hooks unter Codex“.
- **Unteragenten nur als Zeilen** für Start und Ende; ihre eigenen Befehle bleiben im Chat unsichtbar (die Hooks greifen dort trotzdem).

## Bleibt offen (nicht Teil des Plans)

Eingaben an laufende Befehle (`write_stdin`) lösen laut Codex-Dokumentation keine Hooks aus; Hooks für `Read`/`Grep`/`Glob`/`Skill`/MCP haben unter Codex kein Gegenstück; erzeugte Bilder (`imageGeneration`), Bitten um zusätzliche Rechte, MCP-Formulare, Nebenfragen, PDF-Anhänge.

## Summary

## Files touched

## Commits

## Deviations from plan

## Follow-ups
