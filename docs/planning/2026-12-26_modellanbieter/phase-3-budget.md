# Phase 3 – Kosten reservieren und verbuchen

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind db/consumption.rs, db/migrations.rs, providers/catalog.rs, src/features/settings/SettingsView.tsx. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Zwei parallele Aufrufe können denselben Restbetrag nicht doppelt erhalten. Unklare Abrechnungen bleiben sichtbar.

## Aufgaben

- [ ] Migration 039 für cloud_limits und cloud_requests gemäß Vertrag. In db/cloud_costs.rs reserve, settle und release mit BEGIN IMMEDIATE und eindeutiger Anfrage-ID implementieren. Belege ohne Kaskadenlöschung, Index auf Startzeit und Status. Gleicher Abschluss wirkt einmal. Kein Netzaufruf in der Transaktion.
- [ ] providers/budget.rs prüft beide Grenzen einschließlich offener Reservierungen. Für eine sichere Obergrenze gesamtes zulässiges Eingabefenster zum höchsten möglichen Tarif plus erzwungenes Ausgabelimit inklusive Reasoning und sämtlicher Zuschläge ansetzen. Bei unklaren Tarifen, veraltetem Preis nach fehlgeschlagenem Aktualisieren, fehlender Ausgabebegrenzung oder unbeschränkten Extras sperren. Bei Limit Katalog vor Reservierung aktualisieren. Überlauf sperrt.
- [ ] Nur nachweislich ungesendete oder sicher kostenfreie Anfragen freigeben. Bei Abbruch, Neustart oder fehlendem Betrag Reservierung halten. Unbekannte Altlast ohne Obergrenze sperrt bei nachträglich aktiviertem Limit im betroffenen Zeitraum. Grenzen bei jeder Reservierung neu lesen. Mit zwei konkurrierenden Transaktionen auf einer Kopie und Datumswechsel nachvollziehen.
- [ ] Unter Modellanbieter zwei optionale USD-Felder, Restbetrag, offene Beträge und Sperrgrund anzeigen. Null sperrt, leer deaktiviert. Lokale Tages- und Monatsgrenzen aus fest gespeicherter Systemzeitzone bei Einrichtung bestimmen, Sommerzeit berücksichtigen.
- [ ] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Report-Back
