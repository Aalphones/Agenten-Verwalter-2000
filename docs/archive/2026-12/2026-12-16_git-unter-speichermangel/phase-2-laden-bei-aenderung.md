# Phase 2 — Neu laden nur bei Änderung, Commit-Suche nur nach Befehlen, die committen können

## Kontext

- Plan-README, Abschnitte „Kontrakt“ und „Von mir gesetzt“.
- `src-tauri/src/agents/claude/translate.rs`: `COMMIT_HINTS`, `fn may_commit`, `fn remember_git_call`, `fn ended_git_calls`, `fn is_shell_tool`. Codex und Autark sprechen dasselbe Protokoll und laufen durch dieselbe Übersetzung (Werkzeugnamen `Bash`, `PowerShell`, `Write`, `Edit` in `src-tauri/src/codex/items.rs` und `src-tauri/src/standalone/tools/mod.rs`).
- `src-tauri/src/sessions/registry.rs`: Ereignis-Konstanten (`SESSION_CHANGED_EVENT` ff.), `WRITING_TOOLS`, `struct Outbox`, `fn finish_tool`, die Match-Arme `AgentEvent::CommandFinished` und `AgentEvent::TaskEnded` (in der großen `match` über `AgentEvent`), `fn emit` (Muster: Block mit `BackgroundChangedEvent`), `fn update` (Aufruf `commit_scan::schedule` nach `outbox.emit`), `Session::project_id()`.
- `src-tauri/src/sessions/registry/commit_scan.rs` (ganze Datei, 58 Zeilen).
- `src-tauri/src/db/session_commits.rs` (`insert_all`); Aufrufer `src-tauri/src/commands/git.rs` (`git_commit`).
- `src-tauri/src/changes/model.rs`, `src-tauri/src/background/model.rs` (`BackgroundChangedEvent`), `src-tauri/examples/gen-bindings.rs` (Import-Liste und `export_all`-Aufrufe).
- `src/lib/background.ts` (`onBackgroundChanged`: Muster für den Wrapper), `src/lib/changes.ts`.
- `src/features/changes/useSessionChanges.ts`, `src/features/git/useGitStatus.ts`; Aufrufer: `src/app/App.tsx` (drei Mal `useSessionChanges`, einmal `useGitStatus`), `src/features/implementation/ImplementationView.tsx` (einmal `useSessionChanges`). Die Aufrufer ändern sich nicht.
- `docs/conventions/rust.md`, `docs/conventions/typescript.md`, `docs/conventions/react.md`.
- Vault `frameworks/react.md`, Abschnitt „Fehlerklassen“: `setState` direkt im Effect-Körper bricht die Lint-Prüfung (`set-state-in-effect`). Der neue Effect ruft `reload` nur im Timer-Callback, nie synchron im Körper.

**Was der heutige Code tut (verstanden):** `may_commit` entscheidet, ob ein Shell-Befehl im Vordergrund als möglicher Commit gemerkt wird; nach seinem Ende entsteht `GitCommandEnded` mit dem Zeitfenster, in dem die Commit-Suche (ADR 014) Commits der Session sucht. Heute reicht „git“ irgendwo im Befehl — jedes `git status`, `git diff`, `git log` des Agenten startet eine Suche mit einem Git-Prozess je Ordner. Der 5-s-Takt in beiden Hooks existiert, weil der Kern keine Änderung meldet und ein Dateisystem-Beobachter je Worktree Ressourcen kostet (Kommentar in `useSessionChanges`). `ToolStarted` meldet geschriebene Dateien (`note_touched_files`) vor dem Schreiben; erst `ToolFinished` sagt, dass das Werkzeug fertig ist.

## Abnahmekriterien

- `may_commit(command)` ist genau dann wahr, wenn (a) der kleingeschriebene Befehl `commit`, `.sh`, `.ps1`, `.cmd` oder `.bat` enthält, oder (b) ein Git-Aufruf im Befehl den Unterbefehl `merge`, `rebase`, `cherry-pick`, `revert`, `pull` oder `am` hat. Diese Beispiele gelten (am Code durchgehen):

  | Befehl | `may_commit` |
  |---|---|
  | `git status && git diff --stat` | falsch |
  | `git -C ../repo log --oneline -5` | falsch |
  | `git fetch origin && git push` | falsch |
  | `echo "git merge"` | falsch |
  | `npm run build` | falsch |
  | `git -C ../repo merge main` | wahr |
  | `cd app; git pull --ff-only` | wahr |
  | `& "C:\Program Files\Git\bin\git.exe" rebase main` | wahr |
  | `git -c core.editor=true rebase --continue` | wahr |
  | `GIT_EDITOR=true git cherry-pick abc123` | wahr |
  | `git commit -m "fix: x"` | wahr |
  | `bash scripts/release.sh` | wahr |

