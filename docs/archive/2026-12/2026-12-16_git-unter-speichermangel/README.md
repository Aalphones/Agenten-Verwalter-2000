# Git unter Speichermangel: keine Fehlerfenster, keine verlorenen Commit-Zuordnungen, weniger Git-Aufrufe

Geht Windows die Speicherzusage aus (Arbeitsspeicher plus Auslagerungsdatei), scheitert der Start von `git.exe` mit 0xC0000142 oder 0xC000012D; das Systemprotokoll dieses Rechners verzeichnete bis zum 2026-12-16 95 Fehlerfenster für `git.exe`. Der Verwalter lässt diese modalen Fenster zu, sein Git-Aufruf wartet bis zum Klick. Gescheiterte lesende Aufrufe gelten an mehreren Stellen still als „nichts gefunden“ (Commit-Suche in `changes/scan.rs`, Worktree-Liste in `worktrees::listed_worktrees`, optionale Einträge in `changes::load`), und die Commit-Suche läuft je Git-Befehl des Agenten genau einmal: eine verpasste Zuordnung fehlt dauerhaft in den Changes. Zugleich fragt die Oberfläche alle 5 s die Changes (in „Dateien“ zweimal) und den Git-Zustand ab, und die Commit-Suche läuft nach jedem Befehl, der „git“ enthält. Ziel: Startfehler ohne Fenster und mit Wiederholung, sichtbare statt stiller Lücken, nachgeholte Commit-Suchen, Git-Abfragen nur nach Änderungen. Entscheidungen und Gründe: ADR 097 (entsteht in Phase 1).

## Phasen

| # | Phase | Datei | Rating | Status |
|---|---|---|---|---|
| 1 | Git-Starts ohne Fehlerfenster, mit Wiederholung und Deckel | [phase-1-git-starts.md](phase-1-git-starts.md) | heikel | complete |
| 2 | Neu laden nur bei Änderung, Commit-Suche nur nach Befehlen, die committen können | [phase-2-laden-bei-aenderung.md](phase-2-laden-bei-aenderung.md) | standard | complete |
| 3 | Verpasste Commit-Suchen nachholen, Plan abschließen | [phase-3-commit-suche-nachholen.md](phase-3-commit-suche-nachholen.md) | heikel | complete |

## Kontrakt

Rust, genau diese Namen und Signaturen:

```rust
// src-tauri/src/error.rs — neue Variante von CommandError, serialisiert als { kind: "gitStart", message }
#[error("{0}")]
GitStart(String),

// src-tauri/src/processes/mod.rs
/// Windows zeigt für diesen Prozess und seine Kindprozesse keine Fehlerfenster.
pub fn suppress_error_dialogs();

// src-tauri/src/git/mod.rs
/// Zahl der Git-Starts seit App-Start, die auch nach den Wiederholungen scheiterten.
pub fn start_failures() -> u64;
/// `Err(GitStart(…))`, wenn seit `before` ein Git-Start endgültig scheiterte.
pub fn ensure_no_start_failure_since(before: u64, what: &str) -> Result<(), CommandError>;

// src-tauri/src/changes/model.rs — Nutzlast des Ereignisses "changes://changed"
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChangesChangedEvent {
    pub project_id: String,
    pub session_id: String,
}

// src-tauri/src/db/session_commits.rs — Rückgabe neu: Zahl der neu eingefügten Zeilen
pub fn insert_all(connection: &mut Connection, session_id: &str, commits: &[String]) -> Result<usize, CommandError>;
```

TypeScript (`src/lib/changes.ts`):

```ts
/** Dateien oder Commits einer Session können sich geändert haben; danach Changes und Git-Zustand neu laden. */
export function onChangesChanged(callback: (event: ChangesChangedEvent) => void): Promise<UnlistenFn>;
```

Meldungen (ganze Sätze; die Oberfläche zeigt `message` unverändert über den `default`-Zweig von `commandErrorText`):

- Endgültiger Startfehler: `Git konnte nicht starten: <Grund> (Code 0x<NTSTATUS>).` bzw. `… (Fehler <Windows-Fehlernummer>).` — z. B. „Git konnte nicht starten: Windows hat nicht genug Speicher (Code 0xC000012D).“
- Unvollständiges Ergebnis: `<what> ist unvollständig: Git konnte zwischendurch nicht starten, meist fehlt Windows Speicher. Gleich noch einmal versuchen.` mit `what` = „Die Änderungsliste“, „Der Git-Zustand“ bzw. „Der Bericht“.

