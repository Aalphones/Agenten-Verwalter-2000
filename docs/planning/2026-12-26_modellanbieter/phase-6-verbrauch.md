# Phase 6 – Verbrauch anzeigen und Auslieferung abschließen

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind commands/consumption.rs, consumption/, db/{consumption,cloud_costs}.rs, src/features/consumption/{ConsumptionOverview,ImplementationConsumption,StationConsumptionTable,ConsumptionCompare}.tsx, docs/conventions/releases.md. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Session, Station und Gesamtvergleich stimmen mit dem Anfragejournal überein. Abo-Auswertungen bleiben unverändert.

## Aufgaben

- [ ] Cloud-Summen über Session- und Stations-IDs aus cloud_requests lesen. Bestehende Claude-Filter und gespeicherte Zusammenfassungen nicht als Quelle für Cloud verwenden. Nur einmal pro Anfrage zählen, auch bei Unteragenten. Providername und Modell zum Anfragezeitpunkt anzeigen.
- [ ] Beleg, Umsetzung und Vergleich um echte Kosten nach Währung, separate Schätzwerte, offene Beträge, Cache-Tokens und Restbudgets ergänzen. Cache-Leseanteile aus dem Eingabewert herausrechnen, wenn das Format sie einschließt. Fehlende Daten kennzeichnen. Beim Abschluss Live-Ansicht aktualisieren.
- [ ] Gesamtabgleich mit den finalen Kriterien einschließlich leerer Anbieterlisten, Neustart, doppelter Modellnamen und paralleler Anfragen dokumentieren. Lokale Antwortbeispiele für Stream und JSON verwenden, keine kostenpflichtigen Live-Aufrufe ohne Auftrag. Plan nach Projektvorgaben abschließen, archivieren und per scripts/release.ps1 veröffentlichen.
- [ ] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Report-Back
