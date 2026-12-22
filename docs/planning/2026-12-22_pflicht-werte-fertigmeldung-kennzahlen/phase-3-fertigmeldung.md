# Phase 3: Fertigmeldung rettet Notizen und merkt bei laufendem Gate vor

Rating: heikel (Zustände über Thread-Grenzen, Speichern über einen Neustart).

## Kontext

- [README.md](README.md): Kontrakt „Fertigmeldung“, Konfidenz 1.
- `docs/decisions/092-notizen-in-fertigmeldung.md` und `docs/decisions/094-gate-im-hintergrund.md` (Abschnitt „Entscheidung“, Zeilen 15–20).
- `src-tauri/src/implementation/tools.rs:477` `complete_station` (Werkzeug): Längenprüfung von `result` (479) und `bericht` (481), `prepare_completion_notes` (≈ 503), dann der Aufruf des Kerns (≈ 506).
- `src-tauri/src/report/tools.rs` ≈ 309 `prepare_completion_notes`: sammelt bei 319–328 `notes[{index}]: {message}` und gibt einen Fehler zurück, der den ganzen Aufruf abbricht. Einzelprüfungen: `checked_headline` (≈ 420–423, Text ≈ 38), Auflösen der Stelle (≈ 396–397), `resolves` (≈ 449 und 455), Textlänge (≈ 351).
- `src-tauri/src/report/anchor.rs`: `parse_at` (≈ 45, Fehlertexte ≈ 24 und 61), „Stelle nicht eindeutig“ (≈ 156).
- `src-tauri/src/implementation/mod.rs:243` `complete_station` (Kern), Reihenfolge: Frist und Ansicht → `plan_completion` → Berichtslücke → `collect_gate` (Aufruf 265, Funktion 374) → Abweisung bei laufendem oder verfallenem Gate (≈ 267–276) oder rotem Gate (≈ 278–282) → `store_station_completion` (≈ 286) → Notizen (≈ 287–302) → `collect_closing` (≈ 309) → `on_station_completed` (≈ 314) → `after_completion` (≈ 315).
- `src-tauri/src/implementation/background.rs`: `CALL_BUDGET` 40 s (≈ 16), Verfall 10 min (≈ 19), `StationGates` (≈ 29), `wait_for` (≈ 107–136), `Slot::Finished` (≈ 149–155), `gate_running_text` (≈ 183–190). Kopfkommentar ≈ 5: „Die Threads speichern nie etwas an der Station.“ Diese Zusage ändert die Phase; der Kommentar wird neu geschrieben.
- `src-tauri/src/sessions/registry.rs:1347` `SessionRegistry::send`: startet einen ruhenden Agenten mit der Nachricht (≈ 1448–1456); abgebrochene und fehlerhafte Sessions weist es ab (≈ 1403). Vorbild für einen Aufruf ohne Benutzer: `src-tauri/src/limit_resume/mod.rs` ≈ 187.
- Fehlerklassen gelesen: Rust (siehe README), SQLite (keine einschlägig).

Zweck des Bestands, verstanden: ADR 094 hat das Gate in den Hintergrund gelegt, weil der Aufruf des Werkzeugs nicht länger als rund 40 s warten kann; die Abweisung „in einer Minute erneut melden“ hielt den Kern frei von Zuständen. Der Preis sind wiederholte Aufrufe bei vollem Kontext. Die strenge Notiz-Prüfung aus ADR 092 sollte unverankerte Notizen verhindern; eine abgewiesene Fertigmeldung ist teurer als eine Notiz ohne Anker.

## Abnahmekriterien

Notizen:

1. Eine Notiz ohne Schlagzeile oder mit einer über 80 Zeichen wird gespeichert; die Schlagzeile ist der erste Satz des Textes, an einer Wortgrenze auf höchstens 80 Zeichen gekürzt.
2. Eine Notiz mit unlesbarem `at` oder mit einer Stelle, die nicht oder nicht eindeutig aufgelöst wird, wird ohne Anker gespeichert; ihr Text endet mit ` (Stelle laut Meldung: <at>)`.
3. Eine Notiz mit unbekanntem `resolves` wird ohne diese Zuordnung gespeichert.
4. Die Antwort der Fertigmeldung nennt jede Anpassung in einer Zeile (`Notiz 2: Schlagzeile aus dem Text gebildet.`).
5. Leerer Text, Text über 1500 Zeichen, mehr als die erlaubte Zahl Notizen sowie ein leeres oder zu langes `result` lehnen weiter mit den heutigen Texten ab.