Tabelle (Migration 034, `src-tauri/src/db/migrations/034_pending_commit_scans.sql`):

```sql
CREATE TABLE pending_commit_scans (
  id         INTEGER PRIMARY KEY,
  session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  started_at REAL NOT NULL,
  ended_at   REAL NOT NULL,
  created_at REAL NOT NULL
);
CREATE INDEX pending_commit_scans_session ON pending_commit_scans (session_id);
```

## Finale Abnahmekriterien

- Der Verwalter setzt beim Start den Fehlermodus, der Windows-Fehlerfenster für ihn und seine Kindprozesse abschaltet.
- Jeder Git-Prozess startet über eine einzige Funktion; ein Start, den Windows mangels Speicher oder Ressourcen abbricht, wird zweimal wiederholt und endet danach mit `GitStart` statt mit einem leeren Ergebnis.
- Höchstens vier lesende Git-Prozesse des Verwalters laufen gleichzeitig; schreibende Befehle warten nie auf einen Platz.
- Changes, Git-Zustand und Review-Bericht melden „… ist unvollständig …“, wenn während ihres Ladens ein Git-Start endgültig scheiterte; die Oberfläche behält dabei die letzten guten Changes und den letzten guten Git-Zustand.
- Changes und Git-Zustand laden nicht mehr im 5-s-Takt: neu geladen wird 1,5 s nach dem Ende eines dateischreibenden Werkzeugs, eines Befehls oder Hintergrundlaufs und nach einer neuen Commit-Zuordnung, dazu wie bisher bei Statuswechsel und Fenster-Fokus und alle 60 s, solange die Ansicht sichtbar ist.
- Die Commit-Suche läuft nur nach Befehlen, die committen können (Regel in Phase 2), und meldet neu zugeordnete Commits an die Oberfläche.
- Zeitfenster der Commit-Suche liegen in SQLite, bis eine Suche ohne Startfehler durchlief; eine gescheiterte Suche läuft nach 30 s, nach weiteren 300 s und beim nächsten App-Start erneut; Fenster älter als 7 Tage verfallen.
- ADR 097, Code-Map und Glossar sind nachgezogen; Release 0.99.0 ist getaggt.

## Unsichere Stellen

- 🟡 **Erbt jeder Git-Prozess den Fehlermodus?** Angenommen: `std::process::Command` setzt unter Windows kein `CREATE_DEFAULT_ERROR_MODE` (die Rust-Quellen liegen auf diesem Rechner nicht vor). Prüfweg nach dem Release im laufenden Verwalter: Fehlermodus des Verwalters und eines seiner Kindprozesse lesen, Bit 0 muss bei beiden 0 sein (Befehl unter Follow-ups).
- 🟡 **Unterdrückt der Modus das Fenster bei 0xC0000142?** Nur im Betrieb beobachtbar: steht im Systemprotokoll ein Ereignis 2004 (Ressourcen-Erschöpfung), darf danach kein Ereignis 26 (Anwendungspopup) für `git.exe` mehr folgen.
- 🟡 **Änderungen von Hand** (Editor oder Terminal außerhalb des Agenten) erscheinen erst bei Fokuswechsel, Statuswechsel oder nach höchstens 60 s. Gewollt; stört es im Betrieb, ist `FALLBACK_INTERVAL_MS` die Stellschraube.

## Von mir gesetzt

