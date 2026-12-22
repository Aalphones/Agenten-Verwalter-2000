# Dynamische Claude-Modellliste

| Phase | Ergebnis | Einstufung | Status |
|---|---|---|---|
| 1 | Claude Code liefert seine Modellliste und die Auswahl lässt sich dauerhaft speichern. | heikel | complete |
| 2 | Das gemeinsame Modellmenü lädt die Liste und zeigt Auswahl, Empfehlungen und Abruffehler. | standard | pending |

## Kontrakt

Claude Code liefert im `initialize`-Steueraufruf `models` mit `value`, `displayName` und optionaler `description`. Die lokale Probe mit Claude Code 2.1.355 lieferte 15 Einträge, darunter `opus` als Opus 5.6, `sonnet` als Sonnet 5.6 und `claude-opus-5-5` als Opus 5.5. Der Abruf braucht weder einen Chat-Turn noch einen neuen API-Schlüssel. Der Rust-Aufruf liefert die Kennung unverändert an die UI. Die UI speichert dieselbe Kennung, die sie aus der Liste erhält. Eine Empfehlung bleibt eine Modellfamilie und wählt deren Alias, wenn der Anbieter diesen meldet.

Die bisherige Liste in `src/lib/labels.ts` hält Namen und Empfehlungen für fünf gespeicherte Kennungen bereit. `ModelId` in `src-tauri/src/agents/event.rs` übersetzt diese Kennungen derzeit in feste CLI-Versionen. Die SQLite-Spalten speichern bereits Text. Die fünf bisherigen Werte bleiben gültig. Für reguläre Modellfamilien löst künftig die CLI den Alias auf. `opusplan` bleibt als eigener Kompatibilitätseintrag erreichbar, da die lokale CLI ihn in der Liste nicht meldet. Bei einem fehlgeschlagenen Abruf bleiben die bisherigen Familien auswählbar und die Oberfläche zeigt einen Abrufhinweis.

Eine reine Alias-Liste würde Versionsupdates bei Opus und Sonnet abdecken. Sie würde eigenständige neue Familien und explizit angebotene ältere Modelle ausblenden. Der vollständige Katalog übernimmt deshalb die Kennungen des Anbieters. Ein Familien-Alias folgt dem Anbieterstandard. Eine ausdrücklich gewählte Versionskennung bleibt an diese Version gebunden.

## Phase 1 — Abfrage und Speicherung

- [x] `agents/claude/helper.rs::ask_once` für `initialize` wiederverwenden. In `agents/claude/models.rs` nur nichtleere Modellkennungen mit Anzeigenamen übernehmen, Duplikate anhand der Kennung entfernen und Antwortfehler weitergeben. Den Prozess mit Zeitlimit beenden. Im Tauri-Command und der TS-Bindings-Erzeugung nach dem Vorbild von `commands/codex.rs` anbinden.
- [x] `agents/event.rs::ModelId` um frei gelieferte Modellkennungen erweitern und die bestehenden serialisierten Werte beibehalten. Die CLI-Kennung getrennt von der Darstellung behandeln. Alte Familienwerte als Aliasse an die CLI weitergeben, konkrete Kennungen unverändert weitergeben. Prüfen, wie die CLI `default` beim Start und beim laufenden Wechsel behandelt.
- [x] Die Aufrufer in Session-Start, laufendem Modellwechsel, Session-Wiederaufnahme, Nebenfragen, Hilfsläufen, Einstellungen und Stationen prüfen. Empfehlungen und MCP-Vorgaben für automatische Stationen weiterhin auf die bekannten Familien beschränken. Sitzungen und Stationsauswahlen mit einer geladenen konkreten Kennung ohne Umdeutung speichern und einlesen.
- [x] Verifizieren, dass ein reiner Steueraufruf keine Chat-Nachricht abschickt, dass alte sqlite-Textwerte weiterhin gelesen werden und dass das Modell nach einem Neustart noch dieselbe gespeicherte Kennung hat. Arbeiten gegen eine Kopie oder in einem isolierten Datenordner durchführen.

## Phase 2 — Modellmenü und Anzeige

