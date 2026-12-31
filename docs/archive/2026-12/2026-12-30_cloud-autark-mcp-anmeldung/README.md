# Cloud nur über Autark, bessere Modellsuche, MCP-Anmeldung

Archiviert 2026-12-31 · Ausgangsstand `d56e5d81` (v1.10.1) · Release 1.11.0

## Anlass

Cloud-Modelle sollen nur noch über den autarken Agenten laufen. Die Modellwahl soll übersichtlich werden, je Anbieter ein Standardmodell bekommen und erhalten bleiben. Der Denkaufwand gehört wie bei den anderen Betriebsarten ins Modus-Menü. MCP-Server sollen sich im Dialog anlegen, neu verbinden, aktualisieren und per Token oder OAuth anmelden lassen. Die Server-Liste gibt es schon für alle Agenten, auch für Autark; es fehlen die Anmeldung und die Aktionen ohne laufenden Agenten.

Der verbindliche Entwurf liegt in [artifacts/](artifacts/README.md).

## Phasen

| Phase | Inhalt | Status | Komplexität |
|---|---|---|---|
| 1 | [Cloud nur noch über Autark](phase-1-bruecke-entfernen.md) | complete | standard |
| 2 | [Denkaufwand rechts, Auswahl bleibt](phase-2-denkaufwand-und-auswahl.md) | complete | standard |
| 3 | [Katalogangaben, Standardmodell, Zuletzt benutzt](phase-3-katalog-und-standardmodell.md) | complete | standard |
| 4 | [Modellsuche, Einstellungen, Cloud-Reiter](phase-4-modellsuche-oberflaeche.md) | complete | standard |
| 5 | [OAuth-Anmeldung: Kern und Autark](phase-5-oauth-kern.md) | complete | heikel |
| 6 | [Anmeldung für Codex, Gemini, Claude und die Befehle](phase-6-oauth-agenten.md) | complete | standard |
| 7 | [MCP-Dialog, Archiv, Release](phase-7-mcp-dialog-abschluss.md) | complete | standard |

Die Phasen laufen in dieser Reihenfolge. Nach jeder Phase ist die Prüfkette grün und die App lauffähig.

## Vom Benutzer entschieden

- Eine gemeinsame MCP-Liste für alle Agenten.
- Eine Anmeldung im Verwalter gilt für Autark, Codex und Gemini. Claude behält seine eigene, mit Knopf im selben Dialog. Token liegen im Windows-Anmeldespeicher.
- Entwurf zuerst. Die einzige Änderung daran: der Hinweissatz, dass Autark Daten an den Anbieter sendet, entfällt.

## Von mir gesetzt

