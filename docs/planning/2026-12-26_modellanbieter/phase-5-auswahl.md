# Phase 5 – Cloud in Sessions und Stationen wählen

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind sessions/registry.rs, db/{sessions,implementations}.rs, implementation/, src/lib/{agentChoice,sessions}.ts, src/components/ModelPicker*.tsx, SessionModelPicker, LiveModelPicker, StationModelChip, ADR 079 und 103. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Ohne Anbieter fehlt Cloud. Bei abgeschaltetem LM Studio bleibt Cloud mit konfiguriertem Anbieter nutzbar.

## Aufgaben

- [ ] Migration 040 ergänzt die optionale Cloud-Wahl in Sessions und Stationen. Eine atomare Auswahl ersetzt getrennte Setter für diesen Wechsel. agent_backend_for und process_backend vergleichen Anbieter, Revision und Modell. Beim Wechsel zur lokalen Wahl Cloud-Felder löschen. Fehlende Anbieter oder entfernte Modelle verhindern den Start mit konkretem Hinweis.
- [ ] AgentChoice und AgentTab erweitern. ModelPickerCloudPanel zeigt Anbieter, Host, Modell und Katalogdaten. Nur in Neue Session, Sessionmenü und Station aktivieren. Vor dem ersten Senden auf Übermittlung von Verlauf, Dateien im Kontext und Werkzeugausgaben hinweisen. Nach Start Zielanbieter fixieren, Modellwechsel beim selben Anbieter ab nächster Nachricht mit Prozessneustart und Verlauf. Kein stiller Wechsel zwischen lokal und extern.
- [ ] Stationserstellung, Vererbung aus letzter Session, Wiederaufnahme und MCP-Schema für explizite cloudChoice zusammenführen. Explizite Wahl hat Vorrang, keine Überschreibung durch Modellempfehlung. Tool-Unterstützung nein deaktiviert das Modell, unbekannt zeigt eine Warnung. Verfügbarkeit unabhängig vom lokalen Server ermitteln.
- [ ] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Report-Back
