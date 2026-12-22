# Speichermangel abfangen: Protokoll, Anzeige lädt sich neu, Speicherbremse

Die Anzeige des Verwalters stürzt ab oder friert ein, wenn Windows die Speicherzusage (Arbeitsspeicher plus Auslagerungsdatei) ausgeht. Befund und Messwerte: [docs/knowledge/stoerung-speichermangel.md](../../knowledge/stoerung-speichermangel.md). Datenbank und Prozessorlast sind als Ursache ausgeschlossen. Die App misst die Zusage bereits (ADR 081), reagiert aber nur mit einer kürzeren Ruhefrist. Dieser Plan schließt drei Lücken: (1) der Kern schreibt kein Protokoll, ein Einfrieren lässt sich nachträglich nicht erklären; (2) beendet Windows den Prozess der Anzeige, bleibt das Fenster weiß, bis der Benutzer die App neu startet; (3) der Verwalter startet auch bei fast voller Zusage weiter von selbst Stationen und Folgesessions, deren Bau- und Testläufe den Rest belegen.

## Phasen

| # | Phase | Datei | Rating | Status |
|---|---|---|---|---|
| 1 | Diagnose-Protokoll | [phase-1-protokoll.md](phase-1-protokoll.md) | standard | complete |
| 2 | Anzeige lädt sich selbst neu | [phase-2-anzeige.md](phase-2-anzeige.md) | heikel | complete |
| 3 | Speicherbremse und Obergrenze laufender Stationen | [phase-3-bremse.md](phase-3-bremse.md) | heikel | complete |

Reihenfolge: 1 vor 2 und 3 (beide schreiben ins Protokoll). 2 und 3 hängen nicht voneinander ab, laufen aber nacheinander, weil beide `src-tauri/src/lib.rs` und die Doku-Dateien ändern.

## Für jede Phase

- 🔴 **Die App nicht starten**, weder `pnpm tauri dev` noch die gebaute exe. Sie arbeitet auf dem echten Datenordner `%USERPROFILE%\.verwalter`; eine zweite Instanz setzt beim Start laufende Sessions des Benutzers zurück und teilt sich mit der laufenden App den Prozess der Anzeige. Geprüft wird über die Prüfkette (`scripts/check.ps1`), über Proben gegen einen Ordner im Scratchpad und durch Lesen des Codes gegen die Abnahmekriterien. Was sich nur im laufenden Betrieb zeigt, steht im Report-Back der Phase als „Laufzeit ungeprüft“.
- Keine neuen automatisierten Tests (Profil des Projekts). Bestehende Tests, etwa `src-tauri/src/implementation/tests.rs`, müssen weiter übersetzen: neue Felder und Parameter dort nachziehen.
- Kein Attribut `#[cfg(debug_assertions)]` in neuem Code. Was nur im Debug-Bau wirken soll, fragt zur Laufzeit `cfg!(debug_assertions)` ab; so übersetzt jeder Zweig in beiden Profilen, und die Prüfkette (nur Debug-Profil) deckt den Release-Bau mit ab.
- Code, der nur unter Windows übersetzt (`windows_sys`, `windows`, `webview2_com`), steht hinter `#[cfg(windows)]` und hat für andere Systeme einen wirkungslosen Ersatz mit derselben Signatur. Muster: `src-tauri/src/processes/mod.rs` (`suppress_error_dialogs`).
- Nach Änderungen an Typen, die die Tauri-Grenze überqueren: `pnpm bindings`.
- Commits direkt auf `main`, gepusht; Code-Map, Glossar und betroffene Konventionen im selben Commit.

## Kontrakt

Namen und Signaturen sind verbindlich; Phase 2 und 3 bauen auf Phase 1.

**Protokoll (Phase 1), Modul `src-tauri/src/diagnostics/`:**