| Entscheidung | Grund |
|---|---|
| Der Hinweissatz entfällt an allen vier Stellen (Eingabe, Neues Vorhaben, Cloud-Menü, Stationskarte). „Der Anbieter wurde entfernt“ bleibt. | Es ist derselbe Satz. |
| Keine Favoriten im Katalog. | Nicht gewählt. |
| Die Stufe „none“ wird nicht angeboten. | Der Verwalter kennt Niedrig bis Max. |
| Passt die gewählte Stufe nicht zum Modell, gilt die Vorgabe des Modells, sonst seine höchste Stufe. | Es wird immer eine Stufe gesendet, die das Modell kennt. |
| Eine neue Session im selben Vorhaben (auch nach Übergabe) übernimmt die Cloud-Wahl der vorigen. | Die Auswahl soll bleiben. Daten gehen dabei ohne neue Wahl an denselben Anbieter. |
| Alte Sessions „Claude Code mit Cloud-Modell“ bleiben lesbar; Senden meldet „Cloud-Modelle laufen nur über Autark. Starte eine neue Session.“ | Ihr Verlauf gehört Claude Code und lässt sich nicht an Autark übergeben. |
| Wird die Adresse eines Anbieters geändert, geht sein Standardmodell verloren. | Der Verwalter legt dafür heute schon einen neuen Anbieter-Datensatz an. |
| Eine Anmeldung gilt je Server-Adresse; zwei Einträge mit derselben Adresse teilen sie. | Das Token gehört zum Server, nicht zum Namen. |
| Anmeldung über automatische Registrierung oder eigene Client-ID. Keine Client-ID-Metadata-Dokumente, kein Client-Secret bei eigener Client-ID. | Die Dokumente müssten öffentlich gehostet werden. |
| Unter „Erweitert“ kommt das Feld Rückruf-Port dazu (Vorgabe 33418). | Ohne festen Port passt eine vorab registrierte Client-ID nicht. |
| Server ohne Protected-Resource-Metadata: ihr Ursprung gilt als Anmeldedienst. | Ältere Server. |
| `http` nur für localhost, sonst `https`. | Token nie unverschlüsselt über das Netz. |
| „Für Claude anmelden“ öffnet bei ruhendem Agenten ein Konsolenfenster mit `claude mcp login`. | Das Kommando braucht ein Terminal. |
| Codex und Gemini bekommen das Token beim Start. Läuft es in weniger als 5 Minuten ab, startet der Verwalter den ruhenden Agenten vor der nächsten Nachricht neu. | Beide nehmen Header nur beim Start an. |
| Abmelden widerruft beim Anbieter, wenn er das anbietet; sonst wird nur lokal gelöscht und der Dialog sagt es. | Ehrlicher Zustand. |
| Die Anmeldung gibt es nur unter Windows. | Der Anmeldespeicher ist wie bei den Modellanbietern nur dort angebunden. |
| Nebenbefund wird in Phase 6 behoben: der MCP-Dialog meldet bei Codex und Gemini dauerhaft eine geänderte Konfiguration. | `mcp_config` vergleicht einen anderen Fingerabdruck als den beim Start gespeicherten. |

## Kontrakt

Typen an der Tauri-Grenze (nach jeder Änderung `pnpm bindings`):

| Phase | Typ oder Befehl | Inhalt |
|---|---|---|
| 2 | `CatalogModel.default_reasoning_effort: Option<Effort>` | Vorgabe des Anbieters |
| 3 | `CatalogModel` | `name: Option<String>`, `description: Option<String>`, `privacy: Option<ModelPrivacy>` (`private`, `anonymized`), `uncensored: bool`, `code: bool`, `created: Option<f64>` (Unix-Sekunden), `beta: bool`; alle mit `#[serde(default)]` |
| 3 | `ModelProvider.default_model_id: Option<String>` | Standardmodell |
| 3 | `providers_set_default_model(id, model_id: Option<String>)` | sendet `providers://changed`, erhöht die Revision nicht |
| 3 | `providers_recent_models(id) -> Vec<String>` | höchstens 3, neuestes zuerst |
| 6 | `McpOauthSettings { client_id: Option<String>, callback_port: Option<u16>, scopes: Option<String> }` | Felder `oauth.clientId`, `oauth.callbackPort`, `oauth.scopes` des Server-Eintrags |
| 6 | `McpDraft.oauth: Option<McpOauthSettings>` | Eingabe des Formulars |
| 6 | `McpConfigEntry.auth: McpEntryAuth` (`none`, `token`, `oauth`), `.login: McpLoginState` (`loggedOut`, `loggedIn`, `expired`), `.oauth: Option<McpOauthSettings>` | Anzeige, ohne Geheimnisse |
| 6 | `McpProbeResult.needs_login: bool` | Server verlangt eine Anmeldung |
| 6 | `mcp_login(session_id, source_id, name)`, `mcp_login_cancel()`, `mcp_logout(session_id, source_id, name) -> McpLogout` (`revoked`, `localOnly`), `mcp_claude_login(session_id, source_id, name)` | Befehle |

Rust-intern (Phase 5, Modul `crate::mcp::oauth`, von Kern, Autark-Prozess, Übersetzern und Probe benutzt):

