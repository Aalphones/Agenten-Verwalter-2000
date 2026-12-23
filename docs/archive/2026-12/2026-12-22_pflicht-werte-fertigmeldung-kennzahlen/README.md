# Pflicht-Werte der Stations-Skripte, Modell des Folge-Reviews, Fertigmeldung, Kennzahlen

Vier Änderungen aus der Auswertung der Stations-Läufe vom 22.12.2026 (30 Tage, Kopie der Datenbank). (1) Fehlt einer Phase ein Wert, den die Stations-Skripte brauchen, lässt der Verwalter den Schritt aus und meldet beim Anlegen nur eine Warnung: Die Hygiene-Sperre des Projekts facepass wurde in 31 von 56 Läufen übersprungen, die CI-Sperre je Phase in 29 von 48, jeweils mit dem Grund „{vars.repo} fehlt“ oder „{vars.goal} fehlt“. (2) Das erneute Review nach einer Fix-Runde läuft immer auf dem Modell des ersten Reviews; es prüft aber nur die Vorbefunde und den Fix. (3) Die Fertigmeldung wurde in einer Woche 164-mal abgewiesen (von 389 Aufrufen): 100-mal, weil die Gate-Schritte noch liefen, 41-mal wegen eines Formfehlers in einer Notiz. Jede Abweisung kostet eine weitere Runde bei vollem Kontext. (4) `quota_history` und `context_probe` stehen in der Werkzeugliste, jeder Aufruf endet mit „Unbekanntes Werkzeug“; Kennzahlen über alle Umsetzungen gibt es nur als Handabfrage.

## Phasen

| # | Phase | Datei | Rating | Status |
|---|---|---|---|---|
| 1 | Pflicht-Werte der Stations-Skripte | [phase-1-pflicht-werte.md](phase-1-pflicht-werte.md) | standard | complete |
| 2 | Modell des Folge-Reviews je Phase | [phase-2-folge-review-modell.md](phase-2-folge-review-modell.md) | standard | complete |
| 3 | Fertigmeldung: Notizen retten, bei laufendem Gate vormerken | [phase-3-fertigmeldung.md](phase-3-fertigmeldung.md) | heikel | complete |
| 4 | Werkzeug-Weiche reparieren, Kennzahlen-Werkzeug | [phase-4-kennzahlen.md](phase-4-kennzahlen.md) | standard | complete |

Reihenfolge: 1, 2, 3, 4 nacheinander. 1 und 2 ändern dieselben Dateien (`implementation/tools.rs`, `implementation/model.rs`, `db/implementations.rs`); 3 ändert `complete_station` und legt die Tabelle an, die 4 auswertet.

## Für jede Phase

- 🔴 **Die App nicht starten**, weder `pnpm tauri dev` noch die gebaute exe; sie arbeitet auf dem echten Datenordner. Geprüft wird über die Prüfkette (`scripts/check.ps1`), über Proben gegen eine Datenbank-Kopie im Scratchpad (`scripts/db-copy.ps1`, `docs/probes.md`) und durch Lesen des Codes gegen die Abnahmekriterien. Was sich nur im Betrieb zeigt, steht im Report-Back als „Laufzeit ungeprüft“.
- Keine neuen automatisierten Tests (Profil des Projekts). Bestehende Tests, etwa `src-tauri/src/implementation/tests.rs`, müssen weiter übersetzen: neue Felder und Parameter dort nachziehen.
- Kein Attribut `#[cfg(debug_assertions)]` in neuem Code; was nur im Debug-Bau wirken soll, fragt `cfg!(debug_assertions)` zur Laufzeit ab (Fehlerklasse Rust: ein so gesperrtes Modul fehlt im Release-Bau, die Prüfkette baut nur Debug).
- Zeilennummern in den Phasen-Dateien stammen vom Stand `20cdf31d` (v1.1.0) bzw. sind dort mit „≈“ markiert; vor dem ersten Edit jede Fundstelle per Grep auf den genannten Funktionsnamen bestätigen.
- Nach Änderungen an Typen, die die Tauri-Grenze überqueren: `pnpm bindings`.
- Commits direkt auf `main`, gepusht; Code-Map, Glossar, `docs/stations-skripte.md` und betroffene Konventionen im selben Commit.
- ADR-Nummern dieses Plans: 101 (Phase 1), 102 (Phase 3). Migrationen: je Phase die nächste freie Nummer nach dem höchsten Dateinamen unter `src-tauri/src/db/migrations/` zum Zeitpunkt der Umsetzung (Stand heute: 034 ist die höchste).

