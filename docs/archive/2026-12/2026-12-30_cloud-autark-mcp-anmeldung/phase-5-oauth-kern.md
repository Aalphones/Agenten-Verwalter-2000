# Phase 5 — OAuth-Anmeldung: Kern und Autark

Komplexität: heikel. Token-Ablage, Erneuerung aus mehreren Prozessen gleichzeitig (Kern, Autark-Prozess, Übersetzer) und der Schutz des Rückrufs hängen zusammen; ein Fehler gibt Token preis oder macht Anmeldungen unbrauchbar.

## Kontext

Der eigene MCP-Client meldet bei HTTP 401/403 heute nur, dass OAuth fehlt. Er bekommt die Anmeldung nach der MCP-Autorisierungsspezifikation 2026-07-28 (https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization — vor dem Bauen lesen).

Lesen: `src-tauri/src/standalone/mcp/{client,config,mod}.rs`, `src-tauri/src/providers/credentials.rs`, `src-tauri/src/standalone/mod.rs` (`home_dir`), `src-tauri/src/filesystem/workspace.rs` (`DATA_DIR_NAME`), `src-tauri/src/mcp/probe.rs`, `src-tauri/examples/mcp-probe.rs`, `docs/conventions/rust.md`, `docs/decisions/070-*.md`.

## Ablauf der Anmeldung

1. Adresse prüfen: `https`, oder `http` nur bei `localhost`, `127.0.0.1`, `[::1]`. Fragment entfernen; diese Zeichenkette ist Schlüssel der Ablage und der Parameter `resource`.
2. `initialize` ohne Token an den Server senden und `WWW-Authenticate` lesen: `resource_metadata` und `scope`.
3. Protected-Resource-Metadata: die Adresse aus dem Header; sonst `<Ursprung>/.well-known/oauth-protected-resource<Pfad>`, dann ohne Pfad. Die Adresse aus dem Header muss denselben Ursprung wie der Server haben; ein `resource`-Feld in den Metadaten ebenfalls. `authorization_servers[0]` ist der Aussteller; ohne Metadaten ist es der Ursprung des Servers.
4. Metadaten des Ausstellers: mit Pfad `/.well-known/oauth-authorization-server<Pfad>`, `/.well-known/openid-configuration<Pfad>`, `<Pfad>/.well-known/openid-configuration`; ohne Pfad die ersten beiden. `issuer` muss exakt dem Aussteller entsprechen. `authorization_endpoint` und `token_endpoint` müssen die Regel aus 1 erfüllen. Fehlt `S256` in `code_challenge_methods_supported` (oder das Feld), abbrechen.
5. Scopes: eigene aus den Einstellungen; sonst `scope` aus der 401-Antwort; sonst `scopes_supported` der Resource-Metadata; sonst keine. Steht `offline_access` in `scopes_supported` des Ausstellers, anhängen.
6. Rückruf: TCP-Listener auf `127.0.0.1` und, wenn möglich, `[::1]` mit demselben Port. Port: der eingestellte; bei eigener Client-ID ohne Angabe 33418; sonst ein freier. `redirect_uri` = `http://localhost:<Port>/callback`.
7. Client: eigene Client-ID; sonst automatische Registrierung an `registration_endpoint` (`application_type: "native"`, `grant_types: ["authorization_code","refresh_token"]`, `response_types: ["code"]`, `token_endpoint_auth_method: "none"`, `client_name: "Agenten Verwalter"`, `redirect_uris`); liefert sie ein Secret, speichern und im Formularkörper mitsenden. Ohne beides: „Dieser Server erlaubt keine automatische Anmeldung. Trage unter „Erweitert“ eine Client-ID ein.“
8. PKCE: `code_verifier` = base64url ohne Padding aus zwei UUID-v4 (32 Bytes), `code_challenge` = base64url(SHA-256). `state` = eine weitere UUID v4. `open` bekommt die Autorisierungs-Adresse.
9. Rückruf höchstens 5 Minuten abwarten, `cancel` regelmäßig prüfen. Nur `GET /callback`. Zuerst `state` vergleichen; fremde Anfragen mit 400 beantworten und weiter warten. Dann `iss`: vorhanden → exakter Zeichenvergleich mit dem Aussteller; fehlt es, obwohl `authorization_response_iss_parameter_supported` wahr ist → Abbruch. Erst danach `error` oder `code` auswerten. Antwortseite: „Anmeldung abgeschlossen. Du kannst dieses Fenster schließen.“ (bzw. „Anmeldung fehlgeschlagen.“).
10. Token holen (`application/x-www-form-urlencoded`): `grant_type=authorization_code`, `code`, `redirect_uri`, `client_id`, `code_verifier`, `resource`.