- Der Kern sendet `changes://changed` mit `ChangesChangedEvent { project_id, session_id }` nach jedem `update`, in dem ein dateischreibendes Werkzeug (`WRITING_TOOLS`) fertig wurde, ein Befehl (`CommandFinished`) oder ein Hintergrundlauf (`TaskEnded`) endete oder ein Zeitfenster für die Commit-Suche entstand; und aus der Commit-Suche, wenn sie mindestens einen Commit neu zugeordnet hat.
- `session_commits::insert_all` liefert die Zahl der neu eingefügten Zeilen; `git_commit` kompiliert unverändert.
- `useSessionChanges` und `useGitStatus` haben keinen 5-s-Takt mehr. Sie laden: wie bisher beim Wählen, bei Statuswechsel, beim Sichtbarwerden und beim Fenster-Fokus; neu 1500 ms nach dem letzten `changes://changed` mit gleicher `projectId`, solange sichtbar (über `reload`, damit eine laufende, ältere Abfrage verfällt); alle 60 s, solange sichtbar.
- `src/lib/bindings/ChangesChangedEvent.ts` existiert; Prüfkette grün.

## Checkliste

- [x] `translate.rs`: `COMMIT_HINTS` ohne `"git"` (`[&str; 5]`: `commit`, `.sh`, `.ps1`, `.cmd`, `.bat`), Doc-Kommentar: „Woran ein Shell-Befehl zu erkennen ist, der committen kann, ohne Git-Unterbefehl: ein Commit-Helfer oder ein Skript, dessen Inhalt der Befehl nicht verrät.“ Neu, mit Doc-Kommentaren: `COMMITTING_SUBCOMMANDS: [&str; 6] = ["merge", "rebase", "cherry-pick", "revert", "pull", "am"]` (Git-Unterbefehle, die außer `commit` Commits auf den Branch bringen) und `GIT_OPTIONS_WITH_VALUE: [&str; 7] = ["-c", "-C", "--git-dir", "--work-tree", "--namespace", "--config-env", "--super-prefix"]` (globale Git-Optionen, deren Wert als eigenes Wort folgt).
- [x] `translate.rs`: `enum ShellToken { Word(String), Separator }` und `fn shell_tokens(command: &str) -> Vec<ShellToken>`: Zeichen für Zeichen; innerhalb von `'…'` bzw. `"…"` gehört alles bis zum schließenden gleichen Zeichen zum Wort (Anführungszeichen selbst nicht); außerhalb beendet Leerraum ein Wort, und `;`, `&`, `|`, `(`, `)`, Zeilenumbruch beenden ein Wort und erzeugen `Separator`. Leere Wörter entfallen.
- [x] `translate.rs`: `fn is_git_program(word: &str) -> bool`: Teil nach dem letzten `/` bzw. `\`, kleingeschrieben, ein `.exe` am Ende abgeschnitten, gleich `git`.
- [x] `translate.rs`: `fn git_subcommands(command: &str) -> Vec<String>`: über die Tokens; bei einem Wort mit `is_git_program` die folgenden Wörter bis zum nächsten `Separator` lesen: ein Wort, das mit `-` beginnt, überspringen — steht es genau so in `GIT_OPTIONS_WITH_VALUE`, auch das Wort danach; das erste andere Wort ist der Unterbefehl (kleingeschrieben in die Liste), dann weiter hinter dem Git-Aufruf suchen.
- [x] `translate.rs`: `may_commit` = (a) wie heute über `COMMIT_HINTS` am kleingeschriebenen Befehl, oder (b) ein Element von `git_subcommands(command)` steht in `COMMITTING_SUBCOMMANDS`. Beispiele der Tabelle oben am Code durchgehen.
- [x] `registry.rs`: Konstante `const CHANGES_CHANGED_EVENT: &str = "changes://changed";` zu den anderen Ereignis-Konstanten (die Kind-Datei `commit_scan.rs` nutzt sie über `super::`).
- [x] `registry.rs`, `struct Outbox`: Feld `changes_touched: bool` mit Doc-Kommentar „Dateien können sich geändert haben (dateischreibendes Werkzeug fertig, Befehl oder Hintergrundlauf beendet): die Oberfläche lädt Changes und Git-Zustand neu (ADR 097).“
- [x] `registry.rs`, `fn finish_tool`: Muster zu `let ChatEntry::Tool { state, tool, .. } = entry else { return; };` erweitern; nach der Prüfung `*state != ToolState::Running` und vor der Zuweisung an `*state`: `if WRITING_TOOLS.contains(&tool.as_str()) { outbox.changes_touched = true; }`.
- [x] `registry.rs`, Match-Arme `AgentEvent::CommandFinished { … }` und `AgentEvent::TaskEnded { … }`: jeweils als Block, zuerst `outbox.changes_touched = true;`, dann der bisherige Aufruf (`finish_command` bzw. `end_task`).
- [x] `registry.rs`, `fn emit`: nach dem Block für `background_changed`: `if self.changes_touched || !self.commit_windows.is_empty()` → `ChangesChangedEvent { project_id: session.project_id().to_owned(), session_id: session.id.clone() }` mit `app.emit(CHANGES_CHANGED_EVENT, event)` senden; Fehler wie die Nachbarn per `session.log_line(format!("Changes-Ereignis nicht gesendet: {error}"))`. Import `crate::changes::model::ChangesChangedEvent`.
- [x] `registry.rs`, `fn update`: `commit_scan::schedule(app.clone(), Arc::clone(session), windows);`.
- [x] `commit_scan.rs`: `pub(super) fn schedule(app: AppHandle, session: Arc<Session>, windows: Vec<(f64, f64)>)`; den Thread-Rumpf teilen in `fn find_commits(session: &Session, windows: &[(f64, f64)]) -> Vec<String>` (alles bis `scan::own_commits`) und `fn save_commits(app: &AppHandle, session: &Session, commits: &[String])` (`insert_all`; `Ok(neu)` mit `neu > 0` → `ChangesChangedEvent` über `super::CHANGES_CHANGED_EVENT` senden, Sendefehler per `log_line`; `Err` → heutige Logzeile). Der Thread ruft `find_commits`, bei nicht leerem Ergebnis `save_commits`. Importe `tauri::{AppHandle, Emitter}` und `crate::changes::model::ChangesChangedEvent`.
- [x] `db/session_commits.rs`, `insert_all`: `Result<usize, CommandError>`; die Rückgaben von `statement.execute(…)` (1 = eingefügt, 0 = schon bekannt) aufsummieren, nach `transaction.commit()` zurückgeben; Doc-Kommentar „… liefert die Zahl der neu eingefügten Zeilen“.
- [x] `changes/model.rs`: `ChangesChangedEvent` laut Kontrakt, Doc-Kommentar „Nutzlast von `changes://changed`: Dateien oder Commits einer Session können sich geändert haben (ADR 097).“
- [x] `examples/gen-bindings.rs`: `ChangesChangedEvent` in die Import-Liste von `changes::model` und `ChangesChangedEvent::export_all(&cfg)?;` neben `SessionChanges::export_all`; dann `pnpm bindings`.
- [x] `src/lib/changes.ts`: `onChangesChanged` nach dem Muster von `onBackgroundChanged` (Konstante `CHANGES_CHANGED_EVENT = 'changes://changed'`, `listen<ChangesChangedEvent>`, JSDoc wie im Kontrakt).
- [x] `useSessionChanges.ts`:
  - `POLL_INTERVAL_MS` und `ACTIVE_STATUSES` samt `isAgentActive` entfernen; neu `FALLBACK_INTERVAL_MS = 60_000` (Doc: fängt Änderungen ohne Signal, etwa von Hand im Ordner) und `CHANGE_SETTLE_MS = 1500` (Doc: mehrere Werkzeuge in Folge lösen ein Laden aus).
  - `projectId` aus `session` ableiten (`session === null ? null : session.projectId`).
  - Takt-Effect: nur noch `if (!isVisible) return undefined;`, Intervall `FALLBACK_INTERVAL_MS`, Abhängigkeiten `[isVisible, load]`.
  - Neuer Effect, Abhängigkeiten `[projectId, isVisible, reload]`: nicht sichtbar oder `projectId === null` → `undefined`. Sonst `let timer: number | undefined;`, `let active = true;`, `let unlisten: UnlistenFn | null = null;`; `onChangesChanged((event) => { if (event.projectId !== projectId) return; window.clearTimeout(timer); timer = window.setTimeout(reload, CHANGE_SETTLE_MS); })`, im `.then` `stop` merken bzw. sofort aufrufen, wenn der Effect schon aufgeräumt ist; Aufräumen: `active = false`, `window.clearTimeout(timer)`, `unlisten?.()`.
  - Doc-Kommentar der Funktion: Auslöser neu aufzählen (Wählen, Statuswechsel, Sichtbarwerden, Fokus, `changes://changed` nach 1,5 s Ruhe, alle 60 s als Rückfall; ADR 097).
