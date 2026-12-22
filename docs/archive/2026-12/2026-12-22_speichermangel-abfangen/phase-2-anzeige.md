# Phase 2 — Anzeige lädt sich selbst neu

Beendet Windows einen Prozess der Anzeige (WebView2), merkt der Kern das, lädt die Oberfläche neu oder baut das Fenster neu auf und sagt dem Benutzer danach, was passiert ist. Heute reagiert niemand: weder der Kern noch die Fensterbibliothek `wry` 0.57.0 hören auf das Ereignis `ProcessFailed` (belegt: kein Treffer in `wry-0.57.0/src` und in `src-tauri/src`).

## Kontext

- Plan-README: „Für jede Phase“ (🔴 App nicht starten) und „Kontrakt“ (`RecoveryKind`, `RecoveryNotice`, `recovery_take_notice`, `diagnostics::log`).
- `docs/knowledge/stoerung-speichermangel.md`: Ausnahmecode `0xe0000008` der Anzeige bei erschöpfter Speicherzusage.
- `src-tauri/src/lib.rs`: `setup` (Z. 117–185; das Fenster `main` aus `tauri.conf.json` existiert dort schon, siehe `skins::icon::apply_with`), `invoke_handler`, `.run(…)` (Z. 393–403).
- `src-tauri/src/design/render.rs`: Muster für den Zugriff auf WebView2 (`window.with_webview(move |webview| …)`, `webview.controller().CoreWebView2()?`, Handler aus `webview2_com`, `SAFETY`-Kommentar, Ergebnis über einen Kanal; Z. 183–211) und für die Trennung nach Plattform.
- `src-tauri/src/skins/icon.rs`: `MAIN_WINDOW_LABEL` (Z. 16, Wert `main`), `apply_with` (setzt das Fenstersymbol; nach einem Neuaufbau erneut nötig).
- `src-tauri/capabilities/default.json`: die Rechte der Oberfläche hängen am Fensternamen `main`; ein neu gebautes Fenster muss genauso heißen.
- `src-tauri/src/sessions/registry.rs`: Feld `viewed` (Z. 151–153) und `set_viewed` (Z. 1748).
- `src-tauri/src/memory/mod.rs`: `MemoryService::load` (Z. 86).
- `src-tauri/src/retention/mod.rs`: `NOW_OFFSET_VARIABLE` (Z. 30) als Muster für eine Umgebungsvariable, die nur im Debug-Bau wirkt.
- Quellen der Bibliotheken unter `%USERPROFILE%\.cargo\registry\src\index.crates.io-*\`: `webview2-com-0.39.1/src/callback.rs` (Z. 252: `ProcessFailedEventHandler`), `webview2-com-sys-0.39.1/src/bindings.rs` (`add_ProcessFailed` Z. 1299, `COREWEBVIEW2_PROCESS_FAILED_KIND_*` ab Z. 703, `ProcessFailedKind` Z. 30853, `Reason` Z. 30928, `ExitCode` Z. 30940), `tauri-2.12.0/src/webview/webview_window.rs` (`from_config` Z. 150, `destroy` Z. 2354, `navigate` Z. 2516, `reload` Z. 2521), `tauri-2.12.0/src/app.rs` (`prevent_exit` Z. 90, `RunEvent::ExitRequested` Z. 225), `tauri-plugin-dialog-2.8.0/src/lib.rs` (`buttons` Z. 321, `blocking_show` Z. 372; `MessageDialogButtons::OkCancelCustom`). Signaturen dort nachlesen, nicht aus dem Gedächtnis schreiben.
- `src/app/App.tsx`: Hook-Aufrufe (Z. 505), Einbauort der Leisten (Z. 969–973), `openMemoryPopover`.
- `src/features/memory/MemoryAlertBar.tsx` und `.css`: Vorlage für Aufbau, Klassen und Knöpfe der neuen Leiste.
- `src/stores/sessions.ts`: `selectSession` (Z. 121); `src/stores/memory.ts`: Muster eines kleinen Stores.
- `docs/conventions/rust.md`, `react.md`, `typescript.md`, `tailwind.md`, `linting.md`; `docs/code-map.md`; `docs/glossary.md`.
- Vault, jeweils nur der Abschnitt „Fehlerklassen“:
  - `systeme/windows.md`: bei erschöpfter Speicherzusage scheitern neue Fäden und Prozesse → Faden, Kanal und Zustand der Wiederherstellung entstehen beim Start der App, nicht im Fehlerfall.
  - `frameworks/react.md`: `setState` direkt im Effect-Körper bricht die Lint-Prüfung → der Hinweis wird im Callback des asynchronen Aufrufs gesetzt.
  - `sprachen/rust.md`: kein `#[cfg(debug_assertions)]`-Attribut → der Test-Auslöser fragt `cfg!(debug_assertions)` zur Laufzeit ab.

