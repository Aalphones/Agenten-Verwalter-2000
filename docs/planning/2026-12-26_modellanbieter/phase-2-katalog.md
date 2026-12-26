# Phase 2 – Modellkataloge vereinheitlichen

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind providers/credentials.rs, commands/providers.rs, lmstudio/model.rs, src/features/settings/useLocalModels.ts. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Kataloge bleiben je Anbieter getrennt. Fehlende Angaben erscheinen als unbekannt.

## Aufgaben

- [ ] providers/catalog.rs lädt GET {baseUrl}/models mit Bearer, Timeout und begrenzter Antwortgröße. Nur Textmodelle bei bekanntem Typ. Generisch data[].id lesen, Venice model_spec für Kontext, Fähigkeiten und Preise anhand der aktuellen Antwort prüfen. Einheiten pro Token bzw. Million explizit normalisieren. Unbekannte Formate nie als Null lesen.
- [ ] Letzten erfolgreichen Katalog mit Zeitpunkt und Revision in SQLite speichern. Pro Anbieter manuell sowie beim ersten Öffnen ohne Bestand laden, parallele Abrufe bündeln. Späte Ergebnisse nach Änderung verwerfen. Fehler getrennt pro Anbieter mit erneutem Laden anbieten.
- [ ] Venice-Schlüssel getrennt über GET /api_keys/rate_limits und data.accessPermitted prüfen. Der öffentliche Katalog bestätigt keinen Schlüssel. Bei anderen Anbietern ohne Prüfmethode Status ungeprüft lassen. Modellzeilen mit Kontext, Tools, Eingabe, Ausgabe und Cache in USD je Million anzeigen.
- [ ] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Report-Back
