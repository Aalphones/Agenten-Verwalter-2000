# Phase 2 – Modellkataloge vereinheitlichen

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind providers/credentials.rs, commands/providers.rs, lmstudio/model.rs, src/features/settings/useLocalModels.ts. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Kataloge bleiben je Anbieter getrennt. Fehlende Angaben erscheinen als unbekannt.

## Aufgaben

- [x] providers/catalog.rs lädt GET {baseUrl}/models mit Bearer, Timeout und begrenzter Antwortgröße. Nur Textmodelle bei bekanntem Typ. Generisch data[].id lesen, Venice model_spec für Kontext, Fähigkeiten und Preise anhand der aktuellen Antwort prüfen. Einheiten pro Token bzw. Million explizit normalisieren. Unbekannte Formate nie als Null lesen.
- [x] Letzten erfolgreichen Katalog mit Zeitpunkt und Revision in SQLite speichern. Pro Anbieter manuell sowie beim ersten Öffnen ohne Bestand laden, parallele Abrufe bündeln. Späte Ergebnisse nach Änderung verwerfen. Fehler getrennt pro Anbieter mit erneutem Laden anbieten.
- [x] Venice-Schlüssel getrennt über GET /api_keys/rate_limits und data.accessPermitted prüfen. Der öffentliche Katalog bestätigt keinen Schlüssel. Bei anderen Anbietern ohne Prüfmethode Status ungeprüft lassen. Modellzeilen mit Kontext, Tools, Eingabe, Ausgabe und Cache in USD je Million anzeigen.
- [x] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Ablauf und Prüffälle

1. Aus der normalisierten Basis und festen Pfadsegmenten die Zieladresse bilden. Venice nur anhand von https://api.venice.ai/api/v1 erkennen. Ein frei gewählter Name oder ein ähnlich endender Host aktiviert keine Sonderbehandlung. Bei anderen Hosts ausschließlich den generischen Adapter verwenden. Für Katalogabrufe die Verbindungs- und Zeitgrenzen des vorhandenen LM-Studio-Clients prüfen und übernehmen, Größenbegrenzung vor dem JSON-Parsing auf den gelesenen Datenstrom anwenden.
2. [Venice-Modellkatalog](https://docs.venice.ai/api-reference/endpoint/models/list) je data-Eintrag lesen. Unter model_spec entsprechen availableContextTokens dem Kontext, capabilities.supportsFunctionCalling den Tools, capabilities.supportsVision der Bildunterstützung sowie pricing.input.usd und pricing.output.usd den USD je Million. offline=true deaktiviert die Auswahl. Fehlende Cache- oder Ausgabelimits bleiben null. Bei unbekannter Staffelung keine Obergrenze ableiten. Rohwerte als Dezimalzahlen ohne Umweg über Gleitkomma einlesen.
3. Cache-Schlüssel ist (providerId, revision, modelId). Ein erfolgreich validierter Katalog ersetzt den gesamten Bestand dieser Revision atomar, auch bei leerer Liste. Bei HTTP- oder Schemafehler bleibt der letzte Bestand als veraltet sichtbar. Je Anbieter nur einen laufenden Abruf teilen. Nach Abschluss Revision und Aktivstatus erneut prüfen. Keine Antwort darf die Liste eines inzwischen gewählten anderen Anbieters überschreiben.
4. Prüffälle anhand lokaler JSON-Beispiele durchgehen. Gleiche Modell-ID bei A und B ergibt zwei getrennte Zeilen. Der Preis 0.15 je Million bleibt 0.15. Fehlendes supportsFunctionCalling ergibt unbekannt, false ergibt gesperrt. Ein erfolgreicher Katalog und 401 bei der Schlüsselprüfung ergeben einen sichtbaren Katalog mit ungültigem Schlüssel.

## Report-Back

- **Ergebnis** – Unter Agent → Modellanbieter öffnet „Modellkatalog“ die Modelle des gewählten Anbieters. Die Ansicht zeigt Kontext, Tools und USD je Million Tokens für Eingabe, Ausgabe und Cache. Fehlende Angaben erscheinen als „Unbekannt“. Die Tabelle zeigt maximal 25 Modelle pro Seite. Offline-Modelle sind gekennzeichnet.
- **Abruf und Speicherung** – Der Core bündelt laufende Abrufe je Anbieter und verwirft Antworten nach Änderung der Revision oder Deaktivierung. Migration 039 speichert den letzten erfolgreichen Katalog mit Zeitpunkt und Revision. Eine gültige leere Liste ersetzt den Bestand. Nach einem Abruffehler bleibt der letzte Bestand desselben Anbieters als veraltet sichtbar, auch nach einem Schlüsselwechsel. Die Antwort führt die Revision des Bestands separat. Abrufe nutzen HTTPS ohne Weiterleitung, das Drei-Sekunden-Zeitlimit von LM Studio und ein Limit von 2 MiB auf dem gelesenen Antwortkörper.
- **Felder und Einheiten** – Der öffentliche Venice-Katalog lieferte `availableContextTokens`, `maxCompletionTokens`, `capabilities.supportsFunctionCalling`, `capabilities.supportsVision` und `offline`. `pricing.input.usd`, `output.usd`, `cache_input.usd` und `cache_write.usd` sind Dezimalwerte in USD je Million Tokens. Bei `extended` oder einer unbekannten Preisstruktur bleiben die Preise unbekannt. Bei `cache_write_1h` bleibt der Cache-Schreibpreis unbekannt. Der generische Adapter liest Modell-IDs und filtert bekannte Nicht-Texttypen. Er hat kein festgelegtes Preisfeld oder Preisformat pro Token. [Venice-Modellkatalog](https://docs.venice.ai/api-reference/endpoint/models/list)
- **Schlüsselprüfung** – Nur die normalisierte Venice-Adresse aktiviert die separate Prüfung über `GET /api_keys/rate_limits`. `data.accessPermitted` meldet, ob Zugriff besteht. HTTP 401 ergibt „Ungültig“. Andere Anbieter bleiben ungeprüft. [Venice-Kontingent und Schlüsselstatus](https://docs.venice.ai/api-reference/endpoint/api_keys/rate_limits)
- **Lokale Probe** – Fünf Prüffälle mit JSON-Beispielen und eigener SQLite-Datei bestätigten getrennte Bestände bei gleicher Modell-ID, exakte Dezimalpreise, „Unbekannt“ bei fehlenden Tools und „Gesperrt“ bei `false`. Ein simuliertes HTTP 401 ließ den Katalog sichtbar. Die weiteren Fälle bestätigten Wiederanlauf mit veraltetem Bestand, Ersetzen durch eine leere Liste, Bündelung paralleler Aufrufer und Verwerfen verspäteter Ergebnisse. Die Probe verwendete keinen echten Schlüssel, keine bezahlten Aufrufe und keine produktive Datenbank.
- **Prüfumfang** – Die Einstellungen wurden über die Prüfkette geprüft. 🟡 Die Darstellung in der laufenden Desktop-App und die authentifizierte Venice-Schlüsselprüfung wurden nicht live geprüft.
- **Prüfkette** – `pnpm bindings` erzeugte die Katalog- und Prüfstatus-Typen. `scripts/check.ps1` meldete nach der letzten Codeänderung `exit 0`.
