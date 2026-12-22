# Dynamische Claude-Modellliste

| Phase | Ergebnis | Einstufung | Status |
|---|---|---|---|
| 1 | Claude Code liefert seine Modellliste und die Auswahl lässt sich dauerhaft speichern. | heikel | complete |
| 2 | Das gemeinsame Modellmenü lädt die Liste und zeigt Auswahl, Empfehlungen und Abruffehler. | standard | complete |
| 3 | Claude und Codex zeigen aktuelle Modelle zuerst und bieten ältere Versionen unter „Mehr Modelle“ an. | standard | complete |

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

- [x] Im gemeinsamen `src/components/ModelPicker.tsx` den CTA-freien Claude-Reiter wie den Codex-Reiter über einen Hook laden. `features/codex/useCodexModels.ts` als Referenz für verzögerte Antworten und das Verwerfen überholter Abrufe verwenden. Abruf starten, wenn der Claude-Reiter geöffnet wird. Beim Laden und bei Abruffehlern einen lesbaren Status anzeigen. Bereits geladene Optionen dürfen bei einem vorübergehenden Fehler sichtbar bleiben.
- [x] Den Namen und die Beschreibung aus Claude Code anzeigen. `src/lib/agentChoice.ts` und die Modellnamen in den Kopfzeilen so anbinden, dass bestätigte Namen auch außerhalb des offenen Menüs erscheinen. Für konkrete, nicht mehr gelistete Modelle deren gespeicherte Kennung anzeigen. Historische Meldungen anhand der gemeldeten Kennung darstellen, damit ein alter Lauf durch eine neue Katalogversion keinen neuen Modellnamen erhält.
- [x] Code-Map, Glossar und die Beschreibung des Modellmenüs in ADR 079 aktualisieren. Die Entscheidung für Anbieter-Aliasse und konkrete Modellkennungen mit Folgen für gespeicherte Auswahlen dokumentieren.
- [x] `pnpm bindings` und `pnpm check` ausführen. In einer isolierten Menüprobe einen Familienalias und eine konkrete Version wählen, die gespeicherte Auswahl beim erneuten Öffnen prüfen und Abruffehler anzeigen. Codex und LM Studio über dasselbe Menü öffnen.
- [ ] Eine vollständige Claude-Session mit einer konkreten Version starten und wiederaufnehmen, siehe offene Nacharbeiten.

## Phase 3 — Aktuelle Modelle und ältere Versionen

- [x] In beiden Anbieter-Reitern ältere Versionen unter „Mehr Modelle“ anbieten. Der Abschnitt beginnt geschlossen und erscheint nur bei weiteren Einträgen. Der Schalter meldet seinen Zustand mit `aria-expanded`.
- [x] Claude zeigt pro erkannter Familie den Alias oder die neueste angebotene Version. Codex vergleicht Versionsbestandteile numerisch pro Modellfamilie und Suffix. Codex-Standard und Empfehlungen sowie nicht eindeutig zuordenbare Einträge bleiben direkt sichtbar.
- [x] Beide Reiter auf anfängliche Sichtbarkeit, Aufklappen, erhaltene Auswahl und Denkaufwand prüfen.
- [x] `pnpm check` ausführen.

## Abnahmekriterien

- Claude meldet Opus und Sonnet 5.6 sowie seine weiteren verfügbaren Modelle im bestehenden Modellmenü. Später angebotene Modelle erscheinen beim nächsten erfolgreichen Abruf, ohne dass für diese Modelle eine Änderung am Verwalter nötig ist.
- Vorhandene Sitzungen, Einstellungen und Stationen behalten ihre Familienwahl. Nutzer können eine konkrete Version wählen und dieselbe Kennung bleibt bei Start, Wechsel und Wiederaufnahme erhalten.
- Ein Abruffehler ist sichtbar. Gültige bestehende Auswahlen können weiter verwendet werden. Die Auswahl von Codex und lokalen Modellen folgt ihrem bisherigen Ablauf.
- Beide Reiter zeigen zuerst die aktuellen Modellfamilien sowie die sichtbaren Standard- und Empfehlungseinträge. Ältere angebotene Versionen lassen sich bei Bedarf einblenden. Eine aktive ältere Auswahl wird nach dem Aufklappen markiert. Verfügbarkeit der Reiter und Denkaufwand folgen dem bestehenden Ablauf.

