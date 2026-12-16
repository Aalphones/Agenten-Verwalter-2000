# Phase 3 — Verpasste Commit-Suchen nachholen, Plan abschließen

## Kontext

- Plan-README, Abschnitte „Kontrakt“ (Tabelle `pending_commit_scans`) und „Von mir gesetzt“.
- `src-tauri/src/sessions/registry/commit_scan.rs` im Stand nach Phase 2 (`schedule(app, session, windows)`, `find_commits`, `save_commits`).
- `src-tauri/src/git/mod.rs`: `start_failures()` aus Phase 1.
- `src-tauri/src/db/session_commits.rs` (Muster für ein Tabellen-Modul: Transaktion beim Schreiben, `prepare` + `query_map` beim Lesen), `src-tauri/src/db/mod.rs` (`pub mod …`-Liste), `src-tauri/src/db/migrations.rs` (`MIGRATIONS`), `src-tauri/src/db/migrations/007_session_changes.sql` (Schreibweise: zwei Leerzeichen Einzug, Spalten ausgerichtet, Fremdschlüssel mit `ON DELETE CASCADE`; `PRAGMA foreign_keys = ON` setzt `db/mod.rs`).
- `src-tauri/src/sessions/registry.rs`: `SessionRegistry::restore` (lädt beim Start alle Sessions nicht archivierter Vorhaben), `fn get`, `fn start_reaper` (Muster für eine Startfunktion mit `AppHandle`), Feld `database`.
- `src-tauri/src/lib.rs`, `setup`: Aufrufe `SessionRegistry::start_reaper(…)` und `retention::start(…)`.
- `crate::implementation::now_ms` (ms seit 1970 als `f64`).
- `STATE.md`, `docs/conventions/releases.md`, `scripts/phase-done.ps1`, `scripts/release.ps1` (Befehlstabelle in `AGENTS.md`).
- `docs/conventions/rust.md`.
- Vault `sprachen/rust.md`, Abschnitt „Fehlerklassen“: vor dem Tag einmal `cargo check --release`, eine Prüfkette nur im Debug-Profil fängt nicht alles.
- Vault `werkzeuge/git.md`, Abschnitt „Fehlerklassen“: `git mv` eines Ordners scheitert unter Windows, wenn eine Shell noch in diesem Ordner steht — vor dem Archivieren aus dem Plan-Ordner wechseln.

**Was der heutige Code tut (verstanden):** Die Zeitfenster eines Git-Befehls leben nur im Speicher des Threads „commit-scan“; scheitert Git während der Suche (oder stürzt die App ab), sind sie weg und die Commits fehlen dauerhaft in den Changes der Session. `scan::own_commits` liest je Ordner einen `rev-list` und filtert die Fenster im Speicher — viele Fenster kosten keine zusätzlichen Git-Aufrufe.

## Abnahmekriterien

- Migration 034 legt `pending_commit_scans` und den Index laut Kontrakt an; `MIGRATIONS` hat 34 Einträge.
- `db/pending_commit_scans.rs` bietet `insert_all`, `load_for`, `delete`, `session_ids`, `delete_older_than` (Signaturen in der Checkliste).
- `commit_scan::schedule` speichert die Fenster und startet die Suche der Session; scheitert das Speichern, sucht es einmal wie vor diesem Plan und schreibt eine Logzeile.
- Je Session läuft höchstens ein Such-Thread; ein Anstoß während eines Laufs führt zu genau einem weiteren Durchlauf. Jeder Durchlauf nimmt alle gespeicherten Fenster der Session.
- Ein Durchlauf löscht seine Fenster nur, wenn `git::start_failures()` vorher und nachher gleich ist. Sonst folgt ein Durchlauf nach 30 s, dann nach weiteren 300 s; danach bleiben die Fenster gespeichert.
- Beim App-Start verfallen Fenster, die älter als 7 Tage sind; für jede geladene Session mit Fenstern startet die Suche.
- Neu zugeordnete Commits melden weiter `changes://changed` (aus Phase 2).
- Prüfkette grün, `cargo check --release` grün, Plan archiviert, STATE.md nachgezogen, Release 0.99.0 getaggt und gepusht.