## Abnahmekriterien

1. `recovery::watch(app)` läuft am Ende von `setup`. Es startet genau einen Faden `ui-recovery`, der auf einem Kanal wartet, und hängt am Fenster `main` einen Handler für `ProcessFailed` ein. Faden, Kanal und der Zustand `RecoveryState` (über `app.manage`) entstehen dabei; im Fehlerfall wird kein neuer Faden gestartet.
2. Der Handler liest nur die Daten des Ereignisses, schreibt `[anzeige] Prozess ausgefallen: <Art>, Grund <Zahl>, Exit-Code 0x<hex>` (Grund und Exit-Code nur, wenn sich die Ereignisdaten auf `ICoreWebView2ProcessFailedEventArgs2` umwandeln lassen) und meldet zwei Arten an den Faden: `RENDER_PROCESS_EXITED` als `Renderer`, `BROWSER_PROCESS_EXITED` als `Browser`. Alle anderen Arten, auch `RENDER_PROCESS_UNRESPONSIVE` und `FRAME_RENDER_PROCESS_EXITED`, stehen nur im Protokoll. Der Handler ruft keine weitere Methode der WebView2.
3. Der Faden wartet nach einer Meldung 1 s und nimmt alle Meldungen, die bis dahin eingetroffen sind, als einen Ausfall; ist eine davon `Browser`, gilt `Browser`.
4. Vor jeder Wiederherstellung hält der Faden den Hinweis fest: `at` = jetzt, `kind`, `percent` aus `MemoryService::load()` (ohne Messung `None`), `session_id` aus dem neuen Lesezugriff `SessionRegistry::viewed()`. Ein älterer, nicht abgeholter Hinweis wird ersetzt.
5. `Renderer`: der Faden lädt die Oberfläche neu, über `WebviewWindow::navigate` mit der gemerkten Startadresse, ohne gemerkte Adresse über `WebviewWindow::reload`. Danach steht `[anzeige] neu geladen` im Protokoll. Fehlt das Fenster oder meldet der Aufruf einen Fehler, folgt der Weg für `Browser`.
6. Die Startadresse merkt sich `recovery_take_notice` bei seinem ersten Aufruf aus `WebviewWindow::url()` des aufrufenden Fensters; zu diesem Zeitpunkt zeigt das Fenster sicher die Oberfläche.
7. `Browser`: der Faden merkt sich Lage, Größe und „maximiert“ des Fensters `main`, zerstört es (`destroy`), wartet bis zu 5 s in Schritten von 100 ms, bis `get_webview_window("main")` nichts mehr liefert, baut es mit `WebviewWindowBuilder::from_config` aus dem ersten Eintrag von `app.config().app.windows` neu, stellt Lage und Größe bzw. „maximiert“ wieder her, ruft `skins::icon::apply_with` und hängt den Handler aus AK 1 an das neue Fenster. Danach steht `[anzeige] Fenster neu aufgebaut` im Protokoll.
8. Während des Neuaufbaus, höchstens 10 s, steht in `RecoveryState` ein Merker. Die `.run`-Closure in `lib.rs` ruft bei `RunEvent::ExitRequested` ohne Exit-Code genau dann `api.prevent_exit()`, wenn der Merker steht. Außerhalb davon endet die App wie bisher, wenn der Benutzer das Fenster schließt.
9. Schleifenschutz: der Faden führt die Zeitpunkte seiner Wiederherstellungen der letzten 120 s. Beim dritten Ausfall in diesem Fenster stellt er nicht wieder her, sondern zeigt ein natives Fenster (kein WebView) mit dem Titel „Agenten Verwalter 2000“ und dem Text „Die Anzeige wurde dreimal kurz hintereinander beendet, meist weil Windows der Speicher ausgeht. Sessions und Agenten laufen weiter. Beende Programme, die viel Speicher brauchen, und lade dann neu. ‚App beenden‘ stoppt die laufenden Agenten; die Sessions bleiben erhalten.“, Knöpfe „Erneut laden“ und „App beenden“. „Erneut laden“ leert die Liste und stellt wieder her; „App beenden“ ruft `app.exit(0)`. Dasselbe Fenster erscheint, wenn der Neuaufbau aus AK 7 scheitert; dann beginnt der Text mit „Die Anzeige ließ sich nicht neu aufbauen: <Fehler>.“
10. `recovery_take_notice` liefert den Hinweis genau einmal und danach `None`.
11. Die Oberfläche ruft `recovery_take_notice` einmal beim Start. Liefert es einen Hinweis, legt sie ihn in den Store `src/stores/recovery.ts` und wählt mit `selectSession` die Session aus `sessionId`, sofern eine genannt ist. Gibt es die Session nicht mehr, greift der bisherige Rückfall auf die erste Session.
12. Solange ein Hinweis im Store liegt, zeigt die Session-Ansicht direkt über `MemoryAlertBar` die Leiste `RecoveryBar`: fett „Anzeige neu geladen.“, dann „Windows hat sie um <HH:MM> beendet“, bei `percent` ab 85 gefolgt von „, der Speicher war zu <n> % belegt“, dann „. Sessions und Agenten liefen weiter; nicht gesendeter Text in der Eingabeleiste ist verloren.“ Knöpfe: „Details“ (öffnet das Speicher-Fenster; nur wenn die Einstellung „Speicheranzeige“ an ist) und „Ausblenden“ (leert den Store). Die Leiste benutzt Aufbau und Klassenmuster von `MemoryAlertBar` mit eigenem Block `recovery-bar` und dem Symbol der mittleren Warnstufe aus `SeverityIcon`.
13. Test-Auslöser: steht im Debug-Bau die Umgebungsvariable `VERWALTER_RECOVERY_TEST` auf `renderer` oder `browser`, lenkt ein Faden 20 s nach `watch` das Fenster `main` über `ICoreWebView2::Navigate` auf `edge://kill` bzw. `edge://inducebrowsercrashforrealz`; das sind die Adressen, mit denen WebView2 einen Ausfall des Renderers bzw. des Browser-Prozesses auslöst. Im Release-Bau und ohne die Variable geschieht nichts.
14. Auf anderen Systemen als Windows tut `watch` nichts, und `recovery_take_notice` liefert `None`.
15. `scripts/check.ps1` endet mit Exit 0.

