# Phase 6 – Verbrauch anzeigen und Auslieferung abschließen

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind commands/consumption.rs, consumption/, db/{consumption,cloud_costs}.rs, src/features/consumption/{ConsumptionOverview,ImplementationConsumption,StationConsumptionTable,ConsumptionCompare}.tsx, docs/conventions/releases.md. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Session, Station und Gesamtvergleich stimmen mit dem Anfragejournal überein. Abo-Auswertungen bleiben unverändert.

## Aufgaben

- [x] Cloud-Summen über Session- und Stations-IDs aus cloud_requests lesen. Bestehende Claude-Filter und gespeicherte Zusammenfassungen nicht als Quelle für Cloud verwenden. Nur einmal pro Anfrage zählen, auch bei Unteragenten. Providername und Modell zum Anfragezeitpunkt anzeigen.
- [x] Beleg, Umsetzung und Vergleich um echte Kosten nach Währung, separate Schätzwerte, offene Beträge, Cache-Tokens und Restbudgets ergänzen. Cache-Leseanteile aus dem Eingabewert herausrechnen, wenn das Format sie einschließt. Fehlende Daten kennzeichnen. Beim Abschluss Live-Ansicht aktualisieren.
- [x] Gesamtabgleich mit den finalen Kriterien einschließlich leerer Anbieterlisten, Neustart, doppelter Modellnamen und paralleler Anfragen dokumentieren. Lokale Antwortbeispiele für Stream und JSON verwenden, keine kostenpflichtigen Live-Aufrufe ohne Auftrag. Plan nach Projektvorgaben abschließen, archivieren und per scripts/release.ps1 veröffentlichen.
- [x] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Ablauf und Prüffälle

1. In db/cloud_costs.rs die Projektion je attemptId vor dem Verknüpfen mit Session oder Station bilden. Keine Vervielfachung durch Nachrichten, Unteragenten oder mehrere Stationszeilen. Summen aus dem Journal bilden, nie aus gerundeten Anzeigewerten. Gelöschte Sessions bleiben im Gesamtbudget enthalten. Historische Belege verwenden den Namen zum Anfragezeitpunkt.
2. Vier Gruppen getrennt ausgeben. Abgerechnet zeigt USD und DIEM getrennt. Offen oder reserviert zeigt gebundene USD und Anzahl unbekannter Beträge. Geschätzt zeigt ausschließlich abgeleitete Werte als Zusatzinformation ohne erneute Budgetbelastung. Freigegeben trägt nichts bei. Beträge erst bei der Anzeige runden. Fehlende Cache-Werte als unbekannt kennzeichnen. Bei gemischter Datenlage Teilsummen markieren.
3. Beispiel für den Abgleich von Beleg, Station und Gesamtvergleich. Versuch A derselben Station meldet 1000 Eingabe inklusive 200 Cache, 100 Ausgabe und 0,01 USD. Versuch B eines Unteragenten meldet 0 USD und 0,02 DIEM. Versuch C bleibt mit 0,03 USD reserviert. Ergebnis bei 0,10 USD Tageslimit sind 0,01 USD und 0,02 DIEM abgerechnet, 0,03 USD gebunden und 0,06 USD frei. Für A erscheinen 800 ungecachte Eingabetoken. Erneutes Laden ändert keine Summe.
4. Bei einem Abschluss im Autark-Kindprozess die Anzeige über die bestehende Aktualisierung des Sessionverlaufs neu laden, zusätzlich beim Öffnen und bei Turnende einschließlich Fehler und Abbruch. Keine globale Dauerabfrage. Im Report-Back die tatsächlich geprüften Fälle von nicht ausgeführten Live-Proben trennen. Vor der Archivierung jede finale Anforderung einer konkreten Fundstelle zuordnen.

## Report-Back

- Der Verbrauch kommt allein aus `cloud_requests`, gebündelt über den Befehl `cloud_report`. Er erscheint in der Umsetzung (mit Stationstabelle), im Vergleich und als Verbrauchsansicht einer Autark-Session mit Cloud-Modell. Die Claude-Auswertungen sind unverändert.
- Geprüft mit einem temporären, nicht eingecheckten Lauf gegen eine neue Datenbank und den echten Buchungsweg, Antworten lokal als JSON und SSE: 0,01 USD und 0,02 DIEM abgerechnet, 0,03 USD gebunden, 0,06 USD von 0,10 USD frei, 800 ungecachte Eingabetoken bei Versuch A. Session, Umsetzung und Gesamt liefern dieselben Summen, auch nach erneutem Öffnen der Datenbank. Freigegebene Versuche zählen nicht. Leeres Journal ergibt Null. Zwei Anbieter mit derselben Modell-ID bleiben getrennt, eine Umbenennung ändert alte Belege nicht. Zwei parallele Buchungen zählen je einmal. Ein offener Versuch mit Verbrauchsangabe ergibt 0,0022 USD Schätzung ohne Änderung der gebundenen Summe.
- `pnpm bindings` und `scripts/check.ps1` (`exit 0`) sind gelaufen.
- Nicht ausgeführt: Live-Aufruf bei einem Anbieter und die laufende Desktop-Oberfläche, damit auch das Nachladen der Ansicht.

| Finale Anforderung | Fundstelle |
| --- | --- |
| Anbieter ergänzen und entfernen | `src/features/settings/ModelProvidersRow.tsx`, `src-tauri/src/commands/providers.rs` |
| Cloud-Auswahl nur bei eingerichtetem Anbieter | `src/components/ModelPicker.tsx:94` (in den Einstellungen bewusst ohne Cloud-Reiter) |
| Gleiche Wahl nach Neustart | Migration 041, `db/sessions.rs`, `db/implementations.rs` |
| Lokale und gehostete Modelle mit Werkzeugen | `standalone/llm.rs`, `standalone/llm/cloud.rs` |
| Schlüssel außerhalb von Dateien, SQLite, Protokollen, Kindumgebung | `providers/credentials.rs` (Anmeldespeicher), Lesen erst beim Versand und Prüfung der Antwort in `standalone/llm/cloud.rs` |
| Keine automatischen Wechsel oder Abo-Belastungen | feste Anbieterbindung aus Phase 5, `agents/claude/local.rs` |
| Beleg trennt Kosten, Schätzung, offene Buchungen | `db/cloud_report.rs`, `CloudConsumption.tsx` |
| Grenzen sperren vor dem Versand | `db/cloud_costs.rs` (`reserve`, `mark_sent`), `providers/budget.rs` |
