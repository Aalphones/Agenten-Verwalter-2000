# Phase 1 — Diagnose-Protokoll

Der Kern schreibt eine Protokolldatei, aus der sich ein Einfrieren oder ein Absturz nachträglich erklären lässt: wer wie lange auf die Datenbank oder eine Session gewartet hat, wann der Hauptfaden oder die Anzeige stand und wie voll die Speicherzusage war.

## Kontext

- Plan-README: „Für jede Phase“ (🔴 App nicht starten) und „Kontrakt“ (Namen, Signaturen, Bereiche, Inhaltsregel sind verbindlich).
- `docs/knowledge/stoerung-speichermangel.md`: der Befund, den das Protokoll künftig belegen soll.
- `src-tauri/src/lib.rs`: `setup` (Z. 117–185), `invoke_handler` (ab Z. 186), `.run(…)` (Z. 393–403). `src-tauri/src/main.rs`: die Unterbefehle `standalone`, `codex`, `codex-hook` laufen ohne `setup` und damit ohne Protokoll.
- `src-tauri/src/db/mod.rs`: `Database::with` (Z. 63–73) und die Sperr-Regel im Modulkommentar. `Database` wird auch von Proben und Unterbefehlen benutzt.
- `src-tauri/src/sessions/registry.rs`: `Session::lock` (Z. 2641), `Session::lock_loaded` (Z. 2647).
- `src-tauri/src/memory/mod.rs`: `MemoryService` (Z. 50–122); `src-tauri/src/memory/model.rs`: `MemorySnapshot`, `MemoryLevel`.
- `src-tauri/src/processes/mod.rs`: `suppress_error_dialogs` als Muster für einen `#[cfg(windows)]`-Block mit `windows_sys` samt `SAFETY`-Kommentar.
- `src-tauri/src/consumption/tools.rs`: Muster für `chrono::Local`.
- `src-tauri/src/settings/model.rs`: `SettingsOverview` (Z. 144); `src-tauri/src/settings/mod.rs` Z. 498: dort wird `workspaces_dir` gefüllt.
- `src/features/settings/settingsCatalog.ts`: Eintrag `workspaces` (Z. 212); `src/features/settings/SettingsView.tsx`: Zweig `'workspaces'` (um Z. 478–490) mit `renderRevealButton`.
- `src/features/chat/useChatEntries.ts`: die zwei Aufrufe von `getChatHistory` (Z. 164 und 215).
- `src/app/App.tsx`: Hook-Aufrufe im Rumpf von `App` (z. B. `useViewedSession`, Z. 505).
- `src-tauri/examples/memory-probe.rs`: Muster einer Probe ohne Fenster; `docs/probes.md`: Tabelle der Proben.
- `docs/conventions/rust.md`, `typescript.md`, `react.md`, `linting.md`; `docs/code-map.md`; `docs/glossary.md`.
- Vault, jeweils nur der Abschnitt „Fehlerklassen“:
  - `sprachen/rust.md`: ein mit `#[cfg(debug_assertions)]` gesperrtes Stück fehlt im Release-Bau und bricht dort erst beim Tag → hier nur `cfg!(debug_assertions)` zur Laufzeit. Ein Beispiel mit Fenster braucht ein eingebettetes Manifest → die Probe dieser Phase öffnet kein Fenster.
  - `frameworks/react.md`: `setState` direkt im Effect-Körper bricht die Lint-Prüfung → der Herzschlag hält seinen Stand in lokalen Variablen des Effects, nicht in State.
  - `systeme/windows.md`: bei erschöpfter Speicherzusage scheitern Prozessstarts und Speicheranforderungen → das Protokoll öffnet seine Datei beim Start und hält sie offen; im Fehlerfall entsteht kein neuer Faden und kein neues Handle.

## Abnahmekriterien