```rust
pub struct OauthSettings { pub client_id: Option<String>, pub callback_port: Option<u16>, pub scopes: Option<String> }
pub enum LoginState { LoggedOut, LoggedIn, Expired }
pub enum LogoutOutcome { Revoked, LocalOnly }
pub fn login(server_url: &str, settings: &OauthSettings, open: &dyn Fn(&str) -> Result<(), String>, cancel: &AtomicBool) -> Result<(), String>;
pub fn logout(server_url: &str) -> Result<LogoutOutcome, String>;
pub fn state(server_url: &str) -> LoginState;
pub fn bearer(server_url: &str) -> Option<String>;              // erneuert, wenn Ablauf in <= 60 s
pub fn refresh_after_401(server_url: &str, stale: &str) -> Option<String>;
pub fn stamp(server_url: &str) -> Option<u64>;                  // erneuert, wenn Ablauf in <= 300 s; liefert issued_at
```

## Finale Abnahmekriterien

1. Cloud-Modelle laufen nur über Autark. Im Quellcode gibt es kein `claude_cloud` und keinen Unterbefehl `claude-cloud`.
2. Bei einer Cloud-Session steht der Denkaufwand im Modus-Menü mit den Stufen, die das Modell meldet, und nicht mehr im Modell-Menü.
3. Eine gewählte Kombination aus Anbieter, Modell und Stufe steht nach dem Start des Chats, in einer neuen Session desselben Vorhabens und in einer gestarteten Station unverändert da.
4. Der Katalog-Dialog hat Suche, Sortierung, Filter, Anbieterfamilien und aufklappbare Details wie im Entwurf. In den Einstellungen lässt sich je Anbieter ein Standardmodell wählen; ein Klick auf „Cloud“ wählt es.
5. Ein MCP-Server mit OAuth lässt sich im Dialog an- und abmelden. Die Anmeldung gilt für Autark, Codex und Gemini; Claude meldet sich über einen eigenen Knopf an. „Neu verbinden“ und „Werkzeuge aktualisieren“ gehen auch bei ruhendem Agenten.
6. Token, Codes und Client-Secrets stehen nie in Konfigurationsdatei, Datenbank, Protokoll, Fehlermeldung oder Oberfläche, nur im Windows-Anmeldespeicher.
7. Prüfkette grün, Release v1.11.0.

## Wo ich unsicher bin

1. Der OAuth-Ablauf ist vor dem Release nur gegen eine Einmal-Attrappe und die Metadaten eines echten Servers prüfbar; die erste Anmeldung mit echtem Konto passiert im Betrieb. Prüfung: Phase 5, `mcp-probe discover <URL>` und der Lauf gegen die Attrappe.
2. `oauth.clientId` und `oauth.callbackPort` sind belegt (`claude mcp add --client-id --callback-port` schreibt genau diese Felder), `oauth.scopes` nur aus der Dokumentation. Prüfung: Phase 6, `claude mcp get <name>` liest einen Eintrag mit allen drei Feldern ohne Fehler.
3. Ein sehr langer Zug bei Codex oder Gemini kann das Token überleben; die Werkzeuge dieses Servers scheitern dann bis zur nächsten Nachricht. Kein Prüfweg, bekannte Grenze.

## Summary

Cloud-Modelle laufen über Autark. Die Auswahl von Anbieter, Modell und Denkaufwand wird innerhalb des Vorhabens übernommen. Der Katalog bietet Suche, Sortierung, Filter, Anbieterfamilien und Modelldetails. In den Einstellungen lässt sich ein Standardmodell je Anbieter speichern.

Der MCP-Dialog verwaltet die gemeinsame Server-Liste. Er bietet statische Bearer-Header, die gemeinsame OAuth-Anmeldung für Autark, Codex und Gemini sowie die eigene Claude-Anmeldung. Neu verbinden und Werkzeuglisten abfragen geht auch bei ruhendem Agenten.

### Abgleich der finalen Abnahmekriterien

