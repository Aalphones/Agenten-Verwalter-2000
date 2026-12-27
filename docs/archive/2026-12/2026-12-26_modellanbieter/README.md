# Modellanbieter für Autark

OpenAI-kompatible Anbieter im vorhandenen Autark-Agenten je Session oder Station nutzen und ihre Kosten vor dem Versand begrenzen.

| Phase | Aufgabe | Rating | Status |
| --- | --- | --- | --- |
| 1 | [Anbieter und Schlüssel verwalten](phase-1-anbieter.md) | heikel | complete |
| 2 | [Modellkataloge vereinheitlichen](phase-2-katalog.md) | standard | complete |
| 3 | [Kosten reservieren und verbuchen](phase-3-budget.md) | heikel | complete |
| 4 | [Autark mit Cloud-Modellen verbinden](phase-4-transport.md) | heikel | complete |
| 5 | [Cloud in Sessions und Stationen wählen](phase-5-auswahl.md) | heikel | complete |
| 6 | [Verbrauch anzeigen und Auslieferung abschließen](phase-6-verbrauch.md) | standard | complete |

## Kontrakt

- Reihenfolge 1 bis 6. Jede Phase hält den lokalen Betrieb lauffähig. Erst Phase 5 schaltet die Cloud-Auswahl frei. Pro Phase die in der Tabelle verlinkten Aufgaben und Prüffälle abarbeiten. Prüffälle sind manuelle Nachweise ohne neue Testinfrastruktur. Keine echten Schlüssel, bezahlten Aufrufe oder Änderungen an der produktiven Datenbank für die Prüfung.
- `providers_save(id?, expectedRevision?, name, baseUrl, newKey?)` verlangt bei einer vorhandenen ID die erwartete Revision, `providers_delete(id, expectedRevision)` immer. Bei Konflikt neu laden und keine Änderung übernehmen. `providers_list()` liefert `{ providers, cleanupPending }`. `cleanupPending` meldet ausstehende Bereinigung im Windows-Anmeldespeicher.

