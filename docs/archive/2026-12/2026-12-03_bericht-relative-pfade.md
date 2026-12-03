# Review-Bericht: mehrfach vorhandene relative Pfade selbst auflösen

| Phase | Inhalt | Rating | Status |
|---|---|---|---|
| 1 | Auflösung nach den Schreibzugriffen der Umsetzung | standard | complete |

## Lage

`report_note`, `report_figure` und `report_screen` nehmen in `at` einen relativen Pfad. `resolve_path` (`src-tauri/src/report/anchor.rs`) sucht ihn in allen Repository-Einträgen des Vorhabens, also Haupt-Checkout und jedem Ticket-Worktree. Gibt es die Datei mehrfach, scheitert der Aufruf mit „Stelle nicht eindeutig“; dagegen hilft heute nur die Regel in `mode-implementing`, absolute Pfade zu geben. Gemeldet: 45 von 142 Aufrufen gescheitert (anderer Rechner/Stand; in der Datenbank dieses Rechners nicht nachstellbar: 72 Aufrufe, 11 gescheitert, keiner mit diesem Fehler).

## Entscheidung (vom Benutzer)

Bei mehreren Treffern gilt die Fassung, die eine Station der Umsetzung selbst geschrieben hat; sonst der einzige Ticket-Worktree unter den Treffern, in dem die Umsetzung geschrieben hat. Bleibt es mehrdeutig, bleibt der Fehler.

## Von mir gesetzt

- Haben die Stationen mehrere Treffer-Dateien selbst geschrieben (z. B. `STATE.md` in Haupt-Checkout und Worktree), bleibt der Fehler: jede Wahl wäre geraten.
- „Umsetzung“ heißt alle Sessions, die an einer Station der Umsetzung hängen, nicht alle Sessions des Vorhabens.
- Der Fehlersatz bleibt unverändert; er verlangt schon den absoluten Pfad.
- Absolute Pfade, Pfade mit genau einem Treffer und der Ort ohne `at` verhalten sich wie bisher.

## Phase 1: Auflösung nach den Schreibzugriffen der Umsetzung

### Kontext

- `src-tauri/src/report/anchor.rs`: `resolve_path`, `attribute` (innerster Eintrag gewinnt), `key_of`.
- `src-tauri/src/report/tools.rs`: `resolved` (einzige Stelle für `at` und letzten Edit), `at_schema`, `Station`.
- `src-tauri/src/sessions/registry/report.rs`: lädt in `report_sessions` bereits die Stations-Sessions einer Umsetzung und ihre Dateien.
- `src-tauri/src/db/session_files.rs`: `load_for` liefert normalisierten Pfad → Uhrzeit.
- `src-tauri/src/changes/sources.rs`: `Source { dir, is_main }`.
- Weitere Aufrufer von `resolve_path`: `src-tauri/src/report/tidy.rs` (nur absolute Pfade), `src-tauri/examples/report-probe.rs`.
- `docs/conventions/rust.md`. Fehlerklassen geprüft: keine einschlägig (kein Rust-Eintrag unter `~/.claude/knowledge/sprachen` gefunden).

### Akzeptanzkriterien

- Relativer Pfad mit mehreren Treffern, genau einer davon von einer Station der Umsetzung geschrieben → Eintrag ankert an diesem.
- Keiner geschrieben, genau ein Treffer liegt in einem Ticket-Worktree, in dem die Umsetzung eine andere Datei geschrieben hat → Eintrag ankert dort. Das gilt auch für eine Review-Station ohne eigene Edits.
- Mehrere Treffer geschrieben, oder keiner geschrieben und null oder mehrere passende Worktrees → bisheriger Fehler samt Liste der Fundstellen.
- Die Beschreibung von `at` im Werkzeugschema nennt die Regel in einem Halbsatz.
- `pnpm check` grün.

### Checkliste