## Zielstruktur

- `src-tauri/src/recovery/mod.rs`: `RecoveryKind`, `RecoveryNotice`, `RecoveryState` (Hinweis, Zeitpunkte der letzten Wiederherstellungen, Merker „Neuaufbau läuft“, Startadresse, Sender des Kanals), `watch`, `take_notice`, `is_rebuilding`, der Faden `ui-recovery` mit beiden Wegen und dem nativen Fenster.
- `src-tauri/src/recovery/webview.rs` hinter `#[cfg(windows)]`: `attach(window, sender)` hängt den Handler ein; `navigate_raw(window, adresse)` für den Test-Auslöser. Für andere Systeme ein wirkungsloser Ersatz in `mod.rs`.
- `src-tauri/src/commands/recovery.rs`: `recovery_take_notice(window: tauri::WebviewWindow, state: tauri::State<'_, RecoveryState>)`.
- `src-tauri/src/sessions/registry.rs`: `pub fn viewed(&self) -> Option<String>` nimmt nur die Sperre `viewed`, kopiert den Wert und gibt sie sofort frei; der Kommentar am Feld nennt den zweiten Zugriff.
- `src/lib/recovery.ts` (`takeRecoveryNotice`), `src/stores/recovery.ts` (`notice`, `setNotice`, `dismiss`), `src/features/recovery/useRecoveryNotice.ts`, `src/features/recovery/RecoveryBar.tsx` und `.css`.

Der Faden `ui-recovery` ruft Fenster-Funktionen von Tauri nie aus dem Handler heraus und nie auf dem Hauptfaden blockierend auf; das native Fenster (`blocking_show`) läuft im Faden `ui-recovery`.

## Checkliste

