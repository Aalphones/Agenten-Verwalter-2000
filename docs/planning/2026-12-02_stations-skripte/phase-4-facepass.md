# Phase 4 — facepass umstellen; Plan-Abschluss

Rating: standard · Modell: sonnet

Vorbedingung: das facepass-Repository (`C:\Users\smick\develop\easyfitness\facepass`) ist dem Vorhaben hinzugefügt (Benutzer-Station davor). Fehlt es, Station mit diesem Satz als Ergebnis anhalten.

## Kontext

- `docs/stations-skripte.md` (aus Phase 3) — Format, Platzhalter, Verhalten.
- `README.md` dieses Plans → „Konfidenz-Ausweis“ (Parameternamen geraten; lange Abschluss-Nachrichten).
- facepass, und dort deren eigene Regeln — sie gelten für jede Änderung im facepass-Repo:
  - `AGENTS.md`, `.claude/skills/project-implementing/SKILL.md` (Abschnitte mit `start_work`, `complete_work`, `get_work_item`, `list_comments`, `get_wiki_page`, „Genau ein Manager-Kommentar je Station“, Checkliste am Ende), `.claude/skills/project-implementing/references/session-start.md` (Prüfliste, Zeile „Repo-Stand: `uv run tools/lage.py --fetch --vergleich origin/master <repo>`“), `.claude/skills/project-planning/references/verwalter.md` (Aufruf von `implementation_create`), `.claude/skills/project-committing/SKILL.md` (Branch, Arbeitsbaum, Commit-Regeln, Ticket).
  - `tools/README.md` → `lage.py`, `state.py`; Wissensbasis-Check `uv run --quiet tools/kb/__main__.py check` (Exit ≠ 0 bei Befund, wie `tools/kb-check.cmd`).
  - `.mcp.json` → Server `manager` (HTTP, Kopfzeile `Authorization`).
- Fehlerklassen (Vault `werkzeuge/manager.md`): „Falsche Parameternamen werden klaglos falsch ausgeführt“ → Schema jedes Manager-Werkzeugs vor dem Eintrag lesen (`cargo run --manifest-path <Verwalter>/src-tauri/Cargo.toml --example mcp-probe -- …` oder ToolSearch `select:mcp__manager__<name>`); „Breite Leseaufrufe fluten den Kontext“ → `get_wiki_page` und `list_comments` mit `max_chars` deckeln; „Lange Nachrichten an Abschluss-Werkzeuge brechen die Verbindung“ → im Skill-Text festhalten, dass bei gescheitertem Abschluss-Schritt der Agent kürzer selbst abschließt.
- 🔴 Vor dem ersten Schreiben in facepass: `git status` im Hauptbaum. Bekannt fremd (Stand 2026-12-02): `.claude/skills/project-implementing/references/test-runs.md` geändert, nicht von diesem Plan — nicht anfassen; gearbeitet wird in einem Arbeitsbaum nach facepass `project-committing`. Fehlt ein Ticket für die Commit-Regeln, Auswahlfrage an den Benutzer (vorhandenes Ticket nennen / neues anlegen), bevor ein Branch entsteht.

## AK

- [ ] `facepass/.verwalter/stationen.json` existiert und lädt fehlerfrei (`station-hooks-probe <facepass-Arbeitsbaum> start --dry --var goal=… --var task=… --var wiki=…` für jede der drei Stellen).
- [ ] `start` enthält in dieser Reihenfolge: `start_work` am Phasen-Task (`{vars.task}`), `get_work_item` am Phasen-Task, `list_comments` am Phasen-Task (`max_chars` 6000), `get_wiki_page` der Kontrakt-Seite (`{vars.wiki}`, `max_chars` 8000), Repo-Lage `["uv","run","tools/lage.py","--fetch","--vergleich","origin/master"]`, STATE-Auszug `["uv","run","tools/state.py","{vars.goal}","--zeichen","200"]`. Argumentnamen exakt nach Server-Schema; Stufen-Filter (`stages`) nach facepass-Regeln: Stationen, die laut `project-implementing` kein `start_work` machen, bekommen den Schritt nicht.
- [ ] `gate` enthält den Wissensbasis-Check (`stages` = Stufen, die Dateien unter `docs/` ändern dürfen, laut `project-implementing`).
- [ ] `abschluss` enthält `complete_work` mit `{bericht}` und `duration: "auto"` für die Stufen mit Statuswechsel; `add_comment` mit `{bericht}` am Phasen-Task für die Stufen ohne Statuswechsel (Zuordnung aus `project-implementing` → „Genau ein Manager-Kommentar je Station“).
- [ ] Probe ohne `--dry` nur für lesende Schritte (`--nur` je Schritt: `Ticket`, `Kommentare`, `Kontrakt`, `Repo-Lage`, `STATE`) gegen ein vorhandenes Ticket, das der Benutzer per Auswahlfrage nennt; Ausgaben im Report-Back gekürzt (je höchstens 10 Zeilen). Schreibende Schritte (`start_work`, `complete_work`, `add_comment`) nur mit `--dry`.
- [ ] facepass-Skills: Im Verwalter mit Start-Block „Stations-Skripte (start)“ entfallen die dort erledigten Aufrufe (Einstieg, Start, Repo-Stand, STATE lesen) und — wenn die erste Nachricht die Abschluss-Hinweiszeile trägt — `complete_work`/`add_comment`; stattdessen `bericht` an `implementation_complete_station`. Im Terminal bleibt der Ablauf unverändert. Die ToolSearch-Liste im Einstieg verliert die Werkzeuge, die die Station nicht mehr selbst ruft, nur für den Verwalter-Fall.
- [ ] `project-planning/references/verwalter.md`: `implementation_create` bekommt `vars` = `{ "goal": "GYMID-NN", "wiki": "<slug>" }` auf oberster Ebene und je Phase `{ "task": "GYMID-MM" }`.
- [ ] facepass-Prüfungen nach deren Regeln grün (mindestens `uv run tools/regelabgleich.py verweise .claude/skills`), Änderung nach facepass `project-committing` committet bzw. zum Merge vorgelegt.
- [ ] Sobald das Manifest auf dem facepass-Default-Branch liegt: `consumption_mark` (Verwalter-Werkzeug) mit `label` „Stations-Skripte facepass aktiv“ — Bezugspunkt für den Vorher/Nachher-Vergleich je Station.
- [ ] Verwalter-Plan abgeschlossen: README-Bottom-Sektionen gefüllt, Plan nach `docs/archive/2026-12/` verschoben, Version angehoben, `chore(release)`-Commit, Tag `vX.Y.Z` gesetzt und gepusht nach `docs/conventions/releases.md`.

## Checkliste

- [ ] Vorbedingung und `git status` prüfen; Arbeitsbaum nach facepass-Regeln.
- [ ] Schemas der Manager-Werkzeuge lesen; Manifest schreiben; Probe `--dry`, dann lesende Schritte echt.
- [ ] Skill-Texte anpassen (Verwalter-Fall bedingt, Terminal unverändert); facepass-Prüfungen.
- [ ] Commit/Merge nach facepass-Regeln.
- [ ] Verwalter: Plan archivieren und Release nach `docs/conventions/releases.md`.

## Report-Back