## Checkliste

- [x] `src-tauri/src/db/migrations/034_pending_commit_scans.sql` mit dem SQL aus dem Kontrakt, erste Zeile als Kommentar: `-- Zeitfenster beendeter Git-Befehle, deren Commit-Suche noch aussteht (ADR 097).`
- [x] `src-tauri/src/db/migrations.rs`: `MIGRATIONS: [&str; 34]`, letzter Eintrag `include_str!("migrations/034_pending_commit_scans.sql")`.
- [x] `src-tauri/src/db/pending_commit_scans.rs`, Modul-Doc „Tabelle `pending_commit_scans`: Zeitfenster beendeter Git-Befehle, deren Commit-Suche noch aussteht (ADR 097).“, dazu `pub mod pending_commit_scans;` in `db/mod.rs` (alphabetisch). Inhalt, jede Funktion mit Doc-Kommentar:
  - `pub struct PendingCommitScan { pub id: i64, pub started_at: f64, pub ended_at: f64 }`
  - `pub fn insert_all(connection: &mut Connection, session_id: &str, windows: &[(f64, f64)], created_at: f64) -> Result<(), CommandError>` — eine Transaktion, je Fenster ein `INSERT INTO pending_commit_scans (session_id, started_at, ended_at, created_at) VALUES (?1, ?2, ?3, ?4)`.
  - `pub fn load_for(connection: &Connection, session_id: &str) -> Result<Vec<PendingCommitScan>, CommandError>` — `SELECT id, started_at, ended_at … WHERE session_id = ?1 ORDER BY id`.
  - `pub fn delete(connection: &mut Connection, ids: &[i64]) -> Result<(), CommandError>` — eine Transaktion, je ID `DELETE … WHERE id = ?1`.
  - `pub fn session_ids(connection: &Connection) -> Result<Vec<String>, CommandError>` — `SELECT DISTINCT session_id … ORDER BY session_id`.
  - `pub fn delete_older_than(connection: &Connection, created_before: f64) -> Result<usize, CommandError>` — `DELETE … WHERE created_at < ?1`, liefert die Zahl der gelöschten Zeilen.
- [x] `commit_scan.rs`, Modul-Doc ergänzen: „Die Zeitfenster liegen in `pending_commit_scans`, bis eine Suche ohne Startfehler von Git durchlief; gescheiterte Suchen laufen nach 30 s und 300 s erneut und beim nächsten App-Start (ADR 097).“
- [x] `commit_scan.rs`, Konstanten und Zustand, mit Doc-Kommentaren:
  - `const RETRY_DELAYS: [Duration; 2] = [Duration::from_secs(30), Duration::from_secs(300)];`
  - `pub(super) const MAX_PENDING_AGE_MS: f64 = 7.0 * 24.0 * 60.0 * 60.0 * 1000.0;`
  - `static RUNNING: Mutex<BTreeMap<String, bool>> = Mutex::new(BTreeMap::new());` — Sessions mit laufender Suche; `true` = während des Laufs kamen Fenster dazu. `BTreeMap`, weil `HashMap::new` in einem `static` nicht erlaubt ist. Sperre immer mit `.lock().unwrap_or_else(PoisonError::into_inner)`.