1. `diagnostics::init(data_dir, redirect_stderr)` legt `<data_dir>/logs` an und öffnet `verwalter.log` zum Anhängen. Scheitert das, schreibt `init` einen Satz auf die Fehlerausgabe, und jeder spätere Aufruf von `diagnostics::log` tut nichts. Vor `init` und in Prozessen ohne `init` (Proben, Unterbefehle) tut `log` ebenfalls nichts.
2. Eine Zeile je Aufruf im Format `JJJJ-MM-TT HH:MM:SS.mmm [bereich] Text`, Ortszeit über `chrono::Local`. Zeilenumbrüche im Text werden zu Leerzeichen. Jede Zeile wird sofort in die Datei geschrieben, ohne Puffer im Prozess.
3. Erreicht `verwalter.log` 5 MiB, wird sie zu `verwalter.1.log`, die bisherige `verwalter.1.log` zu `verwalter.2.log`, eine bisherige `verwalter.2.log` wird gelöscht; danach beginnt eine neue `verwalter.log`. Es gibt nie mehr als drei Dateien.
4. `log` und `slow_lock` geraten nie in Panik und geben keinen Fehler zurück: eine vergiftete Sperre wird übernommen (`PoisonError::into_inner`), ein Schreib- oder Umbenennungsfehler verworfen.
5. Mit `redirect_stderr = true` schreibt unter Windows jedes spätere `eprintln!` des Prozesses nach `logs\stderr.log` (zum Anhängen geöffnet; ist die Datei beim Start größer als 5 MiB, wird sie vorher zu `stderr.1.log`). Die App übergibt `!cfg!(debug_assertions)`, die Probe `true`. Auf anderen Systemen bleibt der Parameter wirkungslos.
6. `Database::with` misst Warten und Halten der Sperre und ruft nach deren Freigabe `diagnostics::slow_lock("db", …)`. Eine Zeile entsteht, wenn gewartet ≥ 250 ms oder gehalten ≥ 500 ms: `[db] gewartet 312 ms, gehalten 40 ms — src\sessions\registry.rs:1234`. Die Fundstelle ist die des Aufrufers von `with` (`#[track_caller]`).
7. `Session::lock` misst das Warten und schreibt ab 250 ms `[session] gewartet 800 ms — <Fundstelle des Aufrufers>`. `Session::lock_loaded` reicht die Fundstelle seines Aufrufers durch (`#[track_caller]`) und schreibt zusätzlich ab 250 ms Ladezeit `[session] Verlauf geladen in 410 ms (1234 Einträge) — <Fundstelle>`.
8. Ein Faden `diagnostics-watchdog` schickt alle 2 s einen leeren Auftrag an den Hauptfaden (`AppHandle::run_on_main_thread`). Kommt die Antwort nicht binnen 1 s, schreibt er `[hauptfaden] blockiert seit über 1 s`, wartet weiter auf genau diese Antwort und schreibt danach `[hauptfaden] wieder frei nach 3400 ms`. Lehnt der Hauptfaden den Auftrag ab oder ist der Kanal geschlossen (App endet), endet der Faden still.
9. `MemoryService::update` schreibt `[speicher] Zusage 87 % (25.9 von 29.7 GB), RAM 13.2 von 13.7 GB, Stufe caution`: bei der ersten Messung, bei jedem Wechsel der Stufe und sonst höchstens einmal je 60 s. Größen in GB mit einer Nachkommastelle (Bytes / 1024³), Stufe als kleingeschriebener Name aus `MemoryLevel`.
10. Beim Start steht `[start] Verwalter <Version>, WebView2 <Version>, PID <n>` (Version aus `app.package_info().version`, WebView2 aus `tauri::webview_version()`, bei Fehler „unbekannt“), bei `RunEvent::Exit` steht `[start] Verwalter beendet`. Eine Panik schreibt `[panik] <Meldung samt Fundstelle>` und ruft danach den vorher gesetzten Hook.
11. Die Oberfläche meldet einen Stillstand: ein Zeitgeber mit 1000 ms Takt in `src/app/useUiStallReport.ts` misst, um wie viel jeder Schlag zu spät kommt. Ab 2000 ms Verspätung, und nur wenn das Dokument beim vorigen und beim aktuellen Schlag sichtbar war (`document.visibilityState === 'visible'`), ruft er `diagnostics_ui_stall`. Der Kern schreibt `[oberflaeche] Anzeige stand 3400 ms (Fenster im Vordergrund: ja)`.
12. Die Oberfläche meldet langsames Laden des Verlaufs: dauert ein Aufruf von `getChatHistory` in `useChatEntries.ts` 1000 ms oder länger, ruft sie `diagnostics_ui_slow('chat-verlauf', <ms>)`. Der Kern schreibt `[oberflaeche] chat-verlauf dauerte 1800 ms`. `what` wird im Kern auf Kleinbuchstaben und Bindestrich geprüft und auf 40 Zeichen begrenzt; passt es nicht, steht dort `unbekannt`.
13. Einstellungen, Kategorie „App“, Abschnitt „Ordner“, nach „Workspaces“: Zeile „Diagnose-Protokoll“ mit dem Pfad `<Benutzerordner>\.verwalter\logs` und demselben Knopf wie bei „Workspaces“, der den Ordner im Explorer zeigt. Text hinter dem ⓘ: „Hier schreibt der Verwalter mit, wenn etwas hakt: lange Wartezeiten auf Datenbank und Sessions, Aussetzer der Anzeige, den Speicherstand je Minute und jeden Neuaufbau der Anzeige. verwalter.log enthält Zeiten, Zahlen und Fundstellen im Code, keine Chat-Verläufe; stderr.log sammelt Fehlermeldungen des Kerns. Je Datei höchstens 5 MB, ältere Zeilen fallen weg.“ Suchwörter: `Log Protokoll Absturz Fehler Diagnose`.
14. Die Inhaltsregel aus dem Kontrakt ist eingehalten: keine der neuen Zeilen enthält Chat-Text, Prompts, Dateiinhalte, Befehlszeilen oder Umgebungswerte.
15. `cargo run --manifest-path src-tauri/Cargo.toml --example diagnostics-probe -- <leerer Ordner im Scratchpad>` druckt je Prüfung eine Zeile `[i/n] <Name>: OK` oder `FEHLT` und endet mit Exit 1, wenn eine fehlt. Prüfungen: (a) Zeile im Format aus AK 2 vorhanden; (b) nach mehr als 5 MiB Zeilen existieren `verwalter.log` und `verwalter.1.log`, nach mehr als 15 MiB zusätzlich `verwalter.2.log` und keine vierte Datei; (c) ein `Database::with`, dessen Arbeit 600 ms schläft, erzeugt eine Zeile `[db]` mit `diagnostics-probe.rs` als Fundstelle; (d) ein `eprintln!` nach `init` steht in `stderr.log`. Die Probe öffnet kein Fenster und legt ihre Datenbank im übergebenen Ordner an.
16. `scripts/check.ps1` endet mit Exit 0.