- [x] `useGitStatus.ts`: dieselben Schritte (Konstanten, `projectId`, Takt-Effect mit `FALLBACK_INTERVAL_MS`, Ereignis-Effect mit `reload`), Doc-Kommentar entsprechend; der Fetch beim ersten Öffnen bleibt.
- [x] Doc `docs/code-map.md`, Zeile „Changes“: `useSessionChanges` Nachladen → „`useSessionChanges` Nachladen bei `changes://changed` (1,5 s entprellt), Statuswechsel, Fokus und alle 60 s (Reichweite Session/Vorhaben; [ADR 097](decisions/097-git-starts-unter-speichermangel.md))“; im Kern-Teil derselben Zeile `ChangesChangedEvent` in `model.rs` nennen.
- [x] Prüfkette (`scripts/check.ps1`), Commit, Push.

## Report-Back

- Umgesetzt wie geplant; Prüfkette (`scripts/check.ps1`) grün (Exit-Code 0, Clippy ohne Warnungen), nicht in der laufenden App gelaufen, keine Tests (Profil private). Die zwölf Beispiele der Tabelle für `may_commit` am Code durchgegangen: alle wie erwartet.
- Abweichungen vom Plantext: (1) Statt zweier gleicher Effects in `useSessionChanges` und `useGitStatus` steht die Logik einmal in `src/lib/useReloadOnChanges.ts` (`FALLBACK_INTERVAL_MS`, `CHANGE_SETTLE_MS`, Abbruch über `AbortController` statt eines `active`-Flags); der Rückfall ruft `load` (überspringt bei laufender Abfrage), das Ereignis `reload`. (2) Zusätzlicher Auslöser: das Ende eines schreibenden Werkzeugs eines Unteragenten (Arm `SubagentToolOutput` in `registry.rs`), weil `finish_tool` nur Werkzeuge des Hauptagenten trifft. (3) Der 60-s-Rückfall läuft jetzt auch bei ruhendem Agenten (vorher lud der Takt nur bei arbeitendem), sonst erschienen Änderungen von Hand nie ohne Fokuswechsel. (4) ADR 097 präzisiert: der Kern sendet das Ereignis sofort, die Entprellung von 1,5 s macht die Oberfläche; ADR 006 verweist auf ADR 097.
- Grenze der Regel `may_commit`: ein Git-Aufruf in der Zeichenkette einer zweiten Shell (`bash -c "git merge x"`) wird nicht erkannt, ein Commit daraus bleibt der Session unzugeordnet (mit `commit` im Befehl greift Regel (a)). Steht in ADR 097 unter Konsequenzen und im Doc-Kommentar von `may_commit`.
- `insert_all` liefert `usize`; der einzige weitere Aufrufer (`git_commit` in `commands/git.rs`) verwirft den Wert und kompiliert unverändert.
- 🟡 Ob Changes und Git-Zustand rund 1,5 s nach einem Werkzeug des Agenten neu laden und ohne Agent nicht mehr im 5-s-Takt, zeigt erst der Betrieb: ein Werkzeug schreiben lassen und die Git-Prozesse des Verwalters beobachten.
