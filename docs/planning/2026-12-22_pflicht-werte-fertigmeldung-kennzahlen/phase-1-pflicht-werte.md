# Phase 1: Pflicht-Werte der Stations-Skripte

Rating: standard.

## Kontext

- [README.md](README.md): Kontrakt „Manifest“, Abschnitt „Von mir gesetzt“.
- `docs/stations-skripte.md`, Abschnitt „Platzhalter“ (Zeilen 28–39): „Fehlt ein Wert …, wird der Schritt übersprungen und als übersprungen gemeldet.“
- `src-tauri/src/station_hooks/manifest.rs`: `RawManifest` (≈ 78–83, mit `deny_unknown_fields`), `Manifest` (≈ 27–31), `load` (≈ 106).
- `src-tauri/src/station_hooks/needs.rs:20` `missing_vars`; `src-tauri/src/station_hooks/mod.rs` ≈ 283: `Unresolved::Missing(name) => Executed::Skipped(format!("{name} fehlt"))`.
- `src-tauri/src/implementation/tools.rs`: `vars_warning` (322–378, aufgerufen bei 308 und 417), Prüfung `check_vars` beim Anlegen (395–396).
- `src-tauri/src/implementation/changes.rs`: `propose` (≈ 214) → `apply` → `plan_change` (≈ 263) → `phase_rows`; `keep_known_ids` (≈ 377) übernimmt nur Kennungen. `BegunPhaseChange` (≈ 289–303) trägt keine `vars`.
- `src-tauri/src/implementation/mod.rs` ≈ 879: `vars: vars_of(input.vars.as_ref())`; `src-tauri/src/implementation/hooks.rs` 31–33: zur Laufzeit gelten die Werte der Umsetzung, überschrieben von denen der Phase.
- `src-tauri/src/db/implementations.rs` ≈ 435: `update_phase_head` (`SET title = ?2, description = ?3, fix_model = ?4`).
- Fehlerklassen gelesen: Rust (Release-only-Kompilierfehler, siehe README „Für jede Phase“), SQLite (keine einschlägig).

Zweck des Bestands, verstanden: Die Warnung in `vars_warning` sollte fehlende Werte sichtbar machen, ohne Pläne ohne Ticket auszusperren. Sie rät, Werte per `implementation_set_phases` nachzutragen; für eine begonnene Phase geht das heute nicht, weil `BegunPhaseChange` und `update_phase_head` keine `vars` kennen.

## Abnahmekriterien

1. Ein Manifest ohne `required_vars` wird gelesen wie bisher; Anlegen und Ändern verhalten sich unverändert (Warnung, kein Fehler).
2. Ein Manifest mit `"required_vars": ["goal", "task", "repo"]` wird gelesen; ein Eintrag, der dem Schlüsselmuster nicht entspricht, ist ein Ladefehler mit dem Namen des Eintrags.
3. `implementation_create`, bei dem einer Phase nach dem Zusammenführen der Werte von Umsetzung und Phase ein Pflicht-Wert fehlt, scheitert und speichert nichts. Der Fehlertext nennt je betroffener Phase eine Zeile `- Phase <key>: {vars.repo}, {vars.task}` und den Satz, dass das Manifest des Projekts diese Werte für jede Phase verlangt.
4. `implementation_set_phases` prüft genauso. Eine neue Phase `3b` ohne eigene Werte wird angenommen, wenn Phase `3` die Pflicht-Werte trägt; die gespeicherte Zeile von `3b` enthält die übernommenen Werte. Eine neue Phase `7` ohne Pflicht-Werte wird abgewiesen.
5. `implementation_set_phases` kann einer begonnenen Phase `vars` geben oder ändern; die nächste Station der Phase löst den Platzhalter auf.
6. Für Platzhalter, die nicht in `required_vars` stehen, bleibt die Warnung aus `vars_warning` unverändert.

## Checkliste

- [ ] `manifest.rs`: `required_vars: Vec<String>` in `RawManifest` (serde-Vorgabe leer) und `Manifest`; Prüfung der Einträge in `load`.
- [ ] Prüf-Funktion neben `vars_warning`: liefert je Phase die fehlenden Pflicht-Werte aus denselben Manifesten, die `vars_warning` auswertet (Konfidenz 3 der README im Report-Back beantworten).
- [ ] `implementation_create` und `implementation_set_phases`: Fehler statt Warnung für Pflicht-Werte, vor jedem Speichern.
- [ ] Erben: in `plan_change`, vor `phase_rows`, fehlende Pflicht-Werte einer neuen Phase aus der Phase mit dem Ziffern-Präfix ihres Schlüssels übernehmen.
- [ ] `BegunPhaseChange` und `update_phase_head` um `vars` erweitern; Text der Warnung bleibt damit wahr.
- [ ] `src-tauri/examples/station-hooks-probe.rs`: liest ein Manifest mit dem neuen Feld (Lauf `gate --dry` gegen ein Wegwerf-Manifest im Scratchpad, Ausgabe in den Report-Back).
- [ ] `docs/stations-skripte.md`: Abschnitt „Pflicht-Werte“, Hinweis auf `deny_unknown_fields` und die Reihenfolge „erst Verwalter aktualisieren, dann Feld eintragen“.
- [ ] `docs/decisions/101-pflicht-werte-im-manifest.md`: Kontext, Optionen (jeder Platzhalter Pflicht; Liste im Manifest; nur Warnung), Entscheidung, Folgen.
- [ ] Code-Map und Glossar; `scripts/check.ps1` grün.

## Report-Back
