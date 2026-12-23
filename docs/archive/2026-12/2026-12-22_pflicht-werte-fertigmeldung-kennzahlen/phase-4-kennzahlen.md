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

- [x] Alle Werkzeugnamen aller Sätze auflisten, Doppelte ausschließen (Konfidenz 2); dann in `rpc.rs` die Präfix-Bedingung entfernen. Wird `prefix()` danach nirgends mehr gebraucht, die Methode und ihre Implementierungen entfernen.
- [x] `consumption_kpis`: Name, Schema und Verteilung in `consumption/tools.rs`; Berechnung in einem eigenen Modul `src-tauri/src/consumption/kpis.rs`, SQL in `src-tauri/src/db/` nach dem Namensschema der Code-Map. Block 3 ruft die vorhandene Funktion `stats` auf, statt sie nachzubauen.
- [x] Phasenart für Block 2 aus den Stationen der Phase ableiten (Stufe „Merge-Review“ vorhanden; sonst Stufe „Review“ vorhanden; sonst ohne).
- [x] Lauf gegen eine Datenbank-Kopie (`scripts/db-copy.ps1`), Ausgabe aller sechs Blöcke in den Report-Back; Abgleich von Block 3 mit `station-hooks-probe stats`.
- [x] `docs/probes.md`, Code-Map, Glossar; `scripts/check.ps1` grün.

## Report-Back

Umgesetzt: Präfix-Bedingung samt `ToolSet::prefix` entfernt (Weiche jetzt `rpc::set_for`), `consumption_kpis` in `consumption/kpis.rs` mit Abfragen in `db/consumption_kpis.rs`, `StepStats` um den häufigsten Übersprung-Grund ergänzt.

Belegt: Prüfkette `exit 0`, 85 Rust-Tests grün.

- AK 1: `quota_history` und `context_probe` findet die Weiche (`mcp-probe names`); die Funktionen dahinter liefern gegen eine Datenbank-Kopie (`consumption-probe quota` bzw. `context`: Startkontext 36900 Tokens).
- AK 2: 38 Namen in sieben Sätzen, doppelt: keiner (`artifact_` 2, Verbrauch 8 samt `quota_history` und `context_probe`, `design_` 4, `implementation_` 6, `report_` 3, `skin_` 13, `vault_` 2). `gibt_es_nicht` → „Unbekanntes Werkzeug: gibt_es_nicht“.
- AK 3, Block 3: Läufe, gescheitert, übersprungen und Median aller neun Schritte stimmen mit `station-hooks-probe stats <Kopie> --tage 30` überein.
- AK 4: `--days 91` und `--days 0` → „range_days muss zwischen 1 und 90 liegen, nicht …“.

Abweichungen vom Plan:

- Die MCP-Probe aus AK 1 spricht nur gegen die laufende App. Stattdessen hat sie den Unterbefehl `names` bekommen, der ohne App dieselbe Weiche fragt.
- Als gesperrt zählt ein Fenster mit 100 % Auslastung. Das Kennzeichen `limited` eines Messpunkts steht schon bei Vorwarnungen ab rund 90 %.
- Mitbehoben: Die Messquellen melden dasselbe Fenster-Ende auf die Sekunde verschieden; `quota_history` führte solche Fenster doppelt. `quota_windows` rundet jetzt auf die Minute.

Offen:

- 🟡 Laufzeit ungeprüft: der Aufruf der drei Werkzeuge über den MCP-Zugang der App.
- 🟡 Die Spalte „Limit“ von `quota_history` zeigt „ja“ auch bei bloßen Vorwarnungen (unverändert).
- 🟡 Wochen aus der Zeit vor den Messpunkten (hier 2026-W47) enthalten nur Limit-Treffer aus alten Transkripten und zeigen deshalb jedes Fenster als gesperrt.

Ausgabe gegen die Kopie (`consumption-probe kpis`, 30 Tage, 46 Zeilen):

```text
# Kennzahlen der letzten 30 Tage

## Kosten je Stufe und Modell (Kontext-Spitze: Median)
- Umsetzung · opus: 28 Sitzungen, 215,69 $, 38,9 %, Kontext-Spitze 227k
- Umsetzung · sonnet: 67 Sitzungen, 197,08 $, 35,5 %, Kontext-Spitze 160k
- Schlussprobe · opus: 2 Sitzungen, 27,73 $, 5,0 %, Kontext-Spitze 305k
- Vorbereitung · sonnet: 1 Sitzungen, 0,73 $, 0,1 %, Kontext-Spitze 108k
- freie Sitzungen: 38 Sitzungen, 113,29 $, 20,4 %, Kontext-Spitze 178k

## Schleifen je Phasenart
- mit Review: keine Phasen
- ohne Review: 206 Phasen, 0,00 Reviews je Phase, 0,00 Fix-Runden je Phase, erstes Review mit Fix-Runde –
- Merge-Review: keine Phasen
Fix-Runden je Phase nach Kalenderwoche des Phasenbeginns:
- 2026-W47: 0,00 (0 in 56 Phasen)
- 2026-W48: keine Phasen
- 2026-W49: 0,00 (0 in 44 Phasen)
- 2026-W50: 0,00 (0 in 64 Phasen)
- 2026-W51: 0,00 (0 in 67 Phasen)
- 2026-W52: 0,00 (0 in 31 Phasen)

## Stations-Schritte (Gruppe · Zeitpunkt · Schritt)
- EduQuest · gate · Lint und Build: 16 Läufe, 16 ok, 0 gescheitert, 0 übersprungen, Median 16628 ms
- Tresor · gate · Syntax: 25 Läufe, 25 ok, 0 gescheitert, 0 übersprungen, Median 19218 ms
- Tresor · start · Letzte Commits: 80 Läufe, 80 ok, 0 gescheitert, 0 übersprungen, Median 104 ms
- Tresor · start · Status: 80 Läufe, 80 ok, 0 gescheitert, 0 übersprungen, Median 104 ms
- verwalter · start · Fetch: 21 Läufe, 21 ok, 0 gescheitert, 0 übersprungen, Median 858 ms
- verwalter · start · Letzte Commits: 21 Läufe, 21 ok, 0 gescheitert, 0 übersprungen, Median 104 ms
- verwalter · start · Plan und Phase: 20 Läufe, 20 ok, 0 gescheitert, 0 übersprungen, Median 365 ms
- verwalter · start · Status: 21 Läufe, 21 ok, 0 gescheitert, 0 übersprungen, Median 106 ms
- verwalter · start · Worktrees: 21 Läufe, 21 ok, 0 gescheitert, 0 übersprungen, Median 56 ms

## Fertigmeldungen
- noch keine Daten (ab Version mit Phase 3)

## Kontingent (5-Stunden-Fenster, gesperrt = 100 %)
- 2026-W47: 8 gesperrt, 8 Fenster mit Messpunkten
- 2026-W48: keine Messpunkte
- 2026-W49: 4 gesperrt, 11 Fenster mit Messpunkten
- 2026-W50: 6 gesperrt, 21 Fenster mit Messpunkten
- 2026-W51: 3 gesperrt, 17 Fenster mit Messpunkten
- 2026-W52: 3 gesperrt, 8 Fenster mit Messpunkten
- 90-Prozent-Wert der Fenster-Spitzen, letzte 7 Tage: 100,0 %

## Planänderungen
- 17 Änderungen in 11 Umsetzungen, 30 Phasen hinzugefügt
```
