# Phase 2 — Denkaufwand rechts, Auswahl bleibt

Komplexität: standard

## Kontext

Die Stufe geht heute an drei Stellen verloren: Cloud läuft als Betriebsart `standalone`, und alles, was „lokal“ ist, blendet den Denkaufwand aus (Eingabe, Neues Vorhaben, Befehlsmenü, Stationschip); `implementation/start.rs` setzt die geplante Stufe nur bei `mode.has_effort()`; `create_fresh_from_project` übernimmt die Cloud-Wahl nicht in eine neue Session.

Lesen: `src-tauri/src/providers/catalog.rs` (`CatalogModel`, Einlesen, `reasoning_efforts`), `src-tauri/src/standalone/llm/cloud.rs` (sendet `reasoning_effort` nur, wenn das Modell die Stufe kennt; bleibt so), `src-tauri/src/implementation/start.rs` (`apply_plan`), `src-tauri/src/sessions/registry.rs` (`create_fresh_from_project`, `set_effort`), `src/features/chat/{Composer,CommandMenu}.tsx`, `src/features/sessions/{NewSession,SessionModelPicker,LiveModelPicker}.tsx`, `src/features/implementation/{StationModelChip,StationCard}.tsx`, `src/features/implementation/{stationState,implementationTexts}.ts`, `src/components/{ModeMenu,EffortDots,ModelPickerCloudPanel}.tsx`, `src/lib/{agentChoice,sessions}.ts`, `docs/conventions/react.md`, Entwurf `artifacts/entwurf.html?schirm=chat&offen=modes`.

## Abnahmekriterien

1. `reasoning_efforts` stammt bei Venice aus `capabilities.reasoningEffortOptions` (nur `low`, `medium`, `high`, `xhigh`, `max`, in dieser Reihenfolge), `default_reasoning_effort` aus `capabilities.defaultReasoningEffort`. Leere Liste oder `supportsReasoningEffort == false` → `None`. Der Sonderfall für `deepseek-v4-1-flash-1214-unrestricted` entfällt: Venice meldet für das Modell selbst `none, low, high, max`.
2. Cloud-Session und Neues Vorhaben mit Cloud-Wahl: Das Modus-Menü zeigt Punkte nur für die Stufen des Modells; ohne Stufen steht dort „<Modellname> hat keine Stufen.“. Der Modell-Chip nennt die Stufe. LM Studio bleibt ohne Stufen.
3. Das Modell-Menü enthält keine Auswahl für den Denkaufwand mehr.
4. Eine Station mit Cloud-Ziel übernimmt ihre geplante Stufe beim Start; der Stationschip zeigt und ändert sie.
5. Eine neue Session in einem Vorhaben (ohne Station, auch nach Übergabe) hat dieselbe Cloud-Wahl und Stufe wie die vorige. Ist der Anbieter inzwischen entfernt, startet sie ohne Cloud-Wahl statt zu scheitern.
6. „Neues Vorhaben“ startet mit genau der angezeigten Cloud-Wahl und Stufe.
7. Der Hinweissatz (`CLOUD_TRANSFER_NOTE`) ist samt Konstante entfernt. „Der gewählte Cloud-Anbieter wurde entfernt.“ bleibt.

## Checkliste

- [x] `catalog.rs`: AK 1; neues Feld `default_reasoning_effort` mit `#[serde(default, skip_serializing_if = "Option::is_none")]`, `#[ts(optional)]` (gespeicherte Kataloge ohne das Feld müssen lesbar bleiben).
- [x] `implementation/start.rs` `apply_plan`: die Bedingung `mode.has_effort()` wird zu `mode.has_effort() || created.cloud_choice.is_some()` (`SessionSummary` trägt die wirksame Cloud-Wahl, auch eine geerbte).
- [x] `sessions/registry.rs` `create_fresh_from_project`: im Zweig `inherited.cloud.is_some()` ohne Station `state.cloud_choice = inherited.cloud.clone()`, aber nur wenn `CloudChoice::reference(...)` mit anschließendem `metadata_in` in der Datenbank gelingt; sonst wie heute ohne Wahl. Den Kommentar anpassen. Die Metadaten in derselben Transaktion wie bei Stationen festhalten.
- [x] `src/lib/agentChoice.ts`: reine Funktion `cloudEffort(model: CatalogModel | undefined, current: Effort): Effort` — ohne Stufen `current`; `current`, wenn enthalten; sonst `defaultReasoningEffort`, wenn enthalten; sonst die letzte der Liste.
- [x] Neuer Hook `src/features/sessions/useProviderCatalog.ts` (`providerId: string | null`), lädt über denselben Befehl wie `ModelPickerCloudPanel.tsx` (`providers_models` ohne Neuladen) und bei `providers://changed`; kein `setState` direkt im Effekt-Rumpf (nur in asynchronen Rückrufen).
- [x] `Composer.tsx`, `NewSession.tsx`, `CommandMenu.tsx`: bei `cloudChoice !== null` Stufe anzeigen (`showEffort`, `efforts` aus dem Katalog, `effortText`), angezeigt und gespeichert wird `cloudEffort(...)`. `EFFORT_LOCAL_NOTE` nur noch für lokale Modelle ohne Cloud-Wahl.
- [x] `ModeMenu.tsx`: bei leerer Stufenliste den Satz aus AK 2 statt der Punkte.
- [x] Beim Wählen eines Cloud-Modells (`SessionModelPicker`, `LiveModelPicker`, `NewSession`, `StationModelChip`) die Stufe über `cloudEffort(...)` setzen.
- [x] `StationModelChip.tsx` („entfällt bei Cloud-Modellen“ entfernen, Zurücksetzen auch für die Stufe), `stationState.ts`, `implementationTexts.ts`: „hat Stufen“ ist `!isLocalMode(mode) || cloudChoice !== null` — als eine gemeinsame Funktion in `agentChoice.ts`.
- [x] `ModelPickerCloudPanel.tsx`: das Stufen-Feld entfernen.
- [x] `CLOUD_TRANSFER_NOTE` und seine vier Verwendungen entfernen; `StationCard.tsx` behält „Geerbtes Cloud-Ziel.“. Verwaiste CSS-Regeln (`composer__cloud`, `model-picker__cloud-host`) mit entfernen, wenn sie nichts anderes tragen.
- [x] `pnpm bindings`, `scripts/check.ps1` grün, Code-Map und Glossar nachziehen, Commit, `scripts/phase-done.ps1 … -Phase 2`.

## Report-Back

Umsetzung `b0009b9f`. Das Modus-Menü und der Stationschip zeigen die verfügbaren Denkaufwand-Stufen des Cloud-Modells. Die Auswahl wird beim Chat-Start, beim Anlegen eines Vorhabens und beim Start einer Station gespeichert. Folgesessions erben das nutzbare Cloud-Ziel samt Stufe. Bei einem entfernten Anbieter bleibt die Folgesession ohne Cloud-Ziel.

Die Katalogabfrage meldet ein manuelles Neuladen auch an bereits geöffnete Menüs. Die CSS-Regeln für Host und Warnung bleiben in Gebrauch, weil sie weiterhin den Anbieter-Host und die Meldung über einen entfernten Anbieter formatieren.

Prüfung: `pnpm bindings` erfolgreich, `scripts/check.ps1` mit `exit 0`, alle 85 vorhandenen Rust-Tests bestanden. Die Struktur des Modus-Menüs am Entwurf abgeglichen.

🟡 Die Auswahl und Vererbung wurden in der laufenden Desktop-App und gegen einen echten Cloud-Anbieter noch nicht ausprobiert.
