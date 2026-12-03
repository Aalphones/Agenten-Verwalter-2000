# Codex-Lücken: Hooks bei Dateiänderungen, Aufgabenliste, unsichtbare Elemente

Unter Codex laufen die Hooks des Benutzers nur vor Shell-Befehlen, die Aufgabenliste bleibt leer, und Unteragenten, „Bild ansehen“ und „Warten“ erscheinen nicht im Chat. Alle drei Lücken sind am 2026-12-03 mit `codex-cli 0.173.0-alpha.4.1` live geprüft und schließbar.

| Phase | Inhalt | Rating | Status |
|---|---|---|---|
| 1 | [Hooks vor und nach Dateiänderungen](phase-1-edit-hooks.md) | heikel | complete |
| 2 | [Aufgabenliste einschalten](phase-2-aufgabenliste.md) | mechanisch | complete |
| 3 | [Unteragent, Bild und Warten im Chat](phase-3-chat-zeilen.md) | standard | complete |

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

Abgeschlossen am 2026-12-03, alle drei Phasen. Unter Codex laufen die Datei-Hooks des Benutzers jetzt vor und nach jeder Dateiänderung (Projekt-Hooks nach Freigabe), die Aufgabenliste ist wieder da, und Unteragent, angesehenes Bild und Pause erscheinen als Werkzeug-Zeilen. Per Prüfkette und Proben belegt; Aufgabenliste und neue Zeilen sind in der laufenden App nicht angesehen.

## Files touched

`src-tauri/src/codex/` (u. a. `hook_adapter.rs`, `hook_registration.rs`, `items.rs`, `session.rs`), `docs/decisions/031-codex.md`, ADR 079, `docs/knowledge/codex-app-server.md`.

## Commits

`1a786b9` Plan, `7c715af` Datei-Hooks, `f686270` Aufgabenliste, `e204560` Chat-Zeilen.

## Deviations from plan

Phase 1: Codex übernimmt Benutzer-Hooks automatisch, Projekt-Hooks erst nach Freigabe (siehe „Von mir gesetzt“). Phase 3: keine. Release: `v0.87.0` stand kurz auf dem falschen Commit (`b3257c9`, Version 0.86.0), der Lauf brach an der Versionsprüfung ab; auf Anweisung des Benutzers gelöscht und auf `6a51742` neu gesetzt.

## Follow-ups

- Unter Codex nennt die Rückfrage zu einem Shell-Befehl den Agenten „Claude“ („Claude möchte Bash ausführen …“), beim Probelauf mit Unteragent gesehen; nur Beschriftung, nicht behoben.
- Codex meldet eine Benachrichtigung `warning`, die der Übersetzer nicht kennt und nur auf stderr nennt.
- Die Punkte unter „Bleibt offen“.