- **Fehlermodus `SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX`:** der erste Wert unterdrückt das Fenster bei gescheiterter Initialisierung, der zweite das Absturzfenster der Windows-Fehlerberichterstattung; beide halten sonst den wartenden Aufrufer fest. Folge: Abstürze der App und ihrer Kindprozesse rufen die Windows-Fehlerberichterstattung nicht mehr auf.
- **Zwei Wiederholungen nach 500 ms und 2000 ms:** Speicherengpässe dauern Sekunden; mehr Versuche verlängern nur das Warten der Oberfläche.
- **Wiederholung auch bei schreibenden Befehlen:** ein Prozess, der an der Initialisierung scheitert, hat keine Zeile Git ausgeführt.
- **Deckel 4 nur für lesende Aufrufe, Wartezeit höchstens 30 s:** lesende Aufrufe kommen in Schüben (ein Thread je Quelle und Ordner); schreibende stößt der Benutzer einzeln an. Nach 30 s läuft ein lesender Aufruf ohne Platz, damit ein hängender Prozess nicht alle anderen festhält.
- **Zählerabgleich an drei Einstiegspunkten statt Fehler an jeder Aufrufstelle durchreichen:** die stillen Stellen bleiben unverändert, der Einstiegspunkt erkennt jeden endgültigen Startfehler während seiner Arbeit. Ein gleichzeitiger Startfehler eines anderen Threads markiert das Ergebnis ebenfalls als unvollständig — lieber einmal zu oft neu laden als still zu wenig zeigen.
- **Fehler statt Teilergebnis:** Changes und Git-Zustand behalten die letzten guten Daten und zeigen den Satz (heutiges Verhalten der Hooks bei Fehlern); der Bericht zeigt den Satz statt eines Berichts mit Lücken.
- **Ereignis statt Dateisystem-Beobachter:** ein Beobachter kostet je Worktree Ressourcen, auch wenn niemand hinsieht (Kommentar in `useSessionChanges`); das Ereignis entsteht aus Signalen, die der Kern schon hat.
- **Auslöser am Ende des Werkzeugs, nicht am Anfang:** `ToolStarted` meldet die Datei, bevor sie geschrieben ist; das Ereignis folgt auf `ToolFinished` (dateischreibende Werkzeuge), `CommandFinished` und `TaskEnded`. Codex und Autark laufen durch dieselbe Übersetzung und dieselben Werkzeugnamen (`Bash`, `Write`, `Edit`).
- **Entprellung 1,5 s, Rückfall 60 s:** mehrere Werkzeuge in Folge lösen ein Laden aus; der Rückfall fängt Änderungen ohne Signal. Nicht sichtbare Ansichten laden auf das Ereignis nicht (wie heute beim Takt), sondern beim Sichtbarwerden.
- **Ausstehende Zeitfenster in SQLite statt im Speicher:** sie überleben einen Absturz oder Neustart der App; Nachholen nach 30 s und 300 s, Verfall nach 7 Tagen.
- **Je Session höchstens eine laufende Commit-Suche:** weitere Anstöße merken sich einen Folgedurchlauf; jeder Durchlauf nimmt alle gespeicherten Fenster der Session.
- **Nummern:** ADR 097, Migration 034, Version 0.99.0 (weder STATE.md noch der geparkte Plan in `docs/planning/` reservieren sie, Stand 2026-12-16).
- **Keine neuen automatisierten Tests;** Prüfweg je Phase über Prüfkette und die Beispiele in den Abnahmekriterien.

## Außerhalb des Plans

- Die Auslagerungsdatei zu vergrößern beseitigt die Ursache auf diesem Rechner; das ist eine Systemeinstellung, kein Code.

## Summary

Git-Starts unter Speichermangel zeigen keine Windows-Fehlerfenster mehr: der Verwalter setzt beim Start `SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX`, Kindprozesse erben den Modus. Jeder Git-Prozess startet über eine Funktion in `git/mod.rs`; ein Start, den Windows mangels Speicher oder Ressourcen abbricht, läuft nach 500 ms und 2000 ms erneut und endet sonst mit `GitStart`. Höchstens vier lesende Git-Prozesse laufen gleichzeitig. Changes, Git-Zustand und Review-Bericht melden „… ist unvollständig …“, wenn während ihres Ladens ein Git-Start endgültig scheiterte; das Fazit zeigt den Satz als Fehler mit „Neu schreiben“. Changes und Git-Zustand laden 1,5 s nach `changes://changed` und alle 60 s statt im 5-s-Takt; die Commit-Suche läuft nur nach Befehlen, die committen können. Ihre Zeitfenster liegen in SQLite (Migration 034), bis ein Durchlauf ohne Startfehler gelang, mit Nachholen nach 30 s, 300 s und beim App-Start; Fenster älter als 7 Tage verfallen. ADR 097, Release `v0.99.0`. Prüfkette in allen drei Phasen grün, nicht in der laufenden App gelaufen, keine Tests (Profil private).

## Files touched

