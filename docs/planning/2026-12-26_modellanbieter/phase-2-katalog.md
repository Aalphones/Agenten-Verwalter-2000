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

## Ablauf und Prüffälle

1. Aus der normalisierten Basis und festen Pfadsegmenten die Zieladresse bilden. Venice nur anhand von https://api.venice.ai/api/v1 erkennen. Ein frei gewählter Name oder ein ähnlich endender Host aktiviert keine Sonderbehandlung. Bei anderen Hosts ausschließlich den generischen Adapter verwenden. Für Katalogabrufe die Verbindungs- und Zeitgrenzen des vorhandenen LM-Studio-Clients prüfen und übernehmen, Größenbegrenzung vor dem JSON-Parsing auf den gelesenen Datenstrom anwenden.
2. [Venice-Modellkatalog](https://docs.venice.ai/api-reference/endpoint/models/list) je data-Eintrag lesen. Unter model_spec entsprechen availableContextTokens dem Kontext, capabilities.supportsFunctionCalling den Tools, capabilities.supportsVision der Bildunterstützung sowie pricing.input.usd und pricing.output.usd den USD je Million. offline=true deaktiviert die Auswahl. Fehlende Cache- oder Ausgabelimits bleiben null. Bei unbekannter Staffelung keine Obergrenze ableiten. Rohwerte als Dezimalzahlen ohne Umweg über Gleitkomma einlesen.
3. Cache-Schlüssel ist (providerId, revision, modelId). Ein erfolgreich validierter Katalog ersetzt den gesamten Bestand dieser Revision atomar, auch bei leerer Liste. Bei HTTP- oder Schemafehler bleibt der letzte Bestand als veraltet sichtbar. Je Anbieter nur einen laufenden Abruf teilen. Nach Abschluss Revision und Aktivstatus erneut prüfen. Keine Antwort darf die Liste eines inzwischen gewählten anderen Anbieters überschreiben.
4. Prüffälle anhand lokaler JSON-Beispiele durchgehen. Gleiche Modell-ID bei A und B ergibt zwei getrennte Zeilen. Der Preis 0.15 je Million bleibt 0.15. Fehlendes supportsFunctionCalling ergibt unbekannt, false ergibt gesperrt. Ein erfolgreicher Katalog und 401 bei der Schlüsselprüfung ergeben einen sichtbaren Katalog mit ungültigem Schlüssel.

## Report-Back