## Ablage und Erneuerung

- Datensatz (JSON): `server_url`, `issuer`, `token_endpoint`, `revocation_endpoint`, `client_id`, `client_secret`, `access_token`, `refresh_token`, `expires_at` (Unix-Sekunden, optional), `issued_at` (Unix-Millisekunden).
- Ablage im Windows-Anmeldespeicher unter `Verwalter/Mcp/<sha256-hex der Adresse>`. Ein Eintrag fasst höchstens 2560 Bytes: Teile zu höchstens 2400 Bytes unter `…/<Generation>/<i>`, der Kopf-Eintrag nennt Generation und Anzahl. Neue Teile zuerst schreiben, dann den Kopf, dann die alte Generation löschen.
- Jedes Schreiben und Erneuern unter einer Dateisperre `<Benutzerordner>/.verwalter/locks/mcp-<sha256>.lock` (`std::fs::File::lock`). Nach dem Sperren den Datensatz neu lesen: hat ein anderer Prozess schon erneuert, dessen Token nehmen.
- Erneuern: `grant_type=refresh_token`, `refresh_token`, `client_id`, `resource`, ggf. Secret. Neues `refresh_token` ersetzt das alte, fehlt es, bleibt das alte. `invalid_grant` → Datensatz löschen. Netzfehler oder 5xx → Datensatz behalten, das alte Token zurückgeben.
- Abmelden: nennt der Aussteller `revocation_endpoint`, das Refresh-Token (sonst Access-Token) dort widerrufen → `Revoked`; sonst oder bei Fehler `LocalOnly`. Der Datensatz wird in jedem Fall gelöscht.

## Abnahmekriterien

1. Das Modul `crate::mcp::oauth` stellt die Funktionen aus dem Kontrakt bereit und setzt den Ablauf oben um. Außerhalb von Windows meldet `login` „Die Anmeldung gibt es nur unter Windows.“.
2. Kein Token, Code, Verifier oder Secret erscheint in Fehlermeldungen, `log_line`, `eprintln` oder Debug-Ausgaben; Fehler nennen Status, `error` und `error_description`. Die Typen mit Geheimnissen leiten kein `Debug` ab.
3. Anfragen an Token- und Widerrufs-Adresse folgen keiner Weiterleitung. Anfragen an den MCP-Server, die ein Token aus der Anmeldung tragen, ebenfalls nicht.
4. Autark: Ein HTTP-Server ohne eigenen `Authorization`-Header bekommt das Token der Anmeldung bei jeder Anfrage. Bei 401 wird einmal erneuert und wiederholt. Bleibt es bei 401 (oder 403 mit `insufficient_scope`), meldet der Server den Status `needs-auth`. Ein eigener `Authorization`-Header aus der Konfiguration hat Vorrang.
5. `mcp-probe discover <URL>` nennt Aussteller, Endpunkte, Registrierung ja/nein und Scopes, ohne etwas zu registrieren; `login <URL> [--print-url] [--client-id <id>] [--port <n>]` und `logout <URL>` führen den Ablauf aus und geben nie ein Token aus.

## Checkliste

