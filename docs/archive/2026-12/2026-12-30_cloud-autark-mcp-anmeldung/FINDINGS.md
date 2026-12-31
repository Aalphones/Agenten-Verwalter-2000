# Findings

Format je Eintrag: `- [ ] → Phase N: <Erkenntnis>`

- [x] → Phase 2: `create_fresh_from_project` (`sessions/registry.rs`) liest die Vorlage schon über `SessionTarget::for_successor()` (Cloud-Wahl → `standalone`). Für die Übernahme der Cloud-Wahl reicht es, `inherited.cloud` zu setzen; der Zweig `inherited.cloud.is_some()` leert dort heute nur `local_model`.
- [x] → Phase 4: In einer alten Session „Claude Code mit Cloud-Modell“ lässt der Cloud-Reiter noch ein Modell wählen; „Cloud-Modell übernehmen“ endet erst danach mit „Betriebsart fest“. Beim Umbau des Reiters dort keine Wahl anbieten, sondern „Cloud-Modelle laufen nur über Autark. Starte eine neue Session.“ zeigen.
- [ ] → Vault: Rust — Clippy 1.98 meldete `manual_unwrap_or` für einen Match mit eingeschränktem `Some(name @ ("…" | "…"))`. Der vorgeschlagene Ersatz hätte beliebige Servertexte in die Fehlermeldung übernommen. Erlaubte Werte zuerst mit `Option::filter` prüfen.
- [x] → Phase 7: `src/lib/mcp.ts` stellt `loginMcpServer`, `cancelMcpLogin`, `logoutMcpServer` und `loginClaudeMcpServer` bereit. Beim Speichern behält `oauth: null` vorhandene Einstellungen. Zum Leeren der bekannten Felder ein OAuth-Objekt mit drei `null`-Werten übergeben.
