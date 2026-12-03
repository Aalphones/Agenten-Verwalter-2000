# Phase 3 — Unteragent, Bild und Warten im Chat

## Kontext

`src-tauri/src/codex/items.rs` (`started`, `completed`, `SILENT_TYPES`, `tool_calls`/`tool_use`/`tool_result`), `src-tauri/src/codex/session.rs` (`item_started`, `item_completed`, Filter auf die eigene `threadId`). Schema bei Bedarf: `codex.exe app-server generate-json-schema --experimental --out <Scratchpad>`.

## Kontrakt

| Element | Beginn | Ende |
|---|---|---|
| `subAgentActivity` | `item/started`: Aufruf `Agent` `{description: "<agentPath>: <gestartet\|nachgefragt\|abgebrochen\|fertig>", model}` samt sofortigem Ergebnis mit demselben Text | nichts (`kind: "completed"` kommt ohne `item/completed`) |
| `collabAgentToolCall` | still | still |
| `imageView` | nichts | Aufruf `Read` `{file_path: path}` samt Ergebnis „Bild angesehen.“ |
| `sleep` | Aufruf `Sleep` `{description: "Warten, <n> s"}` | Ergebnis „Gewartet.“ |

## AK

- Probe mit gebautem Übersetzer: ein Unteragent (Start und Ende), ein angesehenes Bild und eine Pause erscheinen je als Werkzeug-Zeile mit Ergebnis; keine Zeile bleibt dauerhaft „läuft“.
- stderr meldet für diese vier Typen kein „Element von Codex noch nicht übersetzt“.
- Die Ausgabe läuft durch `translate-probe` ohne `Unknown`; die Oberfläche behandelt `Agent` ohne weitere Unteragent-Meldungen nicht als laufenden Unteragenten (in `src-tauri/src/agents/claude/translate.rs` und im Chat-Rendering nachsehen; tut sie es doch, heißt die Zeile `Subagent`).

## Checkliste

- [ ] `items.rs` nach Kontrakt.
- [ ] Probe nach AK.
- [ ] Doku: `codex-app-server.md` „Benutzte Benachrichtigungen“, ADR 031 „Werkzeug-Aktivität“ (Nachtrag).
- [ ] `pnpm check` grün.

## Report-Back