## Kontrakt

Namen sind verbindlich; spätere Phasen bauen darauf.

**Manifest `.verwalter/stationen.json` (Phase 1):** neues optionales Feld auf oberster Ebene `"required_vars": ["goal", "task", "repo"]`, eine Liste von Schlüsseln nach dem Muster der `vars` (`^[a-z][a-z0-9_]{0,31}$`). Fehlt das Feld, gilt das heutige Verhalten.

**Phase einer Umsetzung (Phase 2):** neues optionales Feld `followup_review_model` mit denselben Werten wie `fix_model` (`fable`, `opusplan`, `opus`, `sonnet`, `haiku`), in `implementation_create` und `implementation_set_phases`.

**Fertigmeldung (Phase 3):** neuer Zustand „vorgemerkt“. Tabelle `pending_station_completions (station_id TEXT PRIMARY KEY, payload TEXT NOT NULL, created_at INTEGER NOT NULL)`; `payload` ist das geprüfte Argument-Objekt der Fertigmeldung als JSON. Tabelle `station_completion_calls (id INTEGER PRIMARY KEY, station_id TEXT NOT NULL, at INTEGER NOT NULL, outcome TEXT NOT NULL, reason TEXT)` mit `outcome` aus `ok`, `rejected`, `queued`, `queued_ok`, `queued_failed` und `reason` aus einer festen Liste von Kurzwörtern (`gate_running`, `gate_failed`, `gate_gone`, `result`, `notes`, `report_gap`, `already_done`, `other`).

**Werkzeug (Phase 4):** `consumption_kpis` mit `{ "range_days": integer 1–90, Standard 30 }`, Antwort als Text.

## Finale Abnahmekriterien

1. Ein Projekt, dessen Manifest `required_vars` nennt, kann keine Umsetzung und keine angehängte Phase mehr speichern, der einer dieser Werte fehlt; die Abweisung nennt Phase und fehlende Werte. Ohne das Feld ändert sich nichts.
2. Eine Phase mit `followup_review_model` bekommt nach einer Fix-Runde ein erneutes Review auf diesem Modell; ohne das Feld ändert sich nichts.
3. Eine Fertigmeldung bei laufendem Gate wird nicht abgewiesen, sondern vorgemerkt und nach grünem Gate ohne weiteren Aufruf wirksam; nach rotem Gate bekommt die Session die Ausgabe als Nachricht. Eine Notiz mit Formfehler lehnt die Fertigmeldung nicht mehr ab.
4. `quota_history` und `context_probe` antworten; `consumption_kpis` liefert die sechs Blöcke aus Phase 4.
5. Prüfkette grün, bestehende Tests übersetzen und laufen.

## Von mir gesetzt

- **Pflicht-Werte stehen im Manifest, nicht „jeder Platzhalter ist Pflicht“.** Grund: Schritte wie „Kontrakt“ brauchen `{vars.wiki}`, den schlanke Pläne zu Recht nicht haben; eine Abweisung bei jedem fehlenden Platzhalter würde sie aussperren. Für die übrigen Platzhalter bleibt die heutige Warnung.
- **Erben nur bei eindeutigem Schlüssel.** Eine angehängte Phase, deren Schlüssel aus den Ziffern einer vorhandenen Phase plus Buchstaben besteht (`3b` zu `3`), übernimmt deren fehlende Pflicht-Werte. Jede andere Phase ohne Pflicht-Wert wird abgewiesen.
- **Das Folge-Review-Modell gilt für jede Stufe, die in der Phase eine Fix-Runde auslöst** (Review wie Merge-Review). Ob es gesetzt wird, entscheidet der Planer je Phase; die Oberfläche zeigt das Feld nicht (wie bei `fix_model`, ADR 095).
- **Text über 1500 Zeichen in einer Notiz und ein `result` über 200 Zeichen lehnen weiter ab.** Kürzen würde Inhalt still verlieren.
- **Die Vormerkung überlebt einen Neustart** (eigene Tabelle); beim Start läuft das Gate für vorgemerkte Stationen neu.
- **Abweisungen und Vormerkungen werden ab Phase 3 gezählt** (Tabelle `station_completion_calls`), statt sie in Phase 4 aus gespeicherten Chat-Ergebnissen zu lesen.

