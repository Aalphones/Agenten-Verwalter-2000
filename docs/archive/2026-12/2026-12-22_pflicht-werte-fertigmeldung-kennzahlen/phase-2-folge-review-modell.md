# Phase 2: Modell des Folge-Reviews je Phase

Rating: standard. Das Feld folgt Stelle für Stelle dem Vorbild `fix_model` (ADR 095).

## Kontext

- [README.md](README.md): Kontrakt „Phase einer Umsetzung“.
- `docs/decisions/095-modell-der-fix-runde.md`, Abschnitt „Entscheidung“ (Zeilen 15–19).
- Alle Stellen von `fix_model`, denen das neue Feld folgt: Migration `src-tauri/src/db/migrations/032_phase_fix_model.sql`, registriert in `src-tauri/src/db/migrations.rs` ≈ 40; `src-tauri/src/db/implementations.rs` ≈ 48 (Zeile der Phase), 108 (Spalten), 168 (Einfügen), 341–367 (Lesen), 427–443 (`update_phase_head`), 687 (`BegunPhaseChange`), 761; `src-tauri/src/implementation/model.rs` ≈ 201 (Ansicht), 331–339 (Eingabe, `fix_model_id`), 515–517 (Prüfung); `src-tauri/src/implementation/changes.rs` ≈ 298; `src-tauri/src/implementation/mod.rs` ≈ 609 und 880; `src-tauri/src/sessions/registry/implementation.rs` ≈ 176; Schema des Werkzeugs `src-tauri/src/implementation/tools.rs:218`; Bindings `src/lib/bindings/PhaseView.ts`, `PhaseInput.ts`.
- `src-tauri/src/implementation/mod.rs`, `fix_stations` (Zeile 501): Die erste Station ist die Fix-Runde, ihr Modell wählt der Block `if let Some(model) = phase.fix_model` (≈ 522–528: Betriebsart Claude, `codex_model` und `local_model` geleert). Die zweite Station ist das erneute Review (≈ 560–566); sie übernimmt Stufe, Betriebsart, Modell, Aufwand, Stufe der Komplexität, Skill und Auftrag von der meldenden Station.
- Fehlerklassen gelesen: Rust (siehe README), SQLite (keine einschlägig).

## Abnahmekriterien

1. `implementation_create` und `implementation_set_phases` nehmen `followup_review_model` je Phase an und lehnen einen unbekannten Wert mit derselben Meldungsform ab wie bei `fix_model`.
2. Meldet in einer Phase mit `followup_review_model: "sonnet"` ein Review oder Merge-Review `fix_needed`, trägt die angehängte zweite Station (das erneute Review) das Modell `sonnet` in der Betriebsart Claude, mit geleertem `codex_model` und `local_model`; Skill, Aufwand und Auftrag bleiben die der meldenden Station.
3. Ohne das Feld ist die angehängte Station unverändert.
4. Die Migration läuft auf einer Datenbank-Kopie durch (`station-hooks-probe stats <Kopie>` öffnet die Datenbank samt Migrationen); `implementation_get` mit `details` zeigt das Feld.
5. Die Oberfläche zeigt das Feld nicht; die Bindings sind neu erzeugt.

## Checkliste

- [x] Migration `<nächste Nummer>_phase_followup_review_model.sql` (`ALTER TABLE implementation_phases ADD COLUMN followup_review_model TEXT`), in `migrations.rs` registrieren.
- [x] Feld an jeder oben genannten `fix_model`-Stelle nachziehen, auch in `BegunPhaseChange` und `update_phase_head` (eine begonnene Phase darf das Feld bekommen).
- [x] `fix_stations`: Modellwahl der zweiten Station nach dem Muster des `fix_model`-Blocks.
- [x] Schema beider Werkzeuge in `tools.rs`, Beschreibung: „Claude-Modell des erneuten Reviews nach einer Fix-Runde dieser Phase; ohne Angabe das Modell der meldenden Station“.
- [x] `src-tauri/src/implementation/tests.rs` übersetzt; `pnpm bindings`.
- [x] Glossar und Code-Map; ein Satz in `docs/decisions/095-modell-der-fix-runde.md` unter „Folgen“, dass das Folge-Review ein eigenes Feld bekommen hat. `scripts/check.ps1` grün.

## Report-Back

Umgesetzt: Migration 035, Feld `followup_review_model` an allen `fix_model`-Stellen, Werkzeug-Schema, Bindings. Die Betriebsart-Erzwingung teilen sich Fix-Runde und erneutes Review (`force_claude_model` in `implementation/mod.rs`).

Belegt: Prüfkette `exit 0`, 85 Rust-Tests grün; auf einer Datenbank-Kopie lief die Migration durch (`user_version` 34 → 35, Spalte vorhanden). AK 1–3 und 5 am Code gelesen: beide Felder laufen durch dieselbe Prüfschleife in `validate`, `fix_stations` ändert die zweite Station nur bei gesetztem Feld, `implementation_get` mit `details` serialisiert die Ansicht samt `followupReviewModel`, kein Code der Oberfläche liest das Feld.

Laufzeit ungeprüft: Anlegen mit dem Feld, die angehängte Review-Station nach `fix_needed` und die Ausgabe von `implementation_get` in der laufenden App.
