# Modell der Fix-Runde je Phase

Eine Fix-Runde legt der Verwalter selbst an, wenn ein Review mit `fix_needed: true` meldet (`fix_stations` in `src-tauri/src/implementation/mod.rs:361`). Sie übernimmt Betriebsart, Modell, Aufwand, Stufe und Skill der letzten Station `Umsetzung` der Phase, sonst der letzten `Abschluss`, sonst `implement` auf Sonnet. In einer heiklen Phase läuft die Umsetzung auf Opus, also auch jede Fix-Runde, obwohl das Abarbeiten einer fertigen Befundliste keine Opus-Arbeit ist. Der Plan hat bisher kein Feld, um das zu ändern.

Ziel: ein optionales Feld `fix_model` je Phase in `implementation_create` und `implementation_set_phases`. Ohne Angabe bleibt alles wie heute.

| Phase | Inhalt | Stufe | Status |
|---|---|---|---|
| 1 | Feld `fix_model` im Verwalter (Datenbank, Werkzeuge, Fix-Runde, Doku) | standard | complete |
| 2 | Planungs- und Umsetzungs-Skill im facepass-Repository setzen das Feld; Release v0.93.0 des Verwalters | mechanisch | complete |

## Finale Abnahmekriterien

- `implementation_create` und `implementation_set_phases` nehmen je Phase `fix_model` an (Claude-Modellname: fable, opusplan, opus, sonnet, haiku). Ein unbekannter Name scheitert mit einem Satz, der `phases[i].fix_model` nennt.
- Hat die Phase `fix_model`, startet ihre Fix-Runde mit Betriebsart Claude und diesem Modell; Aufwand, Stufe und Skill kommen weiter von der Vorbild-Station. Gilt auch für die zweite Fix-Runde und für den Notfall ohne Vorbild (dort statt Sonnet).
- Ohne `fix_model` ist das Verhalten unverändert (bestehende Tests in `src-tauri/src/implementation/tests.rs` bleiben grün).
- Bestehende Umsetzungen in der Datenbank laden nach der Migration unverändert (Spalte ist `NULL`).
- Der facepass-Planungs-Skill setzt bei Prüftiefe `heikel` `fix_model: "sonnet"`, sobald das Werkzeugschema das Feld kennt.

## Von mir gesetzt

