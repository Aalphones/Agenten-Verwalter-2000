# Git unter Speichermangel: keine Fehlerfenster, keine verlorenen Commit-Zuordnungen, weniger Git-Aufrufe

Geht Windows die Speicherzusage aus (Arbeitsspeicher plus Auslagerungsdatei), scheitert der Start von `git.exe` mit 0xC0000142 oder 0xC000012D; das Systemprotokoll dieses Rechners verzeichnete bis zum 2026-12-16 95 Fehlerfenster für `git.exe`. Der Verwalter lässt diese modalen Fenster zu, sein Git-Aufruf wartet bis zum Klick. Gescheiterte lesende Aufrufe gelten an mehreren Stellen still als „nichts gefunden“ (Commit-Suche in `changes/scan.rs`, Worktree-Liste in `worktrees::listed_worktrees`, optionale Einträge in `changes::load`), und die Commit-Suche läuft je Git-Befehl des Agenten genau einmal: eine verpasste Zuordnung fehlt dauerhaft in den Changes. Zugleich fragt die Oberfläche alle 5 s die Changes (in „Dateien“ zweimal) und den Git-Zustand ab, und die Commit-Suche läuft nach jedem Befehl, der „git“ enthält. Ziel: Startfehler ohne Fenster und mit Wiederholung, sichtbare statt stiller Lücken, nachgeholte Commit-Suchen, Git-Abfragen nur nach Änderungen. Entscheidungen und Gründe: ADR 097 (entsteht in Phase 1).

## Phasen

| # | Phase | Datei | Rating | Status |
|---|---|---|---|---|
| 1 | Git-Starts ohne Fehlerfenster, mit Wiederholung und Deckel | [phase-1-git-starts.md](phase-1-git-starts.md) | heikel | complete |
| 2 | Neu laden nur bei Änderung, Commit-Suche nur nach Befehlen, die committen können | [phase-2-laden-bei-aenderung.md](phase-2-laden-bei-aenderung.md) | standard | complete |
| 3 | Verpasste Commit-Suchen nachholen, Plan abschließen | [phase-3-commit-suche-nachholen.md](phase-3-commit-suche-nachholen.md) | heikel | pending |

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

- 🟡 **Erbt jeder Git-Prozess den Fehlermodus?** Angenommen: `std::process::Command` setzt unter Windows kein `CREATE_DEFAULT_ERROR_MODE` (die Rust-Quellen liegen auf diesem Rechner nicht vor). Prüfweg nach dem Release im laufenden Verwalter: Fehlermodus des Verwalters und eines seiner Kindprozesse lesen, Bit 0 muss bei beiden 0 sein (Befehl in Phase 3).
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

## Files touched

## Commits

## Deviations from plan

## Follow-ups
