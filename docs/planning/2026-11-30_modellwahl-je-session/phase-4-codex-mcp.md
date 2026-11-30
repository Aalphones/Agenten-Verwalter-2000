# Phase 4 — MCP-Server für Codex

## Kontext

Lesen: [README.md](README.md) (Konfidenz: Probe vom 30.11.2026, „Von mir gesetzt“: Freigaben für MCP-Aufrufe), `docs/decisions/046-mcp-zugang.md` (Abschnitt Codex: bekannte Lücke), `docs/decisions/070-mcp-server-verwalten.md`, `docs/decisions/073-review-bericht.md` (Bericht-Anweisung für Stationen), `docs/knowledge/codex-app-server.md`. Code: `src-tauri/src/codex/session.rs` (`open_thread`, `handle_control`, `handle_request`, `handle_notification`, Liste der still überlesenen Benachrichtigungen um Zeile 46), `src-tauri/src/codex/approvals.rs` (`ask`, Rückfragen als `can_use_tool`), `src-tauri/src/codex/items.rs` (`mcpToolCall` → `mcp__<Server>__<Werkzeug>`), `src-tauri/src/standalone/mcp/config.rs` (`load`, `Transport`, `ServerConfig`, `disabled`), `standalone/mcp/mod.rs` (`status` — Format der Antwort auf `mcp_status`), `standalone/settings.rs` (`files`), `src-tauri/src/agents/claude/process.rs` (`common_args`: `artifacts_prompt`, `report_prompt`, `--mcp-config`), `src-tauri/src/sessions/registry.rs` (`start_process`: `process_mcp_fingerprint`, `lean_tools`, `report`). Werkzeug: [artifacts/codex-probe.cjs](artifacts/codex-probe.cjs).

Fehlerklassen geprüft (Vault: `protokolle/mcp` „Server nach altem Schema gebaut“): Codex 0.169 verbindet sich mit dem Zugang des Verwalters (Probe 30.11.2026, „ready“) — Prüfpunkt: nach einem Codex-Update die Probe aus der Checkliste wiederholen, bevor Befunde dem Verwalter zugeschrieben werden.

**Was heute passiert (verstanden):** Der Verwalter gibt auch dem Übersetzer `--mcp-config` mit, der wertet es aber nicht aus; Codex kennt nur Server aus `~/.codex/config.toml` (dort steht keiner). `mcpServer/elicitation/request` beantwortet der Übersetzer mit „nicht unterstützt“, was Codex als Ablehnung des Aufrufs wertet. Die Anleitung für den Review-Bericht und der Hinweis auf die Werkzeuge des Verwalters gehen nur an Claude-Stationen; der MCP-Fingerabdruck (Neustart bei geänderter Konfiguration) fehlt für Codex.

## Akzeptanzkriterien

- `thread/start` und `thread/resume` tragen `config.mcp_servers` mit allen Servern, die `standalone::mcp::config::load` für denselben Arbeitsordner, dieselben `--mcp-config`-Dateien und dieselben Einstellungsdateien liefert, ohne ausgeschaltete; stdio als `{ command, args, env }`, HTTP als `{ url, http_headers }`; `Transport::Unsupported` fehlt.
- `mcpServer/elicitation/request` mit `_meta.codex_approval_kind = "mcp_tool_call"`: Server `verwalter` → `{ "action": "accept", "content": {} }` ohne Rückfrage; Modus Auto → ebenso; sonst Rückfrage-Karte `can_use_tool` mit Werkzeugname `mcp__<Server>__<tool_name>`; Erlauben → `accept`, Ablehnen → `{ "action": "decline" }`. Andere Elicitations → `{ "action": "decline" }`.
- `mcp_status` antwortet im Format von `standalone::mcp::McpServers::status` mit Name, `public_config` und Zustand aus `mcpServer/startupStatus/updated` (`starting` → `pending`, `ready` → `connected`, Fehler → `failed` mit Text); `mcp_toggle`/`mcp_reconnect` antworten mit dem Fehlersatz „In Codex nicht verfügbar.“
- Codex-Sessions haben einen MCP-Fingerabdruck; eine geänderte Konfiguration startet einen ruhenden Codex-Agenten neu wie bei Claude.
- Codex-Stationen bekommen den Hinweis auf die Werkzeuge des Verwalters (`artifacts_prompt`) und bei eingeschaltetem Review-Bericht dessen Anleitung; die schlanke Werkzeugliste bleibt Claude-Stationen vorbehalten.
- Probe stdio (Konfidenz): `codex-probe.cjs --config <Datei mit einem stdio-Server aus ~/.claude.json im Format { "mcp_servers": { … } }>` zeigt „ready“ für diesen Server; Ergebnis im Report-Back. Schlägt sie fehl: Befund in `FINDINGS.md`, stdio-Server werden dann nicht übergeben, ADR 079 nennt die Lücke.
- `pnpm check` grün.

