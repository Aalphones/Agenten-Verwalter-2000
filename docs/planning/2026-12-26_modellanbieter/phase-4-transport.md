# Phase 4 – Autark mit Cloud-Modellen verbinden

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind agents/claude/{local,process}.rs, agents/standalone.rs, standalone/{llm,turn,compact,print,subagent}.rs. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Alle kostenpflichtigen Aufrufe laufen durch dieselbe Buchung. LM Studio behält seinen bisherigen Pfad.

## Aufgaben

- [ ] LocalBackend löst bisher LM Studio für zwei Programme auf. In agents/claude/local.rs für standalone die Cloud-Referenz vor dem lokalen Lookup auflösen. Nur IDs und Sitzungsbezug an den Autark-Prozess übergeben. Anbieter und Limit aus derselben SQLite-Datei lesen, Schlüssel erst beim Senden aus dem Windows-Speicher holen. Keine Weitergabe an Werkzeuge, Umgebungsvariablen oder Argumente.
- [ ] ChatRequest in standalone/llm.rs um das Ziel ergänzen. Lokal weiterhin /v1/chat/completions, Cloud ausschließlich /chat/completions relativ zur versionierten Basis. Bearer nur an gespeichertes Ziel. In complete vor jedem Versuch reservieren, Ausgabelimit senden, automatische Weiterleitungen und verdeckte Wiederholungen ausschließen. Alle Aufrufer einschließlich Verdichtung, Unteragenten und Druckmodus übernehmen das Ziel.
- [ ] Completion erfasst zusätzlich Cache-Lesen und -Schreiben sowie Kosten. SSE auch bei leeren choices bis zum Ende verarbeiten, kumulative usage einmal lesen. Venice cost.usd und cost.diem getrennt auswerten. Bei ungesichertem Kostenfeld unter Limit für Venice nicht gestreamte Antwort verwenden. Tool-IDs, Abbruch, Kontext und Bilder beachten. 401/402/429 und Budgetstopp ohne Schlüssel, Rohantwort oder automatischen Anbieterwechsel melden.
- [ ] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Report-Back