- [x] Signaturen von `ProcessFailedEventHandler`, `add_ProcessFailed`, den Arten und den Ereignisdaten in den Bibliotheksquellen nachlesen (Pfade im Kontext).
- [x] `src-tauri/src/recovery/` anlegen (`mod.rs`, `webview.rs`); `pub mod recovery;` in `lib.rs`.
- [x] `SessionRegistry::viewed()`.
- [x] `lib.rs`: `app.manage(recovery::RecoveryState::default())` und `recovery::watch(app.handle())` am Ende von `setup` (vor `diagnostics::start_watchdog`), Zweig für `RunEvent::ExitRequested` in der `.run`-Closure (AK 8).
- [x] `commands/recovery.rs`, Eintrag in `commands/mod.rs` und im `invoke_handler`; `pnpm bindings`.
- [x] Test-Auslöser `VERWALTER_RECOVERY_TEST` (AK 13).
- [x] Oberfläche: `src/lib/recovery.ts`, Store, Hook, `RecoveryBar`; Aufruf des Hooks und Einbau der Leiste in `App.tsx`.
- [x] Den Code Zeile für Zeile gegen AK 1–14 lesen; Abweichungen beheben. Im Report-Back steht „Laufzeit ungeprüft“ und welche AK nur im Betrieb belegbar sind.
- [x] `scripts/check.ps1` grün.
- [x] Doc: `docs/decisions/099-anzeige-neu-laden.md` (Kontext; verworfene Optionen: App als Ganzes neu starten, weil das laufende Agenten beendet; nur einen Hinweis zeigen und den Benutzer neu starten lassen; bei „reagiert nicht“ neu laden; Entscheidung; Konsequenzen samt der 🟡-Zeile zum Neuaufbau des Fensters und dem Check über `VERWALTER_RECOVERY_TEST`).
- [x] Doc: `docs/code-map.md` (Zeile für `recovery`), `docs/glossary.md` („Neuaufbau der Anzeige“), `AGENTS.md` (Zeile für `VERWALTER_RECOVERY_TEST` in der Befehlstabelle, nach dem Muster von `VERWALTER_APP_VERSION`: nur `pnpm tauri dev`, Werte, Wirkung, Hinweis auf den echten Datenordner).
- [x] Commit und Push; `scripts/phase-done.ps1 -PlanDir docs/planning/2026-12-22_speichermangel-abfangen -Phase 2`.

## Report-Back

- Umgesetzt wie geplant: `recovery/` (Zustand, Faden `ui-recovery`, Neuladen, Neuaufbau, Schleifenschutz, natives Fenster, Test-Auslöser), `recovery/webview.rs` (Handler, rohes `Navigate`), Befehl `recovery_take_notice` (synchron, `window.url()` läuft auf dem Hauptfaden direkt), `SessionRegistry::viewed`, `.run`-Zweig für `ExitRequested`, Oberfläche mit Store, Hook und `RecoveryBar`. `MAIN_WINDOW_LABEL` in `skins/icon.rs` ist jetzt öffentlich.
- Kleine Abweichungen: die Zeitpunkte der Wiederherstellungen liegen in `RecoveryState`; der Text bei gescheitertem Neuaufbau beginnt mit „Die Anzeige ließ sich nicht neu aufbauen: <Fehler>.“ und setzt mit den Ratschlägen fort, ohne den Satz „dreimal kurz hintereinander“. Die Leiste nutzt die Farben `--color-status-waiting*` (Gelb), weil es kein eigenes Token für die mittlere Warnstufe gibt.
- Prüfkette (`scripts/check.ps1`) Exit 0, Code Zeile für Zeile gegen AK 1–14 gelesen.
- **Laufzeit ungeprüft:** AK 2 (Ereignisdaten, Grund und Exit-Code), 5 (Neuladen nach `edge://kill`), 7 und 8 (Neuaufbau ohne Beenden der App), 9 (natives Fenster; ob Schließen über das X als „App beenden“ zählt, hängt von `blocking_show` ab: es liefert `true` nur für „Erneut laden“), 11–12 (Leiste und Wiederauswahl) und 13 (Test-Auslöser). Prüfweg: `VERWALTER_RECOVERY_TEST=renderer` bzw. `browser` mit `pnpm tauri dev`, nur mit Freigabe des Benutzers.
