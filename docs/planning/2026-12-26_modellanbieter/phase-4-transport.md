# Phase 4 – Autark mit Cloud-Modellen verbinden

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind agents/claude/{local,process}.rs, agents/standalone.rs, standalone/{llm,turn,compact,print,subagent}.rs. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Alle kostenpflichtigen Aufrufe laufen durch dieselbe Buchung. LM Studio behält seinen bisherigen Pfad.

## Aufgaben

- [x] LocalBackend löst bisher LM Studio für zwei Programme auf. In agents/claude/local.rs für standalone die Cloud-Referenz vor dem lokalen Lookup auflösen. Nur IDs und Sitzungsbezug an den Autark-Prozess übergeben. Anbieter und Limit aus derselben SQLite-Datei lesen, Schlüssel erst beim Senden aus dem Windows-Speicher holen. Keine Weitergabe an Werkzeuge, Umgebungsvariablen oder Argumente.
- [x] ChatRequest in standalone/llm.rs um das Ziel ergänzen. Lokal weiterhin /v1/chat/completions, Cloud ausschließlich /chat/completions relativ zur versionierten Basis. Bearer nur an gespeichertes Ziel. In complete vor jedem Versuch reservieren, Ausgabelimit senden, automatische Weiterleitungen und verdeckte Wiederholungen ausschließen. Alle Aufrufer einschließlich Verdichtung, Unteragenten und Druckmodus übernehmen das Ziel.
- [x] Completion erfasst zusätzlich Cache-Lesen und -Schreiben sowie Kosten. SSE auch bei leeren choices bis zum Ende verarbeiten, kumulative usage einmal lesen. Venice cost.usd und cost.diem getrennt auswerten. Bei ungesichertem Kostenfeld unter Limit für Venice nicht gestreamte Antwort verwenden. Tool-IDs, Abbruch, Kontext und Bilder beachten. 401/402/429 und Budgetstopp ohne Schlüssel, Rohantwort oder automatischen Anbieterwechsel melden.
- [x] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Ablauf und Prüffälle

1. Das interne Ziel in dieser Phase als Local oder Cloud(providerId, revision, modelId, sessionId, stationId?) abbilden. Die öffentliche Auswahl folgt in Phase 5. Bis dahin bleibt der Produktionspfad lokal. Standalone erhält nur den Verweis, niemals die Zugangsdaten. Datenbank über den bestehenden App-Datenpfad ohne zweite Migration öffnen. Bei fehlender Zuordnung keinen kostenpflichtigen Hilfsaufruf starten.
2. In standalone/llm.rs complete als einzigen Versandweg erhalten. Reihenfolge festlegen. Ziel und Fähigkeiten prüfen, Request serialisieren, Schlüssel lesen, reservieren, Abbruch prüfen, markSent, genau einmal senden, Abrechnung abschließen, erst danach Tool-Aufrufe freigeben. Bei Fehler nach markSent offen buchen, sofern kein eindeutiger Beleg vorliegt. Bei Buchungsfehler keine Wiederholung oder Werkzeuge starten. In turn.rs, compact.rs und print.rs jeweils Ziel übergeben, in subagent.rs denselben Abrechnungsbezug übernehmen. Lokale Aufrufe berühren das Journal nicht.
3. Für Venice mit aktivem Limit stream=false und stream_options weglassen. JSON aus choices[0].message einschließlich tool_calls lesen, usage und cost vom Wurzelobjekt getrennt auswerten. Sonst SSE über read_stream und apply_chunk. usage und cost vor der Auswahl von choices auslesen. Letzten vollständigen kumulativen Wert verwenden, keine Addition von Momentaufnahmen. usage.prompt_tokens_details.cached_tokens ist Teil von prompt_tokens. Fehlende Felder bleiben unbekannt. Nur explizite Beträge als Istkosten speichern.
4. Cloud-Stream erst bei [DONE] als vollständig behandeln. finish_reason beendet die Abrechnung nicht. Bei EOF, Abbruch oder ungültigem JSON keine unfertigen Tool-Argumente ausführen. Fehlercode auf lokale Meldung abbilden. Rohtext aus error_text nicht an UI, Verlauf oder Log reichen. Kostenbeleg unabhängig vom Erfolg des Modellinhalts verbuchen. Keine stillen Fallbacks.
5. Prüffälle aus lokalen Antworten nachverfolgen. Zwei Fragmente desselben Tool-Index ergeben einen Aufruf. Ein Schlussblock mit choices=[] und usage nach finish_reason wird berücksichtigt. EOF vor [DONE] führt zu keinem Werkzeugaufruf. Ein JSON-Betrag von 0 USD und positivem DIEM löst die USD-Reservierung auf. Ein fehlender Betrag tut das nicht.

## Report-Back

- Turn, Verdichtung, Subagent, Druckmodus und WebFetch verwenden dasselbe Modellziel über `llm::complete`. Der Autark-Prozess erhält die Cloud-Referenz und öffnet die App-Datenbank ohne Migration. Phase 5 bindet die öffentliche Auswahl an diese Referenz. LM Studio läuft über seinen lokalen Endpunkt.
- Jeder Cloud-Versuch reserviert vor dem Versand in SQLite, sendet einmal an die gespeicherte HTTPS-Basis und verbucht die Antwort vor der Werkzeugfreigabe. Ein fehlender USD-Beleg hält die Reservierung offen. Bei Venice mit aktiver Grenze wird JSON mit `max_completion_tokens` angefordert. Das Ausgabelimit umfasst dort auch Reasoning. [Venice Chat Completions](https://docs.venice.ai/api-reference/endpoint/chat/completions)
- Zehn lokale Prüffälle bestanden. Abgedeckt sind Tool-Fragmente und -Kennungen, kumulative Usage im SSE-Schlussblock, EOF, ungültiges JSON, Abbruch, getrennte USD- und DIEM-Beträge, offene Reservierung bei fehlendem USD, Budgetstopp vor Versandfreigabe und feste Anbieterfehler. Der Prüflauf verwendet lokale Antwortkörper und ein separates SQLite-Journal im Arbeitsspeicher. `scripts/check.ps1 -SkipFormat` endete mit `exit 0`. Die IPC-Typen blieben unverändert.
- 🟡 Cloud-Versand mit einem echten Anbieter und dessen Abrechnung sind ungeprüft. Ein bereits blockierender Cloud-HTTP-Lesevorgang greift den Abbruch beim nächsten Leseergebnis oder nach seinem Zeitlimit von 120 Sekunden auf. Fehlen Katalogwerte, verwendet Autark 8.192 Token für die lokale Kontextplanung und 4.096 als Ausgabelimit. Eine aktive Kostengrenze erfordert weiterhin eine belegte Obergrenze.