- Autark bleibt standalone. cloudChoice ist null für bestehende Datensätze oder {providerId, modelId} für externe Aufrufe. Nur bei standalone zulässig. localModel bleibt für LM Studio erhalten. claude.exe, Codex und Gemini bleiben unverändert. Ein interner Übersetzer würde zusätzliche Protokollpflege erfordern und entfällt gemäß Entscheidung.
- Weitere Tauri-Befehle sind `providers_models(id, refresh)`, `providers_verify(id)`, `cloud_limits_get()`, `cloud_limits_set(dayUsd?, monthUsd?)` und `session_set_cloud_choice(sessionId, choice)`. Provider enthält id, name, baseUrl, hasKey, revision. Modell enthält id, contextTokens?, maxOutput?, tools?, vision?, inputUsdPerMillion?, outputUsdPerMillion?, cacheReadUsdPerMillion?, cacheWriteUsdPerMillion?. Geld als Dezimaltext über IPC, intern ganzzahlige Nanodollar mit Aufrundung für Reservierungen. Verbrauch in Originalwährung auch in ursprünglicher Genauigkeit erhalten.
- `providers_models` liefert die aktive Revision (`revision`), die Revision des letzten erfolgreichen Bestands (`catalogRevision`), dessen Zeitpunkt (`fetchedAt`), die Modelle und gegebenenfalls den Abruffehler. Ein Bestand mit Abruffehler bleibt als veraltet sichtbar. Für den Kostenstopp braucht es belegbare Preise aus der aktiven Revision. `offline` kennzeichnet gesperrte Modelle. `providers_verify` meldet Revision und Schlüsselstatus unabhängig vom Katalog.
- cloud_requests speichert je Versuch UUID, Start in UTC, lokale Tages- und Monatskennung, Session, optionale Station, Anbieter-ID und Name, Modell, Preisstand, Eingabe, Ausgabe, Cache gelesen/geschrieben, reservierte USD, tatsächliche USD und DIEM, geschätzte USD und Status reserviert, abgerechnet, offen oder freigegeben. Keine Inhalte. Limit gilt gemeinsam für alle Cloud-Anfragen des Verwalters nach Startzeit. Nur ausdrücklich abgerechnete USD belasten nach Abschluss das USD-Limit. DIEM separat ausweisen. Fehlendes USD-Feld ohne eindeutige Währungsaufteilung bleibt offen. Schätzung nur bei vollständiger Tarifbasis.
- Von mir gesetzt sind Windows-Anmeldeinformationsverwaltung für die Zielplattform, deaktivierte Grenzen bis zur Eingabe und eine feste Anbieterbindung ab Sessionstart zum Schutz des Verlaufs. Bestehende Ansichten bleiben erhalten. Einstellungen laden eine Anbieterliste und die Grenzen, Cloud lädt nur den gewählten Katalog, Verbrauch je Ansicht eine gebündelte Abfrage. Alle neuen Einstellungen und nicht offensichtlichen Aktionen erhalten eine per Tastatur erreichbare optionale Erklärung.
- Quellen für Venice sind [Schlüssel und Guthaben](https://docs.venice.ai/guides/getting-started/generating-api-key), [Textmodelle](https://docs.venice.ai/models/text) und [Chat Completions](https://docs.venice.ai/api-reference/endpoint/chat/completions). Ein Konto erlaubt einen Inference-Only-Schlüssel, kostenpflichtige Aufrufe erfordern verfügbares Guthaben.

## Finale Akzeptanzkriterien

- Anbieter lassen sich beliebig ergänzen und entfernen. Die Cloud-Auswahl erscheint genau bei eingerichtetem Anbieter. Session und Station verwenden nach Neustart denselben gewählten Anbieter und dasselbe Modell.
- Der vorhandene Agent nutzt lokale und gehostete Modelle mit Werkzeugen. Schlüssel bleiben außerhalb von Projektdateien, SQLite, Protokollen und Kindprozessumgebungen. Keine automatischen Wechsel oder Belastungen der Abos.
- Der Beleg trennt tatsächliche API-Kosten, Schätzung und offene Buchungen. Aktive Tages- und Monatsgrenzen sperren vor dem Versand bei fehlender Deckung oder unklarer Obergrenze.

## Risiken und Prüfwege

- Der Anbieter kann andere Preise abrechnen oder den Schlüssel außerhalb der App nutzen lassen. Der lokale Stopp deckt nur eigene Aufrufe nach belegbaren Tarifen. In Phase 3 die Reservierung mit parallelen Zugriffen und fehlenden Preisen prüfen.
- Die Venice-JSON-Dokumentation belegt cost, die Vollständigkeit im Stream ist offen. In Phase 4 die letzten SSE-Blöcke mit der JSON-Antwort abgleichen. Fehlende Angaben nie als kostenlose Nutzung ausweisen.

## Summary

Autark nutzt neben LM Studio beliebig viele OpenAI-kompatible Anbieter, je Session oder Station. Cloud-Aufrufe werden vor dem Versand gegen optionale Tages- und Monatsgrenzen gebucht, der Verbrauch erscheint getrennt nach abgerechnet, offen und geschätzt. Zuordnung der finalen Kriterien im [Report-Back der Phase 6](phase-6-verbrauch.md#report-back).

## Files touched

`src-tauri/src/providers/`, `src-tauri/src/standalone/llm*`, `src-tauri/src/db/{model_providers,model_catalogs,cloud_costs,cloud_report}.rs`, Migrationen bis 041, `src/features/{settings,sessions,implementation,consumption}/`, `docs/`.

## Commits

Je Phase ein `feat`-Commit auf `main`, zuletzt Release `v1.8.0`.

## Deviations from plan

- Die Verbrauchsprojektion liegt in `db/cloud_report.rs` statt in `db/cloud_costs.rs`.
- Im Vergleich folgen die Cloud-Zahlen nur dem Zeitraum, nicht den Filtern für Stufe und Modell. Die Ansicht sagt das.
- Eine Schätzung entsteht nur bei belegter Tarifbasis ohne Cache-Schreibanteil, sonst steht „unbekannt“.
- Werden Stationen gelöscht oder neu angelegt, bleiben ihre Belege nur in der Gesamtsumme.

## Follow-ups

- 🟡 Laufende Desktop-Oberfläche und echter Anbieterversand sind ungeprüft.
- 🟡 Ob Venice `cost` auch im Stream vollständig meldet, zeigt erst ein echter Aufruf.