```rust
/// Öffnet `<data_dir>/logs/verwalter.log`; mit `redirect_stderr` landet die Fehlerausgabe in `logs/stderr.log`.
pub fn init(data_dir: &Path, redirect_stderr: bool);
/// Eine Zeile; tut nichts vor `init`. Gerät nie in Panik, meldet keinen Fehler.
pub fn log(area: &str, text: &str);
/// Zeile für eine langsame Sperre, nur wenn eine Schwelle erreicht ist. `held = None`: nur Wartezeit.
pub fn slow_lock(area: &str, caller: &std::panic::Location<'_>, waited: Duration, held: Option<Duration>);
pub fn logs_dir(data_dir: &Path) -> PathBuf;
pub fn install_panic_hook();
pub fn start_watchdog(app: AppHandle);
```

Bereiche (`area`), genau diese: `start`, `db`, `session`, `hauptfaden`, `speicher`, `oberflaeche`, `anzeige`, `bremse`, `panik`. Zeilenformat: `JJJJ-MM-TT HH:MM:SS.mmm [bereich] Text`, Ortszeit.

Inhaltsregel für `verwalter.log`: Zeiten, Zahlen, Zustände, Kennungen (Session-ID, Stations-ID) und Fundstellen im Code. Nie Chat-Text, Prompts, Dateiinhalte, Befehlszeilen von Agenten oder Werte von Umgebungsvariablen.

Befehle der Oberfläche: `diagnostics_ui_stall(millis: u32, focused: bool)`, `diagnostics_ui_slow(what: String, millis: u32)`.

**Neuladen der Anzeige (Phase 2), Modul `src-tauri/src/recovery/`:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RecoveryKind { Renderer, Browser }

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryNotice {
    /// Zeitpunkt des Ausfalls, Millisekunden seit Epoche.
    pub at: f64,
    pub kind: RecoveryKind,
    /// Speicherzusage in Prozent beim Ausfall; `None` ohne Messung.
    pub percent: Option<u8>,
    /// Die Session, die die Oberfläche beim Ausfall zeigte.
    pub session_id: Option<String>,
}
```

Befehl `recovery_take_notice() -> Option<RecoveryNotice>`: liefert den Hinweis genau einmal.

**Speicherbremse (Phase 3):**

```rust
// settings/model.rs
pub enum AutoStartBrake { Off, Caution, Critical }          // serde camelCase: off, caution, critical
// Settings: auto_start_brake: AutoStartBrake (Vorgabe Caution), max_running_stations: u32 (Vorgabe 0 = unbegrenzt, erlaubt 0–8)
// SettingsChange::AutoStartBrake { value: AutoStartBrake }, SettingsChange::MaxRunningStations { value: u32 }

// memory/brake.rs
/// `Some(Prozent)`, solange die Bremse automatische Starts hält. `already_held`: der Aufrufer wartet schon; dann gilt die um 2 Punkte tiefere Schwelle.
pub fn holds(app: &AppHandle, already_held: bool) -> Option<u8>;

// implementation/model.rs, StationState: zwei neue Zustände ohne Session
WaitsForMemory, WaitsForSlot

// sessions/model.rs, AutoHandoff: neuer Stand
Held { model: Option<ModelId> }