- [x] Die Windows-Aufrufe aus `providers/credentials.rs` in ein neues Modul `src-tauri/src/credential_store.rs` ziehen (`write/read/delete` für Ziel und Bytes, ohne Namensprüfung); `providers/credentials.rs` behält Prüfung und Fehlertypen und benutzt es. Eigener Commit ohne Verhaltensänderung.
- [x] `src-tauri/src/mcp/oauth/{mod,store,discovery,flow}.rs`; Zeitgrenze je HTTP-Anfrage 10 s.
- [x] `standalone/mcp/config.rs`: Feld `oauth` eines HTTP-Eintrags als `OauthSettings` in `Transport::Http` lesen; `public_config()` bleibt ohne Geheimnisse.
- [x] `standalone/mcp/client.rs`: AK 4 in `HttpPost::response` (auch für Benachrichtigungen); `OAUTH_UNSUPPORTED` wird `LOGIN_REQUIRED` = „Der Server verlangt eine Anmeldung.“.
- [x] `standalone/mcp/mod.rs`: Zustand `NeedsAuth` → Status `needs-auth` (Zuordnung in `McpServerStatus::from_cli` gibt es schon).
- [x] `mcp/probe.rs` auf `LOGIN_REQUIRED` umstellen (Text „Der Server verlangt eine Anmeldung.“).
- [x] `examples/mcp-probe.rs`: die drei Unterbefehle (AK 5); `docs/probes.md` nachziehen.
- [x] Einmalprüfung: ein kleines Python-Skript im Scratchpad (nicht ins Repo) spielt MCP-Server, Aussteller, Registrierung und Token-Endpunkt auf `localhost`; `mcp-probe login --print-url` gegen es, der Rückruf per `curl -L` auf die ausgegebene Adresse. Belegen: Anmeldung gelingt, abgelaufenes Token wird erneuert und rotiert, falsches `state` wird abgewiesen, `logout` löscht die Einträge. Zusätzlich `mcp-probe discover` gegen einen öffentlichen OAuth-fähigen MCP-Server (nur lesend). Ergebnis im Report-Back.
- [x] `docs/decisions/109-mcp-anmeldung-im-verwalter.md` (10 Zeilen), Code-Map, Glossar.
- [x] `scripts/check.ps1` grün, `cargo check --release`, Commit, `scripts/phase-done.ps1 … -Phase 5`.

## Report-Back

- Der Kern und Autark teilen die Anmeldung je Server-Adresse. Der Windows-Zugriff wurde separat ausgelagert (`0a9d56a0`). Die OAuth-Implementierung, die Einbindung in Autark und die Probe stehen in `bd5aa0fa`. Beide Commits liegen auf `origin/main`.
- Die lokale Attrappe prüfte mit `mcp-probe login --print-url` und `curl -L` die automatische Registrierung, PKCE, den Ressourcenparameter und den Rückruf. Fremdes `state` ergab HTTP 400, danach gelang die Anmeldung. Fehlendes vorgeschriebenes oder abweichendes `iss` verhinderte den Tokenabruf. Eigene Client-ID mit festem Port, die Suche am Ursprung und OpenID mit Ausstellerpfad funktionierten ebenfalls.
- Vier parallele `mcp-probe connect`-Prozesse erneuerten das abgelaufene Token genau einmal. Ein 401 bei `notifications/initialized` führte zu einer zweiten Erneuerung mit dem rotierten Refresh-Token und genau einer Wiederholung. Alle fünf Verbindungen erreichten die Werkzeugliste. Nach Widerruf und Löschen von Kopf und Teilen blieben für die Adresse null Einträge im Windows-Anmeldespeicher.
- HTTP 503 ließ die Anmeldung nutzbar, HTTP 400 mit `invalid_grant` löschte sie. Weiterleitungen bei Tokenabruf, MCP-Aufruf mit Token und Widerruf wurden nicht verfolgt. Auch beim gescheiterten Widerruf wurde lokal gelöscht. Gespiegelte Geheimnisse erschienen nicht in der Fehlermeldung. Unbekannte Fehlerbeschreibungen blendet der Client vorsorglich aus.
- `mcp-probe discover https://mcp.notion.com/mcp` lieferte ohne Registrierung den Aussteller `https://mcp.notion.com`, die Endpunkte, automatische Registrierung und den Scope `default`. 🟡 Kein Login mit echtem Konto. Der zusätzliche Unterbefehl `connect` diente der Prüfung mit dem echten Autark-Client.
- `scripts/check.ps1` meldete `exit 0`. `cargo check --manifest-path src-tauri/Cargo.toml --release` endete ebenfalls mit Exit-Code 0.