- [x] `commit_scan.rs`, `schedule(app, session, windows)`: `pending_commit_scans::insert_all(connection, &session.id, &windows, now_ms())` über `session.database.with`. Fehler → `session.log_line(format!("Zeitfenster der Commit-Suche nicht gespeichert: {error}"))` und `spawn_once(app, session, windows)`; sonst `start(app, session)`.
- [x] `commit_scan.rs`, `fn spawn_once(app: AppHandle, session: Arc<Session>, windows: Vec<(f64, f64)>)`: der bisherige Thread aus Phase 2 (`find_commits`, bei Treffern `save_commits`), Kommentar „Ohne gespeicherte Fenster: einmal suchen wie vor ADR 097.“
- [x] `commit_scan.rs`, `pub(super) fn start(app: AppHandle, session: Arc<Session>)`: unter der Sperre von `RUNNING` — steht die Session schon drin, ihren Wert auf `true` setzen und zurückkehren; sonst mit `false` eintragen. Danach (Sperre frei) Thread „commit-scan“ mit `run(&app, &session)` starten; scheitert der Start, Eintrag aus `RUNNING` entfernen und `session.log_line(format!("Commit-Suche nicht gestartet: {error}"))`.
- [x] `commit_scan.rs`, `fn run(app: &AppHandle, session: &Session)`: `let mut retries = 0;` Schleife: `scan_pending` liefert `false` und `retries < RETRY_DELAYS.len()` → `thread::sleep(RETRY_DELAYS[retries])`, `retries += 1`, `continue`. Sonst Sperre von `RUNNING`: Wert der Session `true` → auf `false` setzen, `retries = 0`, nächste Runde; sonst Eintrag entfernen und zurückkehren. Kommentar an der Stelle nach dem letzten Fehlschlag: „Aufgegeben: die Fenster bleiben gespeichert; der nächste Anstoß oder App-Start holt sie nach.“
- [x] `commit_scan.rs`, `fn scan_pending(app: &AppHandle, session: &Session) -> bool` (Doc: ein Durchlauf über alle gespeicherten Fenster; `true`, wenn Git dabei immer starten konnte oder nichts zu tun war): `load_for` (Fehler → Logzeile „Ausstehende Commit-Suchen nicht gelesen: …“, `true`); leer → `true`; Fenster als `Vec<(f64, f64)>`; `let before = git::start_failures();` `find_commits`; bei Treffern `save_commits`; `git::start_failures() != before` → `false`; sonst `delete` mit den IDs dieses Durchlaufs (Fehler → Logzeile „Erledigte Commit-Suchen nicht gelöscht: …“) und `true`. Fenster, die während des Durchlaufs dazukamen, haben neue IDs und bleiben für den Folgedurchlauf.
- [x] `registry.rs`: `pub fn resume_commit_scans(app: AppHandle)` direkt hinter `start_reaper`, Doc-Kommentar „Holt Commit-Suchen nach, deren Zeitfenster beim letzten Lauf offen blieben; Fenster älter als 7 Tage verfallen (ADR 097). Sessions archivierter Vorhaben sind nicht geladen; ihre Fenster verfallen.“ Rumpf: `let registry = app.state::<SessionRegistry>();` in einem `registry.database.with(…)`: `delete_older_than(connection, now_ms() - commit_scan::MAX_PENDING_AGE_MS)?` und `session_ids(connection)`; Fehler → `eprintln!("Ausstehende Commit-Suchen nicht gelesen: {error}")` und Ende. Für jede ID: `if let Ok(session) = registry.get(&id) { commit_scan::start(app.clone(), session); }`.
- [x] `src-tauri/src/lib.rs`, `setup`: direkt nach `SessionRegistry::start_reaper(app.handle().clone());` die Zeile `SessionRegistry::resume_commit_scans(app.handle().clone());`.
- [x] Doc `docs/code-map.md`: Zeile „Persistenz (SQLite)“ nennt `pending_commit_scans.rs`; die Zeile, die die Commit-Suche nennt (Grep `commit_scan`; fehlt sie, die Zeile „Changes“), ergänzt „ausstehende Zeitfenster in `pending_commit_scans`, Nachholen nach 30 s, 300 s und beim App-Start (Migration 034, [ADR 097](decisions/097-git-starts-unter-speichermangel.md))“.
- [x] Prüfkette (`scripts/check.ps1`), Commit, Push.
- [x] Plan abschließen:
  - Plan-README: `## Summary`, `## Files touched`, `## Commits`, `## Deviations from plan` füllen; unter `## Follow-ups` die beiden Prüfwege für den Betrieb eintragen (Befehle unten).
  - `scripts/phase-done.ps1 -PlanDir docs/planning/2026-12-16_git-unter-speichermangel -Phase 3`.
  - `STATE.md`: oben einen Eintrag „**Zuletzt archiviert (Git unter Speichermangel):**“ mit Link auf die archivierte README, ADR 097, Migration 034, Release `v0.99.0`, Satz zum Ergebnis und 🟡-Satz: nicht in der laufenden App gelaufen; Fehlermodus und Fensterfreiheit sind erst im Betrieb belegbar (Prüfwege in den Follow-ups).
  - Aus dem Plan-Ordner wechseln, dann `git mv docs/planning/2026-12-16_git-unter-speichermangel docs/archive/2026-12/2026-12-16_git-unter-speichermangel`; Links in `STATE.md` auf den Archivpfad.
  - Commit und Push der Abschluss-Doku.
  - `cargo check --release --manifest-path src-tauri/Cargo.toml` grün.
  - Release nach `docs/conventions/releases.md`: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version 0.99.0` (vorher mit `-DryRun`).

Prüfwege für den Betrieb (in die Follow-ups übernehmen, nicht selbst ausführen — sie brauchen den installierten Stand 0.99.0):

```powershell
# Fehlermodus des Verwalters und seiner Kindprozesse: Bit 0 muss überall 0 sein.
Add-Type -Namespace Probe -Name Nt -MemberDefinition '[DllImport("ntdll.dll")] public static extern int NtQueryInformationProcess(IntPtr process, int infoClass, out uint value, int length, IntPtr returned);'
$app = Get-Process | Where-Object { $_.Path -like '*verwalter*' } | Select-Object -First 1
$children = Get-CimInstance Win32_Process -Filter "ParentProcessId=$($app.Id)" | ForEach-Object { Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }
foreach ($process in @($app) + @($children)) { $mode = [uint32]0; [void][Probe.Nt]::NtQueryInformationProcess($process.Handle, 12, [ref]$mode, 4, [IntPtr]::Zero); '{0} {1}: 0x{2:X}' -f $process.Id, $process.ProcessName, $mode }