## Offene Prüfungen

- Die Modellliste per `initialize` ist mit der installierten CLI belegt. Für `default` die beiden tatsächlichen Aufrufpfade prüfen, weil der dokumentierte laufende Wechsel und das CLI-Startargument verschiedene Schnittstellen sind.
- Unterschiede bei Kontextgröße und Denkaufwand prüfen, indem eine konkrete ältere Kennung über das Modellmenü gestartet wird und die UI die von Claude gemeldeten Laufzeitdaten übernimmt. Fehlen die Angaben beim Abruf, auf vorhandene konservative Startwerte und gemeldete Laufzeitdaten zurückgreifen.

## Ergebnis

Phase 1 liefert über `claude_models` eine Liste von `ClaudeModel` oder einen Fehlertext. Der Rust-Abruf lieferte 15 Einträge. In einer isolierten SQLite-Datei blieben die fünf bisherigen Textwerte und die 15 Katalogwerte über die Konvertierungsfunktionen des Core nach einem Prozessneustart unverändert. Die Probe nutzte eine eigene Tabelle. Für die Modellwahl ist keine Migration nötig.

Die CLI akzeptierte `--model default` beim Start mit `initialize`. Auf `set_model` mit `sonnet` meldete sie `claude-sonnet-5-6`, beim Wechsel zurück auf `default` dann `claude-opus-5-6`. Es wurden nur Steueranfragen gesendet. Die konkrete Modellauflösung des ersten Chat-Turns und die Wiederaufnahme einer vollständigen Session bleiben für Phase 2 zu prüfen.

Phase 2 zeigte den in einem separaten Arbeitsordner erneut abgerufenen Claude-Katalog mit 15 Einträgen, darunter die Familien Opus und Sonnet 5.6 und die konkrete Version Opus 5.5. Die DOM-Probe prüfte die Empfehlung für `sonnet`, die unveränderte Auswahl von `claude-opus-5-5` nach erneutem Mounten, die Rohkennung nach Entfernen aus dem Katalog und den Abruffehler. Codex und LM Studio öffneten im selben Menü mit simulierten Antworten. Der Abgleich am Core bestätigte, dass Start, laufender Wechsel und Wiederaufnahme dieselbe Modellkennung verwenden. `pnpm bindings` und `pnpm check` liefen erfolgreich.

Die DOM-Probe für Phase 3 verwendete simulierte Anbieterantworten im gemeinsamen Menü. Sie belegte die numerische Reihenfolge, separate Codex-Suffixe, sichtbare Standard- und Empfehlungseinträge und die markierte Altversion nach Aufklappen und erneutem Öffnen. Der Schalter erschien nur bei weiteren Einträgen. Die Probe erfasste die angebotenen Codex-Denkstufen der gewählten älteren Version und die Sichtbarkeit der Anbieterreiter. `pnpm check` endete mit Exit 0.

## Geänderte Dateien

- Gemeinsames Modellmenü, Claude-Katalog, Modellbeschriftung in Eingabeleiste, Erstellungsdialog, Einstellungen und Stationen, Modellmeldungen im Verlauf sowie Code-Map, Glossar und ADR 079.

## Commits

- Phase 1: `1671282b` · Claude-Modelle abrufen und Versionswahl erhalten.
- Phase 2: `feat(agents): Claude-Katalog im Modellmenü anzeigen`.
- Phase 3: `feat(agents): aktuelle Modellfamilien im Menü zuerst zeigen`.

## Abweichungen

- Die Menüprobe lief als DOM-Probe mit echten Claude-Katalogdaten und simulierten Tauri-Antworten. Die ausgeführte Desktop-App und die tatsächlichen Codex- und LM-Studio-Verbindungen waren nicht Teil der Probe.

## Offene Nacharbeiten

- 🟡 Der erste Chat-Turn im separaten Arbeitsordner brach am Claude-Kontingent ab. Damit sind echte Wiederaufnahme und gemeldete Kontextgröße einer älteren Version offen. Die UI bietet dieselben Denkaufwand-Stufen wie zuvor an, da der Claude-Katalog dafür keine Angaben liefert.