// SessionSummary.limit_resume_held: bool, StationView.resume_held: bool
```

Schwellen der Bremse: `Caution` = `memory::CAUTION_PERCENT` (85), `Critical` = `memory::CRITICAL_PERCENT` (92).

## Finale Abnahmekriterien

- Unter `%USERPROFILE%\.verwalter\logs` liegt `verwalter.log`. Darin stehen: der Start mit Version, der Speicherstand mindestens einmal je Minute, jede Wartezeit ab 250 ms auf die Datenbank oder eine Session mit Fundstelle des Aufrufers, jeder Stillstand des Hauptfadens ab 1 s, jeder Stillstand der Anzeige ab 2 s, jeder ausgefallene Prozess der Anzeige und jeder gehaltene oder freigegebene Start der Speicherbremse. Die Datei enthält keine Chat-Inhalte.
- Beendet Windows den Renderer der Anzeige, lädt die App die Oberfläche ohne Zutun neu, wählt die zuletzt gezeigte Session wieder aus und zeigt eine Leiste, die den Vorfall mit Uhrzeit und Speicherstand nennt. Laufende Sessions und Agenten sind davon nicht berührt.
- Endet der Browser-Prozess der Anzeige, baut die App ihr Fenster neu auf, ohne sich zu beenden.
- Drei Ausfälle in 120 s lösen kein viertes Neuladen aus, sondern ein natives Fenster mit „Erneut laden“ und „App beenden“.
- Mit der Einstellung „Automatische Starts bei knappem Speicher“ (Vorgabe „Ab 85 %“) startet ab der Schwelle nichts mehr von selbst: keine Station nach dem Countdown, keine Folgesession über „Automatisch weiter“, kein Weiter nach dem Kontingent-Limit. Jeder gehaltene Start nennt seinen Grund an Ort und Stelle und läuft von selbst an, sobald die Zusage zwei Punkte unter der Schwelle liegt. Von Hand starten geht immer.
- Mit der Einstellung „Gleichzeitig laufende Stationen“ (Vorgabe unbegrenzt) laufen über alle Umsetzungen höchstens so viele Stationen zugleich; eine weitere wartet sichtbar und startet von selbst.
- Beide Einstellungen haben an ihrer Zeile eine Erklärung hinter dem ⓘ.
- ADR 098, 099 und 100, Code-Map, Glossar, `docs/probes.md`, `AGENTS.md` und `docs/knowledge/stoerung-speichermangel.md` sind nachgezogen; der Plan ist archiviert und mit einem Versions-Tag abgeschlossen.

## Von mir gesetzt

- **Protokoll als Datei, nicht in SQLite:** die Datenbank-Sperre ist selbst Messgegenstand; ein Protokoll, das auf sie wartet, verfälscht die Messung und schweigt genau dann, wenn sie hängt.
- **Kein Logging-Paket:** fünf Quellen und eine Datei rechtfertigen keine neue Abhängigkeit; `chrono` liegt schon im Projekt.
- **Schwellen des Protokolls:** Warten auf eine Sperre ab 250 ms, Halten der Datenbank ab 500 ms, Hauptfaden ab 1 s, Anzeige ab 2 s, Verlauf laden ab 1 s. Darunter entsteht keine Zeile.
- **Größe:** 5 MiB je Datei, drei Dateien. Bei einer Speicherzeile je Minute reicht das für mehrere Wochen.
- **Die Fehlerausgabe wird nur im Release umgeleitet:** im Entwicklungslauf soll sie im Terminal bleiben.
- **Kein eigener Bildschirm fürs Protokoll:** eine Zeile in den Einstellungen öffnet den Ordner im Explorer.
- **„Reagiert nicht“ löst kein Neuladen aus:** unter Speicherdruck erholt sich die Anzeige oft selbst, und ein Neuladen verwirft nicht gesendeten Text. Der Vorfall steht nur im Protokoll.
- **Nach dem Neuladen kommt die Session zurück, nicht die Ansicht:** Reiter, aufgeklappte Vorhaben und Scrollstand beginnen neu.
- **Text in der Eingabeleiste geht beim Neuladen verloren;** die Leiste sagt das. Entwürfe zu sichern ist nicht Teil dieses Plans.
- **Schleifenschutz:** drei Ausfälle in 120 s.
- **Bremse mit Abstand beim Lösen:** gehalten wird ab der Schwelle, gelöst erst zwei Punkte darunter; sonst pendelt ein Start an der Grenze.
- **Takt der Bremse:** ein gehaltener Start fragt alle 15 s nach; aus einem Halt wegen Speicher wird höchstens ein Start je 30 s freigegeben, damit die Messung den vorigen Start schon sieht.
- **Obergrenze zählt nur arbeitende Stationen:** „startet“, „läuft“, „wartet auf Skript“. Stationen, die fragen, auf den Benutzer oder aufs Kontingent warten, belegen keinen Platz.
- **Ein gehaltener Start überlebt keinen App-Neustart:** wie beim Countdown steht die Station danach auf „bereit“.
- **Einzelne Sessions, die der Benutzer selbst startet oder anschreibt, bremst nichts.**

## Wackelstellen

1. **Neuaufbau des Fensters nach dem Ende des Browser-Prozesses** (Phase 2): `destroy`, Abfangen von `ExitRequested`, Neuaufbau aus der Konfiguration. Die Bausteine existieren in Tauri 2.12.0 (belegt an der Quelle: `WebviewWindow::destroy`, `WebviewWindowBuilder::from_config`, `ExitRequestApi::prevent_exit`), ihr Zusammenspiel bei totem Browser-Prozess ist nicht belegt. Check: im Entwicklungslauf `VERWALTER_RECOVERY_TEST=browser` setzen; das Fenster muss binnen 10 s wiederkommen, `verwalter.log` nennt `[anzeige] Fenster neu aufgebaut`.
2. **Umleitung der Fehlerausgabe** (Phase 1): angenommen ist, dass Rust die Fehlerausgabe bei jedem Schreiben neu über `GetStdHandle` holt. Check: `diagnostics-probe` schreibt nach `init` eine Zeile mit `eprintln!` und liest sie aus `stderr.log`. Schlägt er fehl, entfällt die Umleitung (Regel in Phase 1).
3. **Trefferquote der Schwelle 85 %** (Phase 3): am 2026-12-22 lag die Zusage im normalen Betrieb bei 85–90 %; die Bremse kann auf diesem Rechner oft halten. Check: nach einigen Tagen die Zeilen `[bremse]` in `verwalter.log` zählen; die Einstellung lässt sich auf „Ab 92 %“ oder „Aus“ stellen.

## ADR-Nummern

Dieser Plan belegt 098 (Diagnose-Protokoll, Phase 1), 099 (Neuladen der Anzeige, Phase 2) und 100 (Speicherbremse und Obergrenze, Phase 3).

## Summary

Alle drei Phasen complete, Release `v1.1.0`. Der Kern schreibt `verwalter.log` (Wartezeiten, Stillstände, Speicherstand, Ausfälle der Anzeige, Halte der Bremse; ADR 098). Fällt ein Prozess der Anzeige aus, lädt die Oberfläche neu oder das Fenster baut sich neu auf, mit Hinweisleiste und Schleifenschutz (ADR 099). Bei knapper Speicherzusage warten automatische Starts (Station nach dem Countdown, Folgesession, Weiter nach dem Limit), dazu eine Obergrenze laufender Stationen (ADR 100). Finale Abnahmekriterien am Code abgeglichen, Prüfkette in jeder Phase Exit 0. 🟡 Nichts davon in der laufenden App gelaufen.

## Files touched

- Kern: `src-tauri/src/diagnostics/`, `src-tauri/src/recovery/`, `src-tauri/src/memory/brake.rs`, `src-tauri/src/implementation/brake.rs`, dazu `implementation/`, `sessions/`, `limit_resume/`, `settings/`, `db/mod.rs`, `lib.rs`, `commands/`.
- Oberfläche: `src/features/recovery/`, `src/features/implementation/`, `src/features/chat/` (`HandoffBar`, `LimitResumeHint`), `src/features/settings/` (`AutoStartBrakeSegment`, zwei Zeilen), `src/lib/bindings/`.
- Doku: ADR 098, 099, 100, Code-Map, Glossar, `docs/probes.md`, `AGENTS.md`, `docs/knowledge/stoerung-speichermangel.md`.

## Commits

- `e08c79b5` feat(diagnostics): Diagnose-Protokoll
- `2bc6a8dd` feat(recovery): Anzeige lädt sich selbst neu
- `9756872b` feat(implementation): Speicherbremse hält automatische Starts

## Deviations from plan

Kleine Abweichungen je Phase stehen in deren Report-Back; keine berührt den Kontrakt. Phase 3: `build_view` nimmt die Halte als fünften Parameter.

## Follow-ups

- Wackelstelle 1 (Neuaufbau des Fensters): mit `VERWALTER_RECOVERY_TEST=browser` im Entwicklungslauf prüfen, nur mit Freigabe.
- Wackelstelle 3 (Schwelle 85 %): nach einigen Tagen die Zeilen `[bremse]` in `verwalter.log` zählen; hält sie zu oft, Vorgabe auf „Ab 92 %“ prüfen.
- Ob das Einfrieren der Anzeige wirklich am Speicher liegt, belegt erst `verwalter.log` aus dem Betrieb (Abschnitt „Offen“ der Störungsbeschreibung).
