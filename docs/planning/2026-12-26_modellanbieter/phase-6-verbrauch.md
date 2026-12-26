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

## Ablauf und Prüffälle

1. In db/cloud_costs.rs die Projektion je attemptId vor dem Verknüpfen mit Session oder Station bilden. Keine Vervielfachung durch Nachrichten, Unteragenten oder mehrere Stationszeilen. Summen aus dem Journal bilden, nie aus gerundeten Anzeigewerten. Gelöschte Sessions bleiben im Gesamtbudget enthalten. Historische Belege verwenden den Namen zum Anfragezeitpunkt.
2. Vier Gruppen getrennt ausgeben. Abgerechnet zeigt USD und DIEM getrennt. Offen oder reserviert zeigt gebundene USD und Anzahl unbekannter Beträge. Geschätzt zeigt ausschließlich abgeleitete Werte als Zusatzinformation ohne erneute Budgetbelastung. Freigegeben trägt nichts bei. Beträge erst bei der Anzeige runden. Fehlende Cache-Werte als unbekannt kennzeichnen. Bei gemischter Datenlage Teilsummen markieren.
3. Beispiel für den Abgleich von Beleg, Station und Gesamtvergleich. Versuch A derselben Station meldet 1000 Eingabe inklusive 200 Cache, 100 Ausgabe und 0,01 USD. Versuch B eines Unteragenten meldet 0 USD und 0,02 DIEM. Versuch C bleibt mit 0,03 USD reserviert. Ergebnis bei 0,10 USD Tageslimit sind 0,01 USD und 0,02 DIEM abgerechnet, 0,03 USD gebunden und 0,06 USD frei. Für A erscheinen 800 ungecachte Eingabetoken. Erneutes Laden ändert keine Summe.
4. Bei einem Abschluss im Autark-Kindprozess die Anzeige über die bestehende Aktualisierung des Sessionverlaufs neu laden, zusätzlich beim Öffnen und bei Turnende einschließlich Fehler und Abbruch. Keine globale Dauerabfrage. Im Report-Back die tatsächlich geprüften Fälle von nicht ausgeführten Live-Proben trennen. Vor der Archivierung jede finale Anforderung einer konkreten Fundstelle zuordnen.

## Report-Back
