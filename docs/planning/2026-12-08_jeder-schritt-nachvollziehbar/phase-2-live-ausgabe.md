# Phase 2 — Laufende Befehle live im aufgeklappten Aufruf

## Kontext

- Plan-README.
- `src/features/background/useItemOutput.ts` (Abfragetakt, `isPolling`), `src/features/chat/ToolDetail.tsx` (`renderOutput`, `STILL_RUNNING`), `src/features/chat/BackgroundDetail.tsx` (`Ausgabe live`-Hinweis nur für `kind !== 'command'`).
- Woher der Chat die Hintergrund-Einträge einer Session bekommt: `BackgroundLine` wird mit `item` gerendert — die aufrufende Stelle per Grep `BackgroundLine` finden und dieselbe Quelle (Store bzw. Hook) in `ToolDetail` nutzen.
- `src-tauri/src/sessions/registry.rs::background_output` (Z. ~2304): liest bei laufendem Befehl mit `output_file` bereits die Datei — Rust bleibt in dieser Phase unverändert.

## AK

1. Laufender Vordergrundbefehl (Bash/PowerShell) aufgeklappt in der Werkzeug-Zeile: Block „Befehl“ wie heute, darunter „Ausgabe“ mit dem bisherigen Ende der Ausgabe, alle 2 s erneuert, scrollt am Ende mit (`OutputPane` mit `followsEnd`).
2. Ohne passenden Hintergrund-Eintrag oder ohne Datei: weiter „Läuft noch — die Ausgabe erscheint, sobald der Aufruf endet.“
3. Aufgeklappter laufender Befehl in `BackgroundDetail` zeigt ebenfalls alle 2 s die neue Ausgabe und den Hinweis „Ausgabe live“.
4. Nach dem Ende lädt `ToolDetail` einmal die gespeicherte Ausgabe (Verhalten wie heute).

## Checkliste

- [ ] `useItemOutput`: `isPolling = (kind === 'process' || kind === 'command') && state === 'running'`.
- [ ] `BackgroundDetail.tsx`: Bedingung für „Ausgabe live“ auf `isRunning && !isSubagent`.
- [ ] `ToolDetail.tsx`: bei `tool.state === 'running'` und Shell-Werkzeug den Hintergrund-Eintrag mit `toolUseId === tool.toolUseId` suchen; gefunden → `useItemOutput(sessionId, item)` und `<OutputPane text notice followsEnd />` wie in `BackgroundDetail.renderOutput` (Hinweistext über `outputNotice`). Hook-Regel beachten: `useItemOutput` immer aufrufen, mit `null`, wenn nichts passt.
- [ ] `pnpm check` grün.

## Report-Back