- [ ] `anchor.rs`: `resolve_path(sources, path, written: &HashSet<String>)`; `written` sind normalisierte absolute Pfade. Im Zweig mit mehreren Treffern eine Funktion `preferred(sources, candidates, written) -> Option<&PathBuf>`: (1) Treffer mit `key_of(file)` in `written`: genau einer → er, mehrere → `None`; (2) bei null: für jeden Pfad in `written` den innersten Eintrag bestimmen (gleiche Regel wie `attribute`, dafür die Eigentümer-Suche aus `attribute` in eine gemeinsame Funktion ziehen); Treffer behalten, deren Eintrag `is_main == false` ist und in dieser Menge liegt; genau einer → er, sonst `None`.
- [ ] `registry/report.rs`: Methode `implementation_writes(&self, view: &ImplementationView) -> Result<HashSet<String>, CommandError>`: Session-Ids aller Stationen, `session_files::load_for`, Schlüssel zurück.
- [ ] `tools.rs`: `resolved` holt `implementation_view` und `implementation_writes` und reicht die Menge durch; `at_schema` ergänzen um „mehrfach vorhanden: es gilt die in der Umsetzung bearbeitete Fassung“.
- [ ] `tidy.rs`: leere Menge übergeben.
- [ ] `report-probe.rs`: Modus `anchor <Session-ID> [<at>]`; mit `<at>` wird der Pfad wie im Werkzeug aufgelöst (Menge der Umsetzung der Session) und Eintrag samt Pfad oder Fehlersatz gedruckt.
- [ ] Probe gegen eine Datenbank-Kopie (`scripts/probe.ps1`) mit einer Umsetzung, die in einem Ticket-Worktree schrieb: eine dort geschriebene Datei relativ angeben → Ziel ist der Worktree.
- [ ] Doku: `docs/decisions/086-bericht-pfade.md` (Kontext, Optionen „Umsetzung / nur diese Station / jüngster Schreibzugriff“, Entscheidung, Konsequenzen); die `report-probe`-Zeile in `AGENTS.md`.

### Report-Back

## Risiken und Konfidenz

- 🟡 Die gemeldeten 45 Fehlschläge sind hier nicht belegt; ob alle vom Mehrfach-Treffer kommen, zeigt erst eine Auswertung der Fehlertexte auf dem Rechner, von dem die Zahl stammt. Andere Ursachen (Bericht ausgeschaltet, Zeile außerhalb der Datei, falsche `at`-Form) behebt dieser Plan nicht.
- 🟡 Gezählt werden nur Schreibzugriffe über die schreibenden Werkzeuge. Wer nur per Shell ändert, bekommt weiter den Fehler. Check: `WRITING_TOOLS` in `src-tauri/src/sessions/registry.rs`.
- 🟡 Ein falscher Anker ist möglich, wenn die Umsetzung die Datei nur im Haupt-Checkout schrieb, der Agent aber die unveränderte Worktree-Fassung meint; der absolute Pfad übersteuert.

## Summary

Mehrfach vorhandene relative Pfade in `at` lösen die Berichts-Werkzeuge selbst auf: erst nach den Schreibzugriffen der aufrufenden Station, dann nach denen der Umsetzung. Die Checkliste oben gilt mit der Abweichung unten als erledigt.

## Files touched

`src-tauri/src/report/{anchor,tools,tidy}.rs`, `src-tauri/src/sessions/registry/report.rs`, `src-tauri/examples/report-probe.rs`, `AGENTS.md`, `docs/decisions/086-bericht-pfade.md`.

## Commits

`b5e16fd` fix(implementation): mehrfach vorhandene Berichts-Pfade auflösen.

## Deviations from plan

- Vorrang der aufrufenden Station ergänzt (vom Benutzer freigegeben): in einer echten Umsetzung hatten zwei Phasen dieselbe Datei in Haupt-Checkout und Worktree geschrieben. `resolve_path` nimmt dafür eine Rangfolge von Mengen, die Registry-Methode heißt `report_write_ranks`.
- Die Worktree-Proben liefen gegen einen eigenen Probe-Worktree mit umgebogenen Pfaden in der Datenbank-Kopie, weil der ursprüngliche Worktree während der Umsetzung entfernt wurde.

## Follow-ups

- Nach dem Release in `mode-implementing` (eigene Skill-Config) den Halbsatz zum absoluten Pfad bei mehreren Arbeitsbäumen kürzen.