- Git-Starts: `src-tauri/src/git/mod.rs`, `src-tauri/src/processes/mod.rs`, `src-tauri/src/main.rs`, `src-tauri/src/error.rs`, `src-tauri/Cargo.toml`.
- Einstiegspunkte mit Zählerabgleich: `src-tauri/src/commands/changes.rs`, `src-tauri/src/commands/git.rs`, `src-tauri/src/report/mod.rs`.
- Ereignis und Commit-Suche: `src-tauri/src/agents/claude/translate.rs`, `src-tauri/src/changes/model.rs`, `src-tauri/src/sessions/registry.rs`, `src-tauri/src/sessions/registry/commit_scan.rs`, `src-tauri/src/db/session_commits.rs`, `src-tauri/src/lib.rs`, `src-tauri/examples/gen-bindings.rs`.
- Persistenz: `src-tauri/src/db/migrations/034_pending_commit_scans.sql`, `src-tauri/src/db/migrations.rs`, `src-tauri/src/db/mod.rs`, `src-tauri/src/db/pending_commit_scans.rs`.
- Oberfläche: `src/lib/useReloadOnChanges.ts`, `src/lib/changes.ts`, `src/lib/bindings/ChangesChangedEvent.ts`, `src/lib/bindings/CommandError.ts`, `src/features/changes/useSessionChanges.ts`, `src/features/git/useGitStatus.ts`.
- Doku: `docs/decisions/097-git-starts-unter-speichermangel.md`, `docs/decisions/006-changes-und-diff.md`, `docs/code-map.md`, `docs/glossary.md`, `STATE.md`.

## Commits

- `b527e3d2` docs(git): Plan für Git-Starts unter Speichermangel anlegen
- `2e0ab311` fix(git): Git-Starts ohne Fehlerfenster, mit Wiederholung und Deckel (Phase 1)
- `b0f57654` perf(git): Changes und Git-Zustand nur nach Änderungen neu laden (Phase 2)
- `f6336603` fix(report): Fazit nennt einen Git-Startfehler als Grund (Phase 3, aus FINDINGS)
- `809bb284` fix(git): verpasste Commit-Suchen nachholen (Phase 3)
- danach der Abschluss-Commit dieser README und `chore(release): v0.99.0`

## Deviations from plan

- Phase 1: Reihenfolge der Funktionen in `git/mod.rs` anders als im Plantext, `Attempt::from_output` und `Attempt::from_spawn_error` fassen die Auswertung zusammen, der Exit-Code wird mit `cast_unsigned()` umgedeutet (Report-Back Phase 1).
- Phase 2: die Lade-Logik steht einmal in `src/lib/useReloadOnChanges.ts` statt in zwei Hooks; zusätzlicher Auslöser für schreibende Werkzeuge von Unteragenten; der 60-s-Rückfall läuft auch bei ruhendem Agenten; ADR 006 verweist auf ADR 097 (Report-Back Phase 2).
- Phase 3: `super::now_ms` statt `crate::implementation::now_ms`, Konstante `THREAD_NAME` und `lock_running()`; das Fazit zeigt einen Git-Startfehler als Fehler mit „Neu schreiben“ (aus FINDINGS); Glossar und ADR 097 um Nachholen, Fazit und Pause ergänzt (Report-Back Phase 3).

## Follow-ups

- Prüfwege für den Betrieb, mit dem installierten Stand 0.99.0 im laufenden Verwalter:

```powershell
# Fehlermodus des Verwalters und seiner Kindprozesse: Bit 0 muss überall 0 sein.
Add-Type -Namespace Probe -Name Nt -MemberDefinition '[DllImport("ntdll.dll")] public static extern int NtQueryInformationProcess(IntPtr process, int infoClass, out uint value, int length, IntPtr returned);'
$app = Get-Process | Where-Object { $_.Path -like '*verwalter*' } | Select-Object -First 1
$children = Get-CimInstance Win32_Process -Filter "ParentProcessId=$($app.Id)" | ForEach-Object { Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }
foreach ($process in @($app) + @($children)) { $mode = [uint32]0; [void][Probe.Nt]::NtQueryInformationProcess($process.Handle, 12, [ref]$mode, 4, [IntPtr]::Zero); '{0} {1}: 0x{2:X}' -f $process.Id, $process.ProcessName, $mode }

# Fensterfreiheit: nach einem Ereignis 2004 darf kein Ereignis 26 für git.exe mehr folgen.
Get-WinEvent -FilterHashtable @{ LogName = 'System'; Id = 26, 2004; StartTime = (Get-Date).AddDays(-7) } | Select-Object TimeCreated, Id, Message
```

- Neu laden nach Änderungen im Betrieb beobachten: ein Werkzeug des Agenten schreiben lassen, Changes und Git-Zustand müssen rund 1,5 s danach neu laden; ohne Agent laufen keine Git-Prozesse des Verwalters im 5-s-Takt mehr.
- Stören Änderungen von Hand, die erst nach bis zu 60 s erscheinen, ist `FALLBACK_INTERVAL_MS` in `src/lib/useReloadOnChanges.ts` die Stellschraube.