- [ ] Im gemeinsamen `src/components/ModelPicker.tsx` den CTA-freien Claude-Reiter wie den Codex-Reiter über einen Hook laden. `features/codex/useCodexModels.ts` als Referenz für verzögerte Antworten und das Verwerfen überholter Abrufe verwenden. Abruf starten, wenn der Claude-Reiter geöffnet wird. Beim Laden und bei Abruffehlern einen lesbaren Status anzeigen. Bereits geladene Optionen dürfen bei einem vorübergehenden Fehler sichtbar bleiben.
- [ ] Den Namen und die Beschreibung aus Claude Code anzeigen. `src/lib/agentChoice.ts` und die Modellnamen in den Kopfzeilen so anbinden, dass bestätigte Namen auch außerhalb des offenen Menüs erscheinen. Für konkrete, nicht mehr gelistete Modelle deren gespeicherte Kennung anzeigen. Historische Meldungen anhand der gemeldeten Kennung darstellen, damit ein alter Lauf durch eine neue Katalogversion keinen neuen Modellnamen erhält.
- [ ] Code-Map, Glossar und die Beschreibung des Modellmenüs in ADR 079 aktualisieren. Die Entscheidung für Anbieter-Aliasse und konkrete Modellkennungen mit Folgen für gespeicherte Auswahlen dokumentieren.
- [ ] `pnpm bindings` und `pnpm check` ausführen. In einer isolierten Laufzeitprobe einen Familien-Alias und eine konkrete Versionskennung auswählen, die Auswahl nach Wiederaufnahme vergleichen und das Menü bei fehlendem Abruf prüfen. Codex und LM Studio über dasselbe Menü öffnen.

## Abnahmekriterien

- Claude meldet Opus und Sonnet 5.6 sowie seine weiteren verfügbaren Modelle im bestehenden Modellmenü. Später angebotene Modelle erscheinen beim nächsten erfolgreichen Abruf, ohne dass für diese Modelle eine Änderung am Verwalter nötig ist.
- Vorhandene Sitzungen, Einstellungen und Stationen behalten ihre Familienwahl. Nutzer können eine konkrete Version wählen und dieselbe Kennung bleibt bei Start, Wechsel und Wiederaufnahme erhalten.
- Ein Abruffehler ist sichtbar. Gültige bestehende Auswahlen können weiter verwendet werden. Die Auswahl von Codex und lokalen Modellen folgt ihrem bisherigen Ablauf.

## Offene Prüfungen

- Die Modellliste per `initialize` ist mit der installierten CLI belegt. Für `default` die beiden tatsächlichen Aufrufpfade prüfen, weil der dokumentierte laufende Wechsel und das CLI-Startargument verschiedene Schnittstellen sind.
- Unterschiede bei Kontextgröße und Denkaufwand prüfen, indem eine konkrete ältere Kennung über das Modellmenü gestartet wird und die UI die von Claude gemeldeten Laufzeitdaten übernimmt. Fehlen die Angaben beim Abruf, auf vorhandene konservative Startwerte und gemeldete Laufzeitdaten zurückgreifen.

## Ergebnis

Phase 1 liefert über `claude_models` eine Liste von `ClaudeModel` oder einen Fehlertext. Der Rust-Abruf lieferte 15 Einträge. In einer isolierten SQLite-Datei blieben die fünf bisherigen Textwerte und die 15 Katalogwerte über die Konvertierungsfunktionen des Core nach einem Prozessneustart unverändert. Die Probe nutzte eine eigene Tabelle. Für die Modellwahl ist keine Migration nötig.

Die CLI akzeptierte `--model default` beim Start mit `initialize`. Auf `set_model` mit `sonnet` meldete sie `claude-sonnet-5-6`, beim Wechsel zurück auf `default` dann `claude-opus-5-6`. Es wurden nur Steueranfragen gesendet. Die konkrete Modellauflösung des ersten Chat-Turns und die Wiederaufnahme einer vollständigen Session bleiben für Phase 2 zu prüfen.

## Geänderte Dateien

## Commits

## Abweichungen

## Offene Nacharbeiten
