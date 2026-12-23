# Findings

Format: `- [ ] → Phase N: <Erkenntnis>`; abhaken, wenn die Phase sie verarbeitet hat.

- [x] → Phase 3: Mit `OperatingMode::Gemini` und `TranslatorAgent::Gemini` meldet der Compiler die offenen `match`-Stellen. Nicht gemeldet werden die Vergleiche auf `Codex` in `implementation/model.rs` (Verfügbarkeit) und `implementation/tools.rs` (`names_codex_id`) sowie der von Hand geschriebene TypeScript-Typ von `operating_mode` in `implementation/model.rs`.
- [x] → Phase 7: In der Oberfläche `TranslatorMode` und `isTranslatorMode` in `src/lib/agentChoice.ts` zusammen erweitern: vergisst man `isTranslatorMode`, meldet das kein Typfehler. Außerdem `ALL_TABS` in `ModelPicker.tsx`, der Ersatzwert in `useAgentAvailability.ts` und `isTabAvailable`.
- [x] → Phase 8 (in Phase 7 erledigt): `StationCard.tsx` lädt für die Empfehlung der Stufe nur eine Modellliste, die der geplanten Betriebsart, sonst die von Codex. Eine Gemini-Empfehlung neben der von Codex braucht eine zweite.
- [x] → Phase 3: `translator::control` liefert `McpReconnect` und `McpToggle` ohne Werte (Codex braucht keine). Braucht Gemini `serverName` oder den Schalterstand, dort erweitern. Die Begrüßung `initialize` und der `Peer` gehören ins eigene Modul (Vorbild `codex/app_server.rs`); `RpcClient::send` liefert `io::Result<u64>`.
- [x] → Phase 4: `gemini/session.rs` lädt die Servernamen über `McpStatus` für Direktwerkzeuge. Den Stand vor `open` laden und auch an `session/new` und `session/resume` übergeben. Die Probe lässt die echte Konfiguration aus. `instructionsHash` beginnt mit `null`.
- [x] → Phase 5: `gemini-probe` nimmt `<Ordner>/home` als Benutzerordner; eine Probe mit Hooks legt ihre `settings.json` dort an. Ohne Modellaufruf prüfbar ist alles bis `session/new` (Nachrichtenliste nur mit `control`).
- [x] → Phase 6: Die Sperren für Gemini in `commands/agent_models.rs`, `implementation/model.rs` und `implementation/start.rs` durch die echte Verfügbarkeit und Modellliste ersetzen. Die Oberfläche filtert den Reiter bis Phase 7 in `isTabAvailable` heraus.
- [x] → Phase 7: `UsageOverview.gemini`, `AgentAvailability.gemini` und `geminiInstalled`, die Commands `gemini_account_*`, `gemini_update_*` und ihre Ereignisse liegen im Core; die Oberfläche nutzt noch keins davon.
- [ ] → Phase 8: Der Core setzt bei Gemini-Stationen ohne eigene Angabe den Denkaufwand der Stufe (`StationTier::gemini_recommendation`); er steht nicht in `AgentModel`. Die Vorschau auf der Stationskarte (`StationCard.tsx`, `stationState.ts`) muss ihn mitrechnen.
