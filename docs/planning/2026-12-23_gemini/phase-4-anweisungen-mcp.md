# Phase 4 — Anweisungen, Skills und MCP-Server

## Kontext

- [artifacts/agy-acp-messung.md](artifacts/agy-acp-messung.md), Abschnitte „Methoden“ und „Anweisungen und Hooks“.
- ADR 079, Abschnitte „Anweisungspaket für Codex“ und „MCP unter Codex“.
- `translator/instructions.rs`, `translator/mcp.rs` (Phase 2), `codex/instructions.rs`, `agents/claude/process.rs`, `sessions/registry/mcp.rs`, `mcp/config_files.rs`.

## Entscheidungen

- **Paket:** Ausgabestil, Skill-Liste, `CLAUDE.md` samt Einbindungen, Hinweis zu den Werkzeugen, Zusatz des Verwalters; es geht als `_meta.antigravity.systemPrompt.append`. Die `AGENTS.md` der Repositories fehlt darin, weil `agy` sie aus den Zusatzordnern selbst lädt. Ist eine größer als 24 000 Bytes, steht im Paket „Lies <Pfad> ganz, sie wird gekürzt geladen.“
- **Fortsetzen:** Der Übersetzer merkt sich den Hash des Pakets in der Sitzungsdatei. Gleich → `session/resume` ohne Zusatz. Anders → das neue Paket mit der Kopfzeile „Diese Vorgaben ersetzen alle früheren Vorgaben des Verwalters in dieser Session.“, weil `agy` den alten Text behält. Scratchpad-Pfad und Artefakte-Ordner bleiben je Session gleich und ändern den Hash nicht von selbst.
- **Hinweis zu den Werkzeugen** (englisch wie `TOOLS_NOTE`): Read → `read_file`, Edit → `edit_file`, Write → `write_file`, Bash → `run_command` (Windows PowerShell 5.1), `AskUserQuestion` → `ask_question`, `TodoWrite` entfällt, Skills als Datei lesen.
- **`/name`** geht wie bei Codex immer als gerenderter Text.
- **MCP-Server** in ACP-Schreibweise: stdio `{ name, command, args, env: [{ name, value }] }`, HTTP `{ type: "http", name, url, headers: [{ name, value }] }`. SSE und nicht übersetzbare Server fehlen und stehen in `/mcp` als fehlgeschlagen mit Grund.
- **`eagerMcpServers: ["verwalter"]`:** Ohne den Eintrag muss der Agent erst eine Beschreibungsdatei lesen, bevor er ein Werkzeug des Verwalters nutzt. Andere Server bleiben beim sparsamen Weg.
- **Stand in `/mcp`:** `agy` meldet keinen. Eingeschaltete Server stehen auf `pending`, nach dem ersten erfolgreichen Werkzeugaufruf auf `connected`. Neu verbinden, Anmelden und Umschalten zur Laufzeit antworten mit „In Gemini nicht verfügbar.“; Schalten geht wie bei Codex über die Aus-Liste und einen Neustart mit der nächsten Nachricht.

## Abnahmekriterien

1. `codex-instructions-probe` bekommt `--agent codex|gemini` (Vorgabe `codex`) und druckt für Gemini das Paket ohne `AGENTS.md`-Abschnitt.
2. Mit `gemini-probe` belegt: Der Agent nennt den Namen des Ausgabestils und einen Satz aus der `AGENTS.md` eines Zusatzordners; nach dem Fortsetzen mit unverändertem Paket geht laut Mitschnitt kein Zusatz hinaus.
3. Ein stdio- und ein HTTP-Testserver beantworten je einen Aufruf; der stdio-Server bekommt seine Umgebungsvariablen.
4. Ein Server `verwalter` aus der `.mcp.json` eines Repositories ersetzt den Zugang des Verwalters nicht.
5. Zugangsdaten aus `env` und Headern erscheinen weder in der Ausgabe noch in stderr.

## Checkliste

- [ ] `gemini/instructions.rs`, `gemini/mcp.rs`; Umgebungsvariablen aus dem Kontrakt in `process.rs` setzen oder entfernen.
- [ ] MCP-Fingerabdruck und Aus-Listen in `registry/mcp.rs` für jede Übersetzer-Betriebsart.
- [ ] Probe erweitern, Zeile in `docs/probes.md` nachziehen.
- [ ] `docs/knowledge/agy-acp.md` um die neuen Messwerte ergänzen; ADR 103 um „Anweisungen und MCP“.
- [ ] `scripts/check.ps1`.

## Report-Back