1. `SessionTarget::resolve` bindet Cloud an Autark. Die Quellcode-Suche in `src/` und `src-tauri/src/` fand weder `claude_cloud` noch `claude-cloud`.
2. `Composer` reicht die Stufen aus dem Cloud-Katalog an die Aufwand-Auswahl im Modus-Menü weiter. `ModelPickerCloudPanel` wählt das Modell.
3. Die Session speichert Cloud-Ziel und Aufwand. `create_fresh_from_project` übernimmt die Auswahl, solange Anbieter und Modell verfügbar sind. Der Stationsstart verwendet das geerbte oder das für die Station ausdrücklich gewählte Ziel und übernimmt einen ausdrücklich gesetzten Aufwand vor der ersten Nachricht.
4. `ModelCatalogDialog`, `ModelCatalogFilters` und `ModelCatalogRow` enthalten die Katalogfunktionen. `ModelProviderCard` speichert das Standardmodell, `ModelPicker` übernimmt es beim Öffnen von „Cloud“.
5. `McpAuthBlock` und `useMcpActions` verbinden die Aktionen des Dialogs mit den Anmelde-Befehlen. `mcp_inspect` greift ohne Agent auf den Server zu. Bekannte Server werden zusätzlich beim laufenden Agenten neu verbunden.
6. Die OAuth-Anmeldung speichert ihre Zugangsdaten im Windows-Anmeldespeicher. Konfiguration und Dialog führen Anmeldeart, Status und OAuth-Einstellungen. Ein ausdrücklich eingegebener statischer Bearer-Wert folgt der Phase-7-Vorgabe für Konfigurations-Header. Der Dialog maskiert gespeicherte Werte und warnt bei Klartext in einer Repository-Datei. Ein Variablenverweis vermeidet Klartext in der Datei.
7. Phase 7 dokumentiert den Prüflauf. Das Release-Skript prüft den Stand der Version 1.11.0 erneut und veröffentlicht Commit und Tag zusammen.

## Files touched

- Phasen 1–4: Sitzungsstart und Cloud-Ziel in `src-tauri/src/sessions/` und `src-tauri/src/standalone/`, Anbieterkatalog in `src-tauri/src/providers/`, Modellsuche und Einstellungen in `src/components/`, `src/features/chat/` und `src/features/settings/`.
- Phasen 5–6: OAuth und MCP-Konfiguration in `src-tauri/src/mcp/`, Agenten-Anbindung in `src-tauri/src/standalone/mcp/`, `src-tauri/src/translator/` und `src-tauri/src/sessions/registry/mcp.rs`, Befehle in `src-tauri/src/commands/mcp.rs` und `src/lib/mcp.ts`.
- Phase 7: `src/features/mcp/`, Maskierung und HTTP-Rückmeldungen im MCP-Core, Code-Map, Glossar und Planarchiv.

## Commits

- `785d6897` Cloud nur über Autark, `b0009b9f` Denkaufwand und Auswahl, `4d58b0f5` Katalogdaten, `7b255639` Modellsuche und Standardmodell.
- `0a9d56a0` gemeinsamer Windows-Anmeldespeicher, `bd5aa0fa` OAuth für Autark und Verbindungstest, `45656c39` Anbindung der Agenten.
- `fb68fe79` MCP-Dialog mit Anmeldung und Serverabfragen. Der Archiv-Commit und `chore(release): v1.11.0` schließen das Vorhaben ab.

## Deviations from plan

- Nach „Im Browser anmelden“ im Formular wechselt der Dialog nach dem Speichern in die aufgeklappte Zeile. Dort bleiben Wartezustand, Abbruch und Ergebnis beim gespeicherten Server sichtbar.
- Das finale Kriterium zum Anmeldespeicher gilt für automatisch bezogene OAuth-Zugangsdaten. Manuell eingegebene Bearer-Header werden wie in Phase 7 vorgegeben in der gewählten Konfiguration gespeichert, optional als Variablenverweis.

## Follow-ups

- 🟡 Die laufende Desktop-Oberfläche, die Anmeldung mit echtem Konto und Agenten-Neustarts nach Tokenwechsel sind ungeprüft. Phase 5 belegte OAuth mit einer lokalen Attrappe und öffentlichen Notion-Metadaten. Ein Versand gegen Venice wurde nicht durchgeführt.
- 🟡 Ein einzelner langer Zug in Codex oder Gemini kann die Gültigkeit des beim Start eingesetzten Tokens überschreiten. Die nächste Nachricht löst bei Bedarf den Agenten-Neustart aus.