## Checkliste

- [ ] `src-tauri/src/codex/mcp.rs` (neu): `pub fn servers_config(home: &Path, cwd: &Path, args: &AgentArgs) -> Option<Value>` — ruft `standalone::mcp::config::load(home, cwd, &args.mcp_configs, &standalone::settings::files(home, cwd, &args.add_dirs))`, filtert `config::disabled(cwd)`, baut das Objekt für `mcp_servers`; `None` ohne Server. Status-Speicher `McpStatus { servers: Vec<(ServerConfig-Name, public_config, Zustand, Fehler)> }` mit `fn update(&mut self, params: &Value)` und `fn reply(&self) -> Value`.
- [ ] `codex/session.rs` `open_thread`: in beiden Zweigen `params["config"] = json!({ "mcp_servers": … })`, wenn `servers_config` etwas liefert. `handle_notification`: `mcpServer/startupStatus/updated` aus der still überlesenen Liste nehmen und in `McpStatus` schreiben. `handle_control`: Zweige `mcp_status`, `mcp_toggle`, `mcp_reconnect` nach AK.
- [ ] `codex/approvals.rs`: Methode `mcpServer/elicitation/request` erkennen (`_meta.codex_approval_kind == "mcp_tool_call"`, `serverName`, `_meta.tool_name`); Antwortformen `accept`/`decline` nach AK; die Rückfrage nutzt den vorhandenen Weg wie bei Befehlen (Eingabe: Argumente aus `params`, falls vorhanden, sonst `{}`). Die Entscheidung „verwalter oder Auto → sofort annehmen“ trifft `handle_request` vor `approvals.ask` (Muster: Zweig für `Mode::Plan` dort).
- [ ] `agents/claude/process.rs`: `artifacts_prompt(…, opts.verwalter_mcp.is_some())` ohne `&& opts.codex_exe.is_none()`; Bericht-Anleitung unter `opts.report && opts.verwalter_mcp.is_some()` (ohne `lean_tools`).
- [ ] `sessions/registry.rs` `start_process`: `report` = Station und (Claude ohne lokales Backend oder Codex) und `report_enabled`; `process_mcp_fingerprint` auch für Codex berechnen (Bedingung `codex_exe.is_some()` entfernen; `mcp::apply_disabled_everywhere` bleibt nur für Claude, wenn es Claude-Dateien schreibt — vorher lesen und im Report-Back festhalten).
- [ ] stdio-Probe nach AK fahren (Server aus `~/.claude.json`, Schlüssel und Umgebungswerte nie ausgeben).
- [ ] ADR 079 Abschnitt „MCP unter Codex“ (Probe 30.11.2026, Freigaberegel, stdio-Ergebnis); ADR 046 Zeile „Codex-Lücke geschlossen durch ADR 079“. `docs/knowledge/codex-app-server.md`: `config.mcp_servers`, `mcpServer/startupStatus/updated`, `mcpServer/elicitation/request` mit `_meta.codex_approval_kind`, Antwort `{ action, content }`, `approvalPolicy: never` lehnt MCP-Aufrufe ab. `docs/code-map.md` Zeile Codex um `mcp`.
- [ ] `pnpm check` grün.

## Report-Back