## Konfidenz

1. **Vormerken und Gate-Ende können sich überholen** (Phase 3): Das Gate wird grün, während die Fertigmeldung ihre Vormerkung speichert. Check: Vormerken und Abholen laufen unter derselben Sperre wie die Slots in `implementation/background.rs` (`StationGates`); nach dem Speichern der Vormerkung wird der Slot ein zweites Mal gelesen. In der Phase am Code belegen, im Report-Back die Stelle nennen.
2. **Ob alle Werkzeugsätze ohne Präfix-Bedingung eindeutig bleiben** (Phase 4): Check: alle Namen aus `mcp_access/mod.rs` (Registrierung ab ≈ Zeile 52) auflisten und auf Doppelte prüfen, bevor die Bedingung fällt.
3. **Welche Manifeste eine Umsetzung mit mehreren Repositories prüft** (Phase 1): Check: dieselbe Quelle nehmen, die `vars_warning` (`implementation/tools.rs:322`) über `needs::missing_vars` (`station_hooks/needs.rs:20`) heute auswertet; im Report-Back nennen, welche das ist.

## Folgearbeit außerhalb dieses Repos

- Nach dem Release mit Phase 1: im Projekt facepass `required_vars` in `.verwalter/stationen.json` eintragen. 🔴 Nicht vorher: Das Manifest wird mit `deny_unknown_fields` gelesen, ein älterer Verwalter lehnt die Datei mit dem neuen Feld ab.
- Nach dem Release mit Phase 2: der Planungs-Skill des Projekts facepass setzt `followup_review_model: "sonnet"` für Plan-Phasen mit Review, nicht für Merge-Review-Phasen.
- Nach dem Release mit Phase 4: die Skills `session-review` und `audit` der Nutzer-Ebene beginnen mit `consumption_kpis`.

## Summary

Abgeschlossen am 23.12.2026, alle vier Phasen `complete`, Release `v1.4.0`. Fehlende Pflicht-Werte lehnen das Anlegen ab, das erneute Review kann ein eigenes Modell bekommen, eine Fertigmeldung bei laufendem Gate wird vorgemerkt, `quota_history` und `context_probe` antworten, `consumption_kpis` ist neu.

Finale Abnahmekriterien: 1–3 am Code gelesen (Laufzeit ungeprüft, Einzelheiten in den Report-Backs), 4 gegen eine Datenbank-Kopie ohne MCP-Zugang der App belegt, 5 Prüfkette `exit 0` und 85 Tests grün.

## Files touched

`src-tauri/src/implementation/` (neu `required_vars.rs`, `completion.rs`), `src-tauri/src/station_hooks/`, `src-tauri/src/report/tools.rs`, `src-tauri/src/mcp_access/`, `src-tauri/src/consumption/` (neu `kpis.rs`), `src-tauri/src/db/` (neu `station_completions.rs`, `consumption_kpis.rs`, Migrationen 035 und 036), Proben unter `src-tauri/examples/`, ADR 101 und 102, Code-Map, Glossar, `docs/probes.md`.

## Commits

`b8b63f66` (Phase 1), `5df86a07` (Phase 2), `28121187` (Phase 3), `a7595e0e` und `573df7d6` (Phase 4).

## Deviations from plan

Je Phase im Report-Back; die wichtigste in Phase 4: statt der MCP-Probe gegen die laufende App fragt `mcp-probe names` die Weiche ohne App.

## Follow-ups

- Laufzeit in der App ungeprüft: alle vier Phasen. Wege zur Prüfung in den Report-Backs.
- Die Folgearbeit außerhalb dieses Repos (Abschnitt oben) ist seit dem 23.12.2026 erledigt.
- Die Spalte „Limit“ von `quota_history` zeigt „ja“ auch bei Vorwarnungen.
