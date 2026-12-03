# Mitgelieferte Standard-Skills

Der Verwalter liefert fünf Ablauf-Skills mit (`implement`, `plan`, `review`, `commit`, `session-review`), damit Stationen und der Retro-Knopf auch ohne eigene Skills des Benutzers funktionieren. Ein gleichnamiger Skill oder Befehl des Benutzers oder eines Repositories hat immer Vorrang.

| Phase | Inhalt | Stufe | Status |
|---|---|---|---|
| 1 | Auslieferung in allen Betriebsarten, Menü | standard | complete |
| 2 | Skill-Texte, Doku, Release | standard | complete |

**Start erst, wenn „Stufe je Station“ (`docs/planning/2026-12-03_stations-stufe/`) archiviert ist** — beide arbeiten im selben Haupt-Checkout. Die Umsetzung beginnt deshalb mit einer Freigabe-Station des Benutzers.

## Entscheidungen (vom Benutzer)

- Die mitgelieferten Skills greifen nur auf Aufruf (`/name` oder Start einer Station), nie von selbst.
- Umsetzung nach „Stufe je Station“, Freigabe durch den Benutzer.

## Von mir gesetzt

- `session-review` statt `retro`: der Retro-Knopf ruft `/session-review vorhaben <Ordner>` auf, und `retro/transcript.rs` erkennt Retro-Sessions an diesem Namen.
- Kein Schalter in den Einstellungen: wer einen eigenen Skill anlegt, ersetzt den mitgelieferten.
- Ablage im Ordner des Vorhabens unter `<workspace>\.claude\skills\<name>\`, nicht über `--add-dir` und nicht in `~\.claude`: ein `--add-dir`-Ordner wäre unter Codex und Autark zusätzlich beschreibbar und stünde in der Ordnerliste des Reviews; in `~\.claude` gerieten sie in den Abgleich der Bibliothek.
- Herkunft im Menü ist das vorhandene `SkillOrigin::Builtin` (Abschnitt „Mitgeliefert“). Keine neue Variante, keine Änderung an der Oberfläche, keine Migration.
- Die Texte sind deutsch, ohne Profile und ohne Verweise auf Dateien des Benutzers.

## Belege (2026-12-03, Claude Code 2.1.334, mit `claude -p` geprüft)

- Ein Skill im Arbeitsordner unter `.claude\skills` ist per `/name` aufrufbar, auch mit `disable-model-invocation: true`; der Agent führt ihn dann nicht in seiner Skill-Liste.
- Ein Skill kann die Datei eines Nachbar-Skills über den relativen Pfad `../commit/SKILL.md` lesen.
- **Ein Skill aus einem `--add-dir`-Ordner verdrängt einen gleichnamigen Befehl aus `~\.claude\commands`; unter zwei `--add-dir`-Ordnern gewinnt der erste.** Auf den Vorrang der Kommandozeile ist kein Verlass: der Verwalter legt einen Skill nur ab, wenn der Name frei ist.

## Finale Akzeptanzkriterien

1. Ohne eigene Skills startet eine Station mit `skill: "implement"` in Claude, Codex und Autark mit dem mitgelieferten Text.
2. Gibt es `implement` als Skill oder Befehl beim Benutzer oder in einem Repository der Session, liegt `<workspace>\.claude\skills\implement` nach dem Agenten-Start nicht (mehr) da, und der eigene greift.
3. Das `/`-Menü zeigt die fehlenden fünf unter „Mitgeliefert“, je Name genau einmal, auch bei „Neue Session“.
4. Keiner der fünf steht in der Skill-Liste, die der Agent in seinen Anweisungen bekommt.
5. Eine mit dem mitgelieferten `session-review` gestartete Session gilt als Retro-Session (`is_retro_session`).

## Phase 1 — Auslieferung und Menü

**Kontext:** `docs/conventions/rust.md`; `src-tauri/src/skills/{mod,model,builtin,frontmatter}.rs`; `src-tauri/src/sessions/registry.rs` (Agenten-Start um `worktrees::ensure`, `send` mit `match_invocation`, Anlegen eines Vorhabens mit `task_skill`, `skill_roots`); `src-tauri/src/codex/{session,instructions,input}.rs`; `src-tauri/src/standalone/{session,invocation}.rs`.

**Akzeptanzkriterien:** finale AK 2 bis 5 am Code belegt; Prüfkette grün.

- [x] `src-tauri/src/skills/bundled/<name>/SKILL.md` für die fünf Namen anlegen, in Phase 1 mit Kopfdaten (`name`, `description`, `disable-model-invocation: true`) und einem Satz Inhalt.
- [x] Neues Modul `src-tauri/src/skills/bundled.rs`: `const BUNDLED: [(&str, &str); 5]` (Name, Text per `include_str!`).
- [x] `bundled::missing(taken: &[SkillInfo]) -> Vec<SkillInfo>`: die Skills, deren Name in `taken` fehlt (Vergleich ohne Groß-/Kleinschreibung, Skills und Befehle), mit `kind: Skill`, `origin: Builtin`, Beschreibung aus den Kopfdaten.
- [x] `bundled::sync(workspace: &Path, taken: &[SkillInfo]) -> io::Result<()>`: schreibt jeden fehlenden Skill nach `skills_dir(workspace)\<name>\SKILL.md` (nur bei abweichendem Inhalt) und löscht den Ordner jedes vergebenen Namens. Andere Ordner dort bleiben unberührt.
- [x] `skills::collect_with_bundled(home, repositories)`: `collect` plus `bundled::missing`. Beide Aufrufe von `match_invocation` in `registry.rs` nutzen sie statt `collect`.
- [x] Agenten-Start in `registry.rs`: nach der Schleife über `worktrees::ensure` `bundled::sync` mit den Skills aus Benutzerordner und Repositories der Session aufrufen, vor `spawn`. Ein Fehler geht nach `eprintln!` und verhindert den Start nicht. `side.rs` (Nebenfrage) schreibt nichts.
- [x] Codex (`codex/session.rs`): `skill_roots` der Session um den Arbeitsordner (`skill_root(&cwd)`) als letzten Eintrag ergänzen. `instructions::skill_list` bleibt, wie sie ist (AK 4).
- [x] Autark (`standalone/session.rs`): nur das Feld `skill_roots` der `Session` (Quelle von `expand_message`) bekommt den Arbeitsordner als letzten Eintrag; `ToolContext` und Systemprompt behalten die bisherige Liste (AK 4).
- [x] `builtin::menu_entries`: `bundled::missing(&files)` an die mitgelieferten Einträge hängen; Namen, die dort stehen, aus `builtins` streichen (die gespeicherte Liste der Kommandozeile kann sie enthalten), danach gemeinsam nach Name sortieren.
- [x] `scripts/check.ps1` grün, Commit.

## Phase 2 — Skill-Texte, Doku, Release

**Kontext:** Ergebnis von Phase 1; `src-tauri/src/implementation/tools.rs` (Schema der Werkzeuge), `implementation/start.rs` (`first_message`); `src-tauri/src/retro/` (Dateien im Retro-Ordner); `docs/stations-skripte.md` (`bericht`); `docs/conventions/releases.md`.

**Akzeptanzkriterien:** finale AK 1; jeder Text höchstens 80 Zeilen und deckt seine Punkte unten ab; kein Text nennt Profile, `mode-*`-Skills oder Pfade des Benutzers. In jedem Text gilt: Regeln des Projekts (`AGENTS.md`, `CLAUDE.md`) gehen vor.

- [x] **`implement`:** Beginnt die Nachricht mit `Station:`, stehen Phase, Quelle und Auftrag darin, sonst den offenen Plan unter `docs/planning/` nehmen und bei mehreren fragen. Nur den Plan und die eigene Phase lesen. Genau diese Phase umsetzen, Akzeptanzkriterien am Code prüfen, Prüfbefehle des Projekts laufen lassen und nie abschwächen. Phase im Plan abhaken. Commit nach `../commit/SKILL.md` (lesen, relativ zum Skill-Ordner). Letzte Phase: finale Akzeptanzkriterien prüfen, Plan nach `docs/archive/JJJJ-MM/` verschieben. Station: zum Schluss `implementation_complete_station` mit einer Ergebniszeile; bei offener Frage nicht melden, sondern fragen.
- [x] **`plan`:** Code lesen, bevor gefragt wird; nur Entscheidungen fragen, die das Ergebnis ändern. Plan nach `docs/planning/JJJJ-MM-TT_<slug>.md`, ab drei Phasen als Ordner mit `README.md` und `phase-N-<thema>.md`: Phasentabelle, Entscheidungen, Akzeptanzkriterien, je Phase Dateien und Checkliste, Risiken. Jede Phase ist ohne Rückfrage in einer frischen Session umsetzbar. Freigabe abwarten, Plan nach `../commit/SKILL.md` committen, dann `implementation_create`: je Phase eine Station `Umsetzung` mit `skill: "implement"`; kennt das Schema `tier`, die Stufe setzen; `Review` mit `skill: "review"` nur auf Wunsch des Benutzers.
- [x] **`review`:** Umfang aus Station oder Argument, sonst offene Änderungen. Erst Prüfbefehle des Projekts, dann Diff gegen Akzeptanzkriterien, Korrektheit, Sicherheit, Randfälle, vergessene Doku. Befunde nach Schwere mit `datei:zeile` und konkretem Fehlerfall; nichts ändern. Station: `implementation_complete_station`, bei Befunden, die behoben werden müssen, mit `fix_needed: true`; sind `report_*`-Werkzeuge da, je Befund ein `report_note` mit `kind: finding`.
- [x] **`commit`:** `git status` und Diff ansehen, nur eigene Dateien einzeln stagen, fremde Änderungen liegen lassen. Nachricht im Stil der letzten Commits, sonst Conventional Commits, mit dem Warum. Keine Zugangsdaten. Auf dem aktuellen Branch committen; Push, Merge, Force-Push, `--amend` auf Gepushtes und `reset --hard` nur auf Anweisung des Benutzers oder des Projekts.
- [x] **`session-review`:** Mit `vorhaben <Ordner>` die Dateien `befunde.md`, `werkzeuge.md` und `verbrauch.md` des Ordners lesen (fehlende melden), Verläufe nur zum Nachprüfen; ohne Argument die laufende Session auswerten. Ergebnis: was lief gut, was kostete Zeit, höchstens fünf Vorschläge mit Beleg und Zieldatei. Änderungen erst nach Freigabe.
- [x] ADR (nächste freie Nummer nach „Stufe je Station“, voraussichtlich 084): Ablage im Ordner des Vorhabens, nur bei freiem Namen, nur auf Aufruf; verworfen `--add-dir`, `~\.claude`, Plugin (Name bekäme ein Präfix).
- [x] `docs/code-map.md` (Zeile „Skills und Befehle“), `docs/glossary.md` („Skill“, neu „Mitgelieferter Skill“), `AGENTS.md` nur falls nötig.
- [x] `scripts/check.ps1` grün, finale AK am Code abgleichen, Plan archivieren, `STATE.md`, Minor-Release nach `docs/conventions/releases.md`.

## Risiken und Wackelstellen

- 🟡 Beim Benutzer ändert sich sichtbar nichts: alle fünf Namen gibt es dort schon als eigene Befehle oder Skills (`/commit` seit 2026-12-03). AK 1 lässt sich nur mit einem Benutzerordner ohne eigene Skills im Betrieb sehen.
- 🟡 Legt jemand einen eigenen gleichnamigen Skill an, während ein Agent läuft, verschwindet der mitgelieferte erst beim nächsten Agenten-Start. Alle Sessions eines Vorhabens haben dieselben Repositories (`add_repository` in `registry.rs`), der gemeinsame Ordner ist deshalb eindeutig.
- 🟡 Die drei Betriebsarten sind nur für Claude mit einem echten Aufruf belegt; Codex und Autark sind am Code gelesen.
- Fehlerklassen geprüft (Claude Code; für Rust gibt es keine Entity): keine einschlägig.

## Summary

Beide Phasen umgesetzt, Release `v0.84.0`. Finale Kriterien: 1 am Code (Claude zusätzlich: alle fünf Namen greifen mit `claude -p --setting-sources project` als Skill im Arbeitsordner, 2.1.334, mit Platzhalter-Text), 2 `bundled::sync` mit `collect` über Benutzerordner und Repositories, 3 `builtin::menu_entries`, 4 `disable-model-invocation` in allen fünf, `instructions::skill_list` und Autark-Systemprompt ohne Arbeitsordner, 5 `match_invocation` über `collect_with_bundled` setzt den Namen, den `is_retro_session` prüft.

## Files touched

`src-tauri/src/skills/` (`bundled.rs`, `bundled/`, `mod.rs`, `builtin.rs`), `sessions/registry.rs`, `codex/session.rs`, `standalone/session.rs`, `docs/decisions/084-mitgelieferte-skills.md`, `docs/code-map.md`, `docs/glossary.md`.

## Commits

`bb0c715` (Auslieferung und Menü), `9d1c342` (Texte und Doku).

## Deviations from plan

- Start trotz offenem Plan „Stufe je Station“, vom Benutzer freigegeben; ADR 083 bleibt für ihn reserviert.
- `implement` und `plan` nennen den Weg, wenn `../commit/SKILL.md` fehlt, weil der Benutzer einen eigenen `commit` hat.
- `session-review` hat zusätzlich einen kurzen Abschnitt für den Fall als Station.

## Follow-ups

- Nicht in der laufenden App gelaufen; Codex und Autark nur am Code gelesen.
- Der Text `plan` nennt `tier`; das Feld bringt erst „Stufe je Station“.