- **Name `fix_model`** mit Unterstrich, wie `fix_needed` und `operating_mode` in denselben Werkzeugen.
- **Nur Claude-Modelle.** Ein Fix-Modell für Codex oder LM Studio hat niemand verlangt. Gesetztes `fix_model` stellt die Fix-Runde deshalb ausdrücklich auf Betriebsart Claude; sonst würde ein geerbtes `codex` das Claude-Modell wirkungslos machen (`start.rs:425` setzt ein Claude-Modell nur bei Betriebsart Claude, `mod.rs:561` leitet Claude nur ab, wenn keine Betriebsart gesetzt ist).
- **Die Stufe bleibt geerbt.** Ein gesetztes Modell schlägt die Empfehlung der Stufe beim Start (`start.rs:425`: `station.model.or_else(recommended_model)`), die Karte zeigt so weiter, dass die Phase heikel ist.
- **Begonnene Phasen:** `implementation_set_phases` übernimmt `fix_model` auch für eine begonnene Phase, zusammen mit Titel und Beschreibung. Fehlt das Feld dort, wird es geleert — dieselbe Regel „die Liste ersetzt vollständig" wie bei den Stationen.
- **Keine Anzeige auf der Karte.** Die Fix-Runde zeigt ihr Modell, sobald sie eingehängt ist; vorher sehen will es niemand. `implementation_get` mit `details` liefert das Feld über `PhaseView` mit.
- **Neue ADR 094** statt ADR 057 umzuschreiben (057 sagt „Fix-Runden erben `effort` wie `model`"; die neue ADR schränkt das ein und verweist darauf). Höchste ADR auf Platte ist 093, der geparkte Plan `2026-11-29_mermaid-ein-kern` reserviert keine Nummer.

## Phase 1 — Feld `fix_model` im Verwalter (standard)

### Kontext

- `src-tauri/src/implementation/mod.rs:42-54` (Konstanten), `:358-421` (`fix_stations`), `:444-469` (`build_view`), `:706-735` (`phase_rows`)
- `src-tauri/src/implementation/model.rs:181-201` (`StationPlan`, `PhaseView`), `:293-315` (`PhaseInput`, Muster für optionale Felder samt `ts`-Attribut), `:450-499` (`validate`), `:560-580` (Prüfung eines Claude-Modellnamens per `enum_from_text::<ModelId>` — dieselbe Meldung wiederverwenden)
- `src-tauri/src/implementation/tools.rs:198-215` (`phases_schema`)
- `src-tauri/src/db/implementations.rs:37-56` (`PhaseRow`), `:104-106` (Spaltenlisten), `:130-170` (Insert), `:340-355` (Lesen), `:419-430` (`update_phase_text`), `:635-712` (`BegunPhaseChange`, `replace_upcoming_phases`)
- `src-tauri/src/db/migrations.rs:35` und `src-tauri/src/db/migrations/027_implementation_vars.sql` (Muster einer Spalten-Migration)
- `src-tauri/src/implementation/start.rs:410-436` (`apply_plan`: Modell schlägt Empfehlung der Stufe)
- `src-tauri/src/implementation/tests.rs` (Hilfsfunktionen `station`, `assert_runs_as`; Muster der Fix-Runden-Tests ab Zeile 111)
- `docs/decisions/057-modell-und-aufwand-der-station.md`, `docs/conventions/rust.md`
- Fehlerklassen geprüft (Vault `sprachen/rust`, `systeme/sqlite`): keine einschlägig.

### Abnahmekriterien der Phase

- Migration `032_phase_fix_model.sql`: `ALTER TABLE implementation_phases ADD COLUMN fix_model TEXT;` und in `migrations.rs` eingetragen.
- `PhaseRow`, `PhaseView` und `PhaseInput` tragen `fix_model` (`Option<ModelId>` in Zeile und Ansicht, `Option<String>` in der Eingabe, `#[serde(default, rename = "fix_model", skip_serializing_if = "Option::is_none")]` und `#[ts(optional, type = "'fable' | 'opusplan' | 'opus' | 'sonnet' | 'haiku'")]` an der Eingabe).
- `validate` meldet einen unbekannten Namen als `phases[i].fix_model: unbekanntes Modell „…“ (fable, opusplan, opus, sonnet, haiku)`.
- `phases_schema` beschreibt das Feld: `"fix_model": { "type": "string", "enum": ["fable","opusplan","opus","sonnet","haiku"], "description": "Claude-Modell der Fix-Runde dieser Phase; ohne Angabe das Modell der Umsetzung" }`.
- `fix_stations`: ist `phase.fix_model` gesetzt, wird nach der bisherigen Auswahl `fix_plan.model = Some(m)` und `fix_plan.operating_mode = Some(OperatingMode::Claude)`; `codex_model` und `local_model` werden `None`. Die erneute Review-Station bleibt unverändert.
- `BegunPhaseChange` bekommt `fix_model`; `update_phase_text` wird zu `update_phase_head` (Titel, Beschreibung, `fix_model`) und an beiden Aufrufstellen angepasst (`db/implementations.rs:707`, `sessions/registry/implementation.rs:171` — dort bleibt `fix_model` der gespeicherte Wert der Phase, denn `implementation_describe_phase` ändert es nicht).
- Neue Tests in `tests.rs`: (a) Fix-Runde einer Phase mit Umsetzung auf Opus und `fix_model = sonnet` läuft auf Sonnet mit Betriebsart Claude, Skill und Stufe der Umsetzung; (b) ohne `fix_model` unverändert Opus; (c) Notfall ohne Vorbild mit `fix_model = haiku` läuft auf Haiku; (d) `validate` lehnt `fix_model: "gpt"` mit Feldnamen ab.
- `pnpm bindings` ausgeführt, erzeugte Dateien unter `src/lib/bindings/` mit eingecheckt; `src-tauri/examples/implementation-probe.rs` kompiliert mit dem neuen Feld.
- Prüfkette grün: `scripts/check.ps1` und `cargo test --manifest-path src-tauri/Cargo.toml implementation`.

### Checkliste

- [x] Migration und `migrations.rs`
- [x] `PhaseRow`, Insert, Lesen, `BegunPhaseChange`, `update_phase_head`
- [x] `PhaseInput`, `PhaseView`, `validate`, `phase_rows`, `build_view`
- [x] `phases_schema` in `tools.rs`
- [x] `fix_stations` und Doc-Kommentar darüber (`mod.rs:358`)
- [x] Tests (a)–(d)
- [x] `pnpm bindings`, Probe kompiliert
- [x] ADR `docs/decisions/094-modell-der-fix-runde.md` (Kontext, Optionen „fest Sonnet" / „Feld je Phase" / „lassen", Entscheidung, Konsequenzen); in ADR 057 Kopfzeile „eingeschränkt durch ADR 094"
- [x] `docs/glossary.md` Eintrag Fix-Runde um das Feld ergänzen

## Phase 2 — facepass-Skills setzen das Feld (mechanisch)

Repository `C:\Users\smick\develop\easyfitness\facepass`, Commit über `project-committing`. Vorher `git status`; fremde Änderungen an den Dateien unten → anhalten.

### Kontext

- `.claude/skills/project-planning/references/verwalter.md:8-18` (Phasen-Felder und Stations-Tabelle)
- `.claude/skills/project-implementing/references/stationen.md:11` und `:43-45` (Fix-Runde: Modell, Skill und Aufwand)

### Abnahmekriterien der Phase

- `verwalter.md` Schritt 2: neuer Spiegelpunkt „bei Prüftiefe `heikel` je Phase `fix_model: "sonnet"` — nur wenn das Schema von `implementation_create` das Feld kennt; sonst weglassen". Der Satz „für die Fix-Runde übernimmt der Verwalter Modell, Skill und Aufwand …" nennt, dass `fix_model` das Modell überschreibt.
- `stationen.md:11`: der Satz „Der Verwalter übernimmt für die Fix-Runde bisher das Modell der Umsetzung …; startet sie dadurch auf `opus`, … nennt es im Bericht" wird ersetzt durch: „Der Planer setzt dafür `fix_model: "sonnet"` je heikler Phase; startet eine Fix-Runde trotzdem auf `opus` (Plan ohne das Feld), wechselt die Session nicht selbst, sondern nennt es im Bericht."
- `stationen.md:45`: Ergänzung „Trägt die Phase `fix_model`, gilt dieses Modell mit Betriebsart Claude."

### Checkliste

- [x] `verwalter.md` angepasst
- [x] `stationen.md` angepasst
- [x] Commit im facepass-Repository
- [x] Plan abschließen und archivieren (`mode-implementing`)
- [x] Release v0.93.0 des Verwalters: `scripts/release.ps1 -Version 0.93.0 -DryRun`, dann ohne `-DryRun` (setzt Version, Commit, Tag `v0.93.0`, pusht nach `main`; `docs/conventions/releases.md`)

## Konfidenz-Ausweis

- Geprüft: `fix_stations` bekommt die `PhaseView` aus `build_view` (`mod.rs:303`), das Feld kommt also über `build_view` an.
- Geprüft: `ModelId` (`src-tauri/src/agents/event.rs:14`) leitet `TS` ab; `PhaseView.fix_model` braucht kein eigenes `ts`-Attribut.
- 🟡 Die einzige echte Unsicherheit ist fachlich: Sonnet könnte einen heiklen Befund schlechter fixen als Opus. Das erneute Review fängt das ab, kostet dann aber eine der zwei Runden. Check nach den ersten heiklen Umsetzungen: Verbrauchsbeleg der Fix-Runden mit `consumption_compare` gegen Session 9 und 11 halten.

## Summary

Jede Phase kann `fix_model` tragen (Claude-Modellname). Die Fix-Runde startet dann mit Betriebsart Claude auf diesem Modell, Aufwand, Stufe und Skill kommen weiter von der Vorbild-Station. Ohne Feld bleibt alles wie bisher. Die facepass-Skills setzen `fix_model: "sonnet"` bei Prüftiefe `heikel`. ADR 095 (Migration 032). Release `v0.93.0`.

## Files touched

Verwalter: `src-tauri/src/implementation/{mod,model,tools,start,tests}.rs`, `src-tauri/src/db/{implementations,migrations}.rs`, `src-tauri/src/db/migrations/032_*.sql`, `src/lib/bindings/`, `docs/decisions/095`, `docs/glossary.md`. facepass: `.claude/skills/project-planning/references/verwalter.md`, `.claude/skills/project-implementing/references/stationen.md`.

## Commits

Verwalter `b31a281a` (feat(implementation): Modell der Fix-Runde je Phase über fix_model); facepass `08a7946` (docs(skills): Planer setzt fix_model sonnet je heikler Phase).

## Deviations from plan

ADR trägt die Nummer 095 statt 094 (094 war inzwischen für „Gate im Hintergrund“ vergeben).

## Follow-ups

- Nach den ersten heiklen Umsetzungen mit `fix_model` den Verbrauch der Fix-Runden mit `consumption_compare` prüfen: ob Sonnet heikle Befunde ausreichend fixt.
