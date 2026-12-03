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

- [x] `items.rs` nach Kontrakt.
- [x] Probe nach AK.
- [x] Doku: `codex-app-server.md` „Benutzte Benachrichtigungen“, ADR 031 „Werkzeug-Aktivität“ (Nachtrag).
- [x] `pnpm check` grün.

## Report-Back

Status: complete (2026-12-03). Umgesetzt nach Kontrakt in `src-tauri/src/codex/items.rs`; die Zeile heißt `Agent`, weil die Oberfläche einen Aufruf ohne `task_started` nicht als laufenden Unteragenten führt. Probe mit gebautem Übersetzer gegen `codex-cli 0.173.0-alpha.4.1`: `Agent` „/root/echo: gestartet“ und „/root/echo: fertig“, `Read` des Bildes mit „Bild angesehen.“, `Sleep` „Warten, 2 s“ mit „Gewartet.“, jede Zeile mit Ergebnis, Turn erfolgreich. Auf stderr nur „Benachrichtigung von Codex noch nicht übersetzt: warning“, keiner der vier Elementtypen. `translate-probe`: `Unknown: 0`. Prüfkette grün. In der laufenden App nicht angesehen.