**Regel, falls 15 (d) scheitert:** die Umleitung der Fehlerausgabe entfällt. Dann den Parameter `redirect_stderr`, die Datei `stderr.log`, die Prüfung (d) und den Satz zu `stderr.log` im ⓘ-Text entfernen, den Kontrakt in der Plan-README anpassen und den Grund in ADR 098 und im Report-Back nennen. Kein zweiter Versuch über einen anderen Weg.

## Zielstruktur

`src-tauri/src/diagnostics/mod.rs` (neu), öffentliche Funktionen wie im Kontrakt, dazu Konstanten `MAX_LOG_BYTES` (5 MiB), `SLOW_WAIT` (250 ms), `SLOW_HOLD` (500 ms), `WATCHDOG_INTERVAL` (2 s), `WATCHDOG_LATE` (1 s). Der Zustand liegt in einem `static` (`OnceLock<Mutex<…>>`) mit geöffneter Datei, Pfad und bisher geschriebenen Bytes; die Datei für die Fehlerausgabe in einem zweiten `static`, damit ihr Handle bis zum Prozessende gültig bleibt. Die Umleitung ruft `SetStdHandle(STD_ERROR_HANDLE, …)` aus `windows_sys::Win32::System::Console`; dafür bekommt `windows-sys` in `src-tauri/Cargo.toml` das Feature `Win32_System_Console`.

`Database::with` nach der Änderung:

```rust
#[track_caller]
pub fn with<R>(
    &self,
    work: impl FnOnce(&mut Connection) -> Result<R, CommandError>,
) -> Result<R, CommandError> {
    let caller = std::panic::Location::caller();
    let asked = Instant::now();
    let (result, waited, held) = {
        let mut connection = self
            .connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let waited = asked.elapsed();
        let result = work(&mut connection);
        (result, waited, asked.elapsed().saturating_sub(waited))
    };
    // Nach der Freigabe: das Protokoll schreibt eine Datei und darf die Datenbank nicht aufhalten.
    diagnostics::slow_lock("db", caller, waited, Some(held));
    result
}
```

`slow_lock` entscheidet selbst über die Schwellen und kehrt darunter sofort zurück.

In `setup` stehen als erste Anweisungen, vor `Database::open`: `diagnostics::init(&data_dir(app.handle())?, !cfg!(debug_assertions))`, `diagnostics::install_panic_hook()`, die Startzeile. `diagnostics::start_watchdog(app.handle().clone())` steht als letzte Anweisung vor `Ok(())`.

## Checkliste

- [ ] `src-tauri/src/diagnostics/mod.rs` anlegen (`init`, `log`, `slow_lock`, `logs_dir`, Rotation, Umleitung der Fehlerausgabe); `pub mod diagnostics;` in `lib.rs`; Feature `Win32_System_Console` in `Cargo.toml`.
- [ ] `install_panic_hook` und `start_watchdog` (AK 8 und 10).
- [ ] `lib.rs`: Aufrufe in `setup` und die Ende-Zeile in `RunEvent::Exit`.
- [ ] `db/mod.rs`: `Database::with` wie in der Zielstruktur.
- [ ] `sessions/registry.rs`: `Session::lock` und `Session::lock_loaded` mit `#[track_caller]` und Messung (AK 7).
- [ ] `memory/mod.rs`: Speicherzeile in `MemoryService::update`; dafür ein Feld in `MemoryService`, das Zeitpunkt und Stufe der letzten Zeile hält.
- [ ] `src-tauri/src/commands/diagnostics.rs` mit `diagnostics_ui_stall` und `diagnostics_ui_slow`; in `commands/mod.rs` und im `invoke_handler` eintragen.
- [ ] `src/lib/diagnostics.ts` (`reportUiStall`, `reportUiSlow`), `src/app/useUiStallReport.ts`, Aufruf in `App.tsx`.
- [ ] `useChatEntries.ts`: beide Aufrufe von `getChatHistory` über eine Hilfsfunktion in derselben Datei, die die Dauer misst und ab 1000 ms meldet.
- [ ] `SettingsOverview.logs_dir` (Rust, gefüllt neben `workspaces_dir`), `pnpm bindings`, Eintrag `diagnosticsLog` in `settingsCatalog.ts` nach `workspaces`, Zweig in `renderRow` nach dem Muster von `'workspaces'`.
- [ ] `src-tauri/examples/diagnostics-probe.rs` schreiben und fahren; Ausgabe in den Report-Back.
- [ ] Im geänderten Code prüfen: keine Zeile verletzt die Inhaltsregel (AK 14).
- [ ] `scripts/check.ps1` grün.
- [ ] Doc: `docs/decisions/098-diagnose-protokoll.md` (Kontext aus der README und der Störungsbeschreibung; verworfene Optionen: nur das Windows-Ereignisprotokoll auswerten, Protokoll in SQLite, Logging-Paket; Entscheidung; Konsequenzen einschließlich Inhaltsregel und der 🟡-Zeile zur Fehlerausgabe).
- [ ] Doc: `docs/code-map.md` (Zeile für `diagnostics`: Kern-Modul, Befehle, `src/lib/diagnostics.ts`, `useUiStallReport.ts`), `docs/glossary.md` („Diagnose-Protokoll“), `docs/probes.md` (Zeile für `diagnostics-probe`).
- [ ] Commit und Push; `scripts/phase-done.ps1 -PlanDir docs/planning/2026-12-22_speichermangel-abfangen -Phase 1`.

## Report-Back