Vormerken:

6. Läuft das Gate bei Ablauf der Wartezeit noch, speichert der Aufruf eine Zeile in `pending_station_completions` und antwortet ohne Fehler: „Vorgemerkt: Die Gate-Schritte laufen noch (seit {n} s). Der Verwalter schließt die Station ab, sobald sie grün sind. Schlagen sie fehl, bekommst du ihre Ausgabe als Nachricht. Melde nicht erneut fertig.“
7. Endet das Gate grün, wird die Station mit den vorgemerkten Angaben abgeschlossen, über denselben Weg wie ein direkter Aufruf ab `store_station_completion` (Folge-Stationen, Notizen, Abschluss-Schritte, `on_station_completed`, `after_completion`); die Zeile der Vormerkung ist danach gelöscht.
8. Endet das Gate rot, bleibt die Station offen, die Vormerkung ist gelöscht, und die Session bekommt über `SessionRegistry::send` die Nachricht „Gate rot, die Station ist nicht abgeschlossen:“ mit der Ausgabe der gescheiterten Schritte und dem Satz „Behebe die Ursache und melde erneut fertig.“ Weist `send` ab (Session abgebrochen oder im Fehler), bleibt die Station offen und der Vorgang steht im Diagnose-Protokoll (`diagnostics::log`, Bereich `session`).
9. Ein zweiter Aufruf der Fertigmeldung während einer Vormerkung antwortet mit dem Text aus 6 und ändert nichts.
10. Nach einem Neustart der App startet für jede Zeile in `pending_station_completions` das Gate neu; danach gilt 7 oder 8.
11. Jeder Aufruf der Fertigmeldung schreibt eine Zeile in `station_completion_calls` mit `outcome` und `reason` laut Kontrakt; das spätere Ende einer Vormerkung schreibt `queued_ok` oder `queued_failed`.
12. Ohne Gate-Schritte im Manifest und bei einem Gate, das innerhalb der Wartezeit endet, ist der Ablauf unverändert.

## Checkliste

- [ ] Migration `<nächste Nummer>_pending_station_completions.sql` mit beiden Tabellen des Kontrakts; Modul `src-tauri/src/db/` nach dem Namensschema der Code-Map.
- [ ] `prepare_completion_notes`: Anpassen statt Abbrechen für die Fälle 1–3, Rückgabe der Anpassungen; die Ablehnungen aus 5 bleiben.
- [ ] Kern: `complete_station` in zwei Teile schneiden, „bis zum Gate“ und „ab `store_station_completion`“; der zweite Teil ist die eine Funktion, die der direkte Aufruf und das Gate-Ende benutzen.
- [ ] Vormerken unter derselben Sperre wie die Slots in `StationGates`; nach dem Speichern den Slot erneut lesen und ein inzwischen fertiges Gate sofort auswerten (Konfidenz 1 der README, Stelle im Report-Back nennen).
- [ ] Gate-Thread: nach dem Ende eine vorhandene Vormerkung auswerten (7 oder 8). Kopfkommentar von `background.rs` an die neue Zusage anpassen.
- [ ] Start der App: Vormerkungen lesen, Gate neu starten.
- [ ] Lagebericht (`implementation_get`): eine vorgemerkte Station trägt den Zusatz „Fertigmeldung vorgemerkt, Gate läuft“.
- [ ] `station_completion_calls` an jedem Ausgang von `complete_station` (Werkzeug und Tauri-Befehl `src-tauri/src/commands/implementation.rs` ≈ 295) schreiben.
- [ ] Die mitgelieferten Skills des Verwalters, die den Satz zur erneuten Meldung „in einer Minute“ enthalten, per Grep finden und an die Vormerkung anpassen.
- [ ] `docs/decisions/102-fertigmeldung-vormerken.md`: Kontext (Zahlen aus der README), Optionen (weiter abweisen; länger im Aufruf warten; vormerken), Entscheidung, Folgen (der Hintergrund-Thread schließt jetzt ab). `docs/stations-skripte.md`, Glossar, Code-Map.
- [ ] `src-tauri/src/implementation/tests.rs` übersetzt und läuft; `scripts/check.ps1` grün. Im Report-Back „Laufzeit ungeprüft“ für 7, 8 und 10 mit dem Weg, wie sie sich im Betrieb zeigen.

## Report-Back