# Fensterfreiheit: nach einem Ereignis 2004 darf kein Ereignis 26 für git.exe mehr folgen.
Get-WinEvent -FilterHashtable @{ LogName = 'System'; Id = 26, 2004; StartTime = (Get-Date).AddDays(-7) } | Select-Object TimeCreated, Id, Message
```

## Report-Back

- Umgesetzt wie geplant; Prüfkette (`scripts/check.ps1`) grün (Exit-Code 0, Clippy ohne Warnungen), nicht in der laufenden App gelaufen, keine Tests (Profil private). Migration 034 an einer Kopie der echten Datenbank geprüft (`scripts/db-copy.ps1`, Python-Probe im Scratchpad): `user_version` 34, Index und Fremdschlüssel mit `ON DELETE CASCADE` vorhanden, die SQL-Anweisungen der fünf Funktionen laufen, eine Zeile mit unbekannter Session wird abgewiesen.
- Abweichungen vom Plantext: (1) `now_ms` kommt über den Import der Registry (`super::now_ms`) statt aus `crate::implementation`. (2) Der Thread-Name steht als Konstante `THREAD_NAME` für `spawn_once` und `start`, die Sperre von `RUNNING` in `lock_running()`. (3) Der Kommentar zum Aufgeben steht vor der Prüfung auf einen Folgedurchlauf, weil `run` dort nach Erfolg wie nach dem letzten Fehlschlag ankommt. (4) Aus FINDINGS: das Fazit wurde nach einem endgültigen Git-Startfehler nicht von selbst neu angestoßen, der Grund stand nur auf stderr; `report::run_summary` speichert jetzt den Satz „Der Bericht ist unvollständig …“ als Fehler des Fazits, die Oberfläche zeigt ihn in der Leiste „Fazit fehlgeschlagen.“ mit „Neu schreiben“ (eigener Commit). (5) Glossar „Startfehler (Git)“ und ADR 097 (Konsequenzen: Fazit, Pause der Commit-Suche) nachgezogen.
- Panik im Such-Thread: im Release bricht die App ab (`panic = "abort"`), der nächste Start holt die Fenster nach; im Debug-Bau bliebe der Eintrag in `RUNNING` stehen, und die Suche dieser Session ruhte bis zum Neustart.
- 🟡 Während der Pause von 30 s bzw. 300 s wartet auch die Zuordnung neuer Commits derselben Session, und ein Startfehler eines anderen Threads lässt einen Durchlauf als gescheitert gelten (gewollt, ADR 097). Ob das Nachholen greift, zeigt erst ein echter Startfehler im Betrieb.
