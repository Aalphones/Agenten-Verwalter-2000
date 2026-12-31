# Phase 6 — Anmeldung für Codex, Gemini, Claude und die Befehle

Komplexität: standard

## Kontext

Phase 5 liefert `crate::mcp::oauth`. Jetzt nutzen es die Übersetzer für Codex und Gemini, und die Oberfläche bekommt die Befehle. Claude meldet sich weiter selbst an (ADR 024: Steueranfrage `mcp_authenticate` beim laufenden Agenten).

Lesen: `src-tauri/src/translator/mcp.rs`, `src-tauri/src/{codex,gemini}/mcp.rs`, `src-tauri/src/{codex,gemini}/session.rs` (Zweige `McpReconnect`, `McpAuthenticate`), `src-tauri/src/sessions/registry/mcp.rs`, `src-tauri/src/sessions/registry.rs` (Vergleich von `process_mcp_fingerprint` beim Senden), `src-tauri/src/mcp/{config_files,model,probe}.rs`, `src-tauri/src/commands/mcp.rs`, `src-tauri/src/agents/claude/locate.rs` (`find_claude`), `src-tauri/src/lib.rs`.

## Abnahmekriterien

1. Codex und Gemini bekommen für jeden eingeschalteten HTTP-Server ohne eigenen `Authorization`-Header und mit Anmeldung `Authorization: Bearer …`; Fehlertexte schwärzen den Wert wie andere Header.
2. Nach An- oder Abmelden oder erneuertem Token startet ein ruhender Codex- oder Gemini-Agent vor der nächsten Nachricht neu. Läuft das Token in weniger als 5 Minuten ab, wird es vorher erneuert. Netzaufrufe geschehen nie unter der Session-Sperre.
3. Ein laufender Autark-Agent verbindet den Server nach der Anmeldung sofort neu.
4. „Neu verbinden“ bei einem laufenden Gemini-Agenten sorgt für einen Neustart mit der nächsten Nachricht statt eines Fehlers.
5. Die Befehle und Typen aus dem Kontrakt existieren. `mcp_login` blockiert den Haupt-Thread nicht, öffnet nur Adressen, die die Regel aus Phase 5 Schritt 1 erfüllen, und lässt sich mit `mcp_login_cancel` abbrechen; es läuft höchstens eine Anmeldung gleichzeitig.
6. `mcp_claude_login` startet bei laufendem Claude-Agenten die vorhandene Steueranfrage; sonst `claude mcp login -- <Name>` in einem eigenen Konsolenfenster, Arbeitsordner bei einem Server aus einer Repository-`.mcp.json` das Repository, sonst der Workspace. Nach dem Ende wird `mcp://changed` gesendet.
7. Speichern eines Servers schreibt `oauth.clientId`, `oauth.callbackPort`, `oauth.scopes` nur, wenn gesetzt, und lässt unbekannte Felder des Eintrags stehen.
8. Der Hinweis „Konfiguration geändert“ erscheint bei Codex und Gemini nur noch nach einer echten Änderung.

## Checkliste

- [x] `translator/mcp.rs` `McpStatus::load`: den Header nach dem Laden in die `ServerConfig` einsetzen (dann greifen `codex_entry`, Gemini-Einträge und `redacted` unverändert).
- [x] `sessions/registry/mcp.rs` `mcp_fingerprint`: bei `with_off_lists` zusätzlich `oauth::stamp(url)` je eingeschaltetem HTTP-Server einrechnen (`LoadedConfig::http_urls()`).
- [x] AK 8: `mcp_config()` vergleicht mit derselben Berechnung, mit der der Prozess gestartet wurde (`with_off_lists` nach `state.process_mode.translator()`); dafür den Modus unter der Sperre lesen, dann entsperren, rechnen, erneut sperren. Ohne Erneuern von Token (dort nur `issued_at` lesen).
- [x] `reconnect_mcp`: bei `process_mode == Gemini` `process_mcp_fingerprint = Some(0)` setzen, `mcp://changed` senden, `true`.
- [x] `mcp/model.rs` und `config_files.rs`: Typen aus dem Kontrakt, `auth` (Header `Authorization` → `token`; `oauth`-Feld oder vorhandene Anmeldung → `oauth`; sonst `none`), `login` aus `oauth::state`, Schreiben des `oauth`-Felds (AK 7).
- [x] `mcp/probe.rs`: `needs_login`.
- [x] `commands/mcp.rs`, `lib.rs`: die vier Befehle; `mcp_login` in `spawn_blocking`, Adresse öffnen wie bei `outbox.open_urls` (Öffner-Plugin), Abbruch-Flag im verwalteten Zustand.
- [x] `mcp_claude_login`: Programm über `find_claude()` (fehlt es → `claudeNotFound`), unter Windows `creation_flags(CREATE_NEW_CONSOLE)`, Warten in eigenem Thread.
- [x] Prüfen: in einem Ordner unter dem Scratchpad mit gesetzter Umgebungsvariable `CLAUDE_CONFIG_DIR` einen Eintrag mit allen drei `oauth`-Feldern anlegen und `claude mcp get <name>` ausführen; Ergebnis im Report-Back. Die echte Konfiguration bleibt unberührt.
- [x] `pnpm bindings`, `scripts/check.ps1` grün, Code-Map, Commit, `scripts/phase-done.ps1 … -Phase 6`.

## Report-Back

- Codex und Gemini bekommen gespeicherte Bearer-Token beim Prozessstart für eingeschaltete HTTP-Server ohne eigenen Authorization-Header. Der Verwalter prüft vor dem Senden, ob Token zu erneuern sind. Nach einer Änderung startet der ruhende Prozess neu. Die Konfigurationsansicht vergleicht denselben Stand ohne Token-Erneuerung. Bei Gemini merkt „Neu verbinden“ einen Neustart vor.
- Die vier Tauri-Befehle und ihre TypeScript-Aufrufe sind vorhanden. Die gemeinsame Anmeldung läuft einzeln und abbrechbar im Hintergrund. Laufende Autark-Prozesse verbinden bereits geladene Server mit derselben Adresse nach dem An- oder Abmelden neu. Claude nutzt seine Steueranfrage oder ein separates Konsolenfenster.
- Ein gespeicherter OAuth-Eintrag erhält die gesetzten Felder `clientId`, `callbackPort` und `scopes`. Unbekannte Felder bleiben beim Bearbeiten erhalten. Der Verbindungstest meldet, wenn eine Anmeldung nötig ist.
- `pnpm bindings` und `scripts/check.ps1` bestanden. Die Prüfkette meldete `exit 0`. Claude Code 2.1.358 akzeptierte in einem isolierten Ordner mit eigenem `CLAUDE_CONFIG_DIR` einen HTTP-Eintrag mit allen drei Feldern. `claude mcp get oauth-phase-six` endete mit Exit-Code 0 und zeigte Client-ID und Rückruf-Port an. Ob Claude den Wert von `scopes` bei der Anmeldung verwendet, bleibt ungeprüft.
- Umsetzung und Referenzdokumentation stehen in `45656c39` auf `origin/main`.
- 🟡 Anmeldung mit echtem Konto und Neustarts wurden in der laufenden App nicht erprobt. Phase 7 bindet die Aktionen im Dialog ein.
