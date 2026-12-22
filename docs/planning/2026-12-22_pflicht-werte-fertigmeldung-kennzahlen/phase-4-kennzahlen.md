# Phase 4: Werkzeug-Weiche reparieren, Kennzahlen-Werkzeug

Rating: standard.

## Kontext

- [README.md](README.md): Kontrakt „Werkzeug“ und „Fertigmeldung“ (Tabelle `station_completion_calls` aus Phase 3), Konfidenz 2.
- `src-tauri/src/mcp_access/rpc.rs:130`: Ein Aufruf erreicht einen Werkzeugsatz nur, wenn `name.starts_with(set.prefix())` gilt und der Name in `set.tools()` steht; sonst „Unbekanntes Werkzeug: {name}“. `tools/list` (≈ 98, `set.offered(app)`) prüft das Präfix nicht.
- `src-tauri/src/consumption/tools.rs`: Präfix `"consumption_"` (≈ 39), Liste der Werkzeuge 42–103 (`quota_history` ≈ 84, `context_probe`), Namen 21–27, Verteilung 113–122. Folge: `quota_history` und `context_probe` werden angeboten, aber nie erreicht.
- `src-tauri/src/mcp_access/mod.rs` ≈ 52: Registrierung der Werkzeugsätze.
- Datenquellen: `station_hook_runs` (`db/migrations/028_station_hook_runs.sql`; Auswertung `db/station_hook_runs.rs`, Funktion `stats`, genutzt von `src-tauri/examples/station-hooks-probe.rs` ≈ 135–143), `implementation_phases` und `implementation_stations` (`017_implementations.sql` mit Nachträgen 018, 025, 027, 029, 032, 033), `quota_samples` (`026_consumption.sql` 52–61, Leser `db/quota.rs` ≈ 47 `samples_since`), die Verbrauchs-Zusammenfassungen je Session, aus denen `consumption_rules` und `consumption_whatif` rechnen, die gespeicherten Planänderungen aus `implementation/changes.rs`.
- Fehlerklassen gelesen: Rust (siehe README), SQLite (keine einschlägig).

## Abnahmekriterien

1. `quota_history` und `context_probe` antworten mit ihrem Ergebnis statt mit „Unbekanntes Werkzeug“. Beleg: Aufruf über die MCP-Probe aus `docs/probes.md` gegen eine Datenbank-Kopie, Ausgabe im Report-Back.
2. Ein Name, den kein Satz kennt, antwortet weiter mit „Unbekanntes Werkzeug: {name}“; kein Werkzeugname kommt in zwei Sätzen vor (Liste im Report-Back).
3. `consumption_kpis` steht in der Werkzeugliste und liefert für `range_days` 30 gegen eine Datenbank-Kopie sechs Blöcke, zusammen höchstens 80 Zeilen:
   1. **Kosten je Stufe und Modell:** Sitzungen, Dollar, Anteil, Median der höchsten Kontextgröße; freie Sitzungen als eigene Zeile.
   2. **Schleifen je Phasenart** (Phase mit Review-Station, Phase ohne, Merge-Review-Phase): Zahl der Phasen, Reviews je Phase, Fix-Runden je Phase, Anteil der ersten Reviews mit Fix-Runde; darunter Fix-Runden je Phase für die letzten sechs Kalenderwochen.
   3. **Stations-Schritte:** je Gruppe und Schritt Läufe, in Ordnung, gescheitert, übersprungen, Median der Dauer, häufigster Grund der Übersprungenen. Die Zahlen stimmen mit `station-hooks-probe stats <Kopie> --tage 30` überein.
   4. **Fertigmeldungen:** Aufrufe, abgewiesen, vorgemerkt, je Grund aus `station_completion_calls`; vor dem ersten Eintrag die Zeile „noch keine Daten (ab Version mit Phase 3)“.
   5. **Kontingent:** gesperrte 5-Stunden-Fenster je Kalenderwoche (sechs Wochen) und der 90-Prozent-Wert der 5-Stunden-Auslastung der letzten Woche.
   6. **Planänderungen:** Zahl der Änderungen, Zahl der Umsetzungen mit mindestens einer, hinzugefügte Phasen.
4. `range_days` außerhalb 1–90 wird mit einer Meldung abgelehnt, die den erlaubten Bereich nennt.

## Checkliste

- [ ] Alle Werkzeugnamen aller Sätze auflisten, Doppelte ausschließen (Konfidenz 2); dann in `rpc.rs` die Präfix-Bedingung entfernen. Wird `prefix()` danach nirgends mehr gebraucht, die Methode und ihre Implementierungen entfernen.
- [ ] `consumption_kpis`: Name, Schema und Verteilung in `consumption/tools.rs`; Berechnung in einem eigenen Modul `src-tauri/src/consumption/kpis.rs`, SQL in `src-tauri/src/db/` nach dem Namensschema der Code-Map. Block 3 ruft die vorhandene Funktion `stats` auf, statt sie nachzubauen.
- [ ] Phasenart für Block 2 aus den Stationen der Phase ableiten (Stufe „Merge-Review“ vorhanden; sonst Stufe „Review“ vorhanden; sonst ohne).
- [ ] Lauf gegen eine Datenbank-Kopie (`scripts/db-copy.ps1`), Ausgabe aller sechs Blöcke in den Report-Back; Abgleich von Block 3 mit `station-hooks-probe stats`.
- [ ] `docs/probes.md`, Code-Map, Glossar; `scripts/check.ps1` grün.

## Report-Back
