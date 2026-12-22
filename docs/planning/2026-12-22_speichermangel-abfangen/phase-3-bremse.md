# Phase 3 — Speicherbremse und Obergrenze laufender Stationen

Ist die Speicherzusage fast voll, startet der Verwalter nichts mehr von selbst; ein gehaltener Start nennt seinen Grund und läuft an, sobald wieder Platz ist. Dazu kommt eine einstellbare Obergrenze gleichzeitig laufender Stationen. Betroffen sind die drei automatischen Starts: die nächste Station einer Umsetzung, die Folgesession über „Automatisch weiter“ und das Weiter nach dem Kontingent-Limit. Starts von Hand bleiben frei. Diese Phase schließt den Plan ab (Archiv, Release).

## Kontext

- Plan-README: „Für jede Phase“ (🔴 App nicht starten), „Kontrakt“ (Typen und Namen der Bremse, `diagnostics::log`), „Von mir gesetzt“ (Abstand beim Lösen, Takt, was die Obergrenze zählt).
- `docs/decisions/081-speicheranzeige-und-waisenschutz.md` (Speichermessung), `docs/decisions/097-git-starts-unter-speichermangel.md`; ADR 048 (Umsetzung, Countdown), ADR 040 („Automatisch weiter“), ADR 063 (Weiter nach dem Kontingent-Limit).
- `src-tauri/src/memory/mod.rs`: `CAUTION_PERCENT`, `CRITICAL_PERCENT`, `MemoryService::load` (Z. 86); `memory/model.rs`: `MemorySnapshot.percent`.
- Einstellungen, Muster für eine Auswahl und eine Zahl: `src-tauri/src/settings/model.rs` (`NotePlacement` Z. 24–29, `Settings` ab Z. 75, `SettingsChange` ab Z. 162), `src-tauri/src/settings/mod.rs` (Schlüssel Z. 28–57, `DEFAULT_SETTINGS` Z. 120, `load` Z. 159 mit `stored_or` für Enums und `parse` + Bereichsprüfung für `archive_purge_days` Z. 224–228, Bereichsprüfung in `update` Z. 341–347, Schreibzweige ab Z. 359). `src-tauri/examples/gen-bindings.rs`: neue Typen eintragen, falls Typen dort einzeln stehen.
- `src-tauri/src/sessions/registry/implementation.rs`: `implementation_views` (Z. 56), `implementation_view` (Z. 74), `begin_countdown` bis `release_start` (Z. 518–541), `auto_continue_at_limit` (Z. 544, Muster für das Lesen einer Einstellung), `lock_countdowns` (Z. 579), `view_of` (Z. 686–708), `live_of` (Z. 720–753).
- `src-tauri/src/implementation/mod.rs`: `Countdowns` (Z. 60–104), `SessionLive` (um Z. 527), `station_view` (um Z. 668), `state_of` (Z. 681), `is_active` (Z. 694), `settle_waiting` (Z. 708–734) und ihr Aufruf (Z. 562); `build_view`. `src-tauri/src/implementation/tests.rs` (baut `SessionLive` und ruft `build_view`).
- `src-tauri/src/implementation/model.rs`: `StationState` (Z. 38–53), `urgency_rank` (Z. 57), `StationView.resumes_at` (Z. 157).
- `src-tauri/src/implementation/start.rs`: `schedule_ready` (Z. 186), `schedule_station` (Z. 215), `fire` (Z. 243–268), `start_now` (Z. 272), `start_claimed` (Z. 288 ff.).
- `src-tauri/src/commands/implementation.rs`: `implementation_set_auto_start` (Z. 58), `implementation_cancel_countdown` (Z. 146).
- `src-tauri/src/sessions/auto_handoff.rs` (ganz, 112 Zeilen); `src-tauri/src/sessions/model.rs`: `AutoHandoff` (Z. 124–135), `SessionSummary.limit_resume_at` (Z. 74).
- `src-tauri/src/sessions/registry.rs`: `SessionState` (`auto_handoff_token` Z. 298, `limit_resume_at` Z. 300, Anfangswerte Z. 2710–2711), `schedule_auto_handoff` (Z. 966), `take_auto_handoff` (Z. 1030), `halt_auto_handoff` (Z. 1056), `set_limit_resume_at` (Z. 1101), `cancel_auto_handoff` (Z. 1119), `drop_auto_handoff` und `set_auto_handoff` (Z. 3308–3322; beide erhöhen die Marke), Aufbau der `SessionSummary` (Z. 4625).
- `src-tauri/src/limit_resume/mod.rs`: `POLL` (Z. 25, 30 s), `consider` (Z. 126), `cancel` (Z. 161), `wait_and_resume` (Z. 171–191).
- Oberfläche: `src/features/implementation/stationState.ts` (Tabellen `LABEL`, `ICON`, `TONE`, `URGENCY_RANK`, `AWAITING_START` Z. 168), `implementationTexts.ts` (`stateText` Z. 236, `stationMeta` Z. 265, `phaseMeta` Z. 291, `limitText` Z. 322), `StationCard.tsx` (`renderStartButtons` Z. 189–220), `implementationOrder.ts` (`LIVE_STATES` Z. 24), `consumptionText.ts` (`OPEN_STATES` Z. 31), `src/features/report/reportDigest.ts` (`ACCEPTANCE_WAITING` Z. 16), `src/features/chat/HandoffBar.tsx` (ganz), `src/features/chat/LimitResumeHint.tsx`, `src/features/settings/settingsCatalog.ts` (Einträge `autoContinueAtLimit` Z. 113, `idleRetire` Z. 260), `SettingsView.tsx` (Zweige `'terminalPlacement'` Z. 307, `'archivePurgeDays'` Z. 521), `src/features/settings/TerminalPlacementSegment.tsx` (Muster für eine Auswahl aus festen Werten).
- `docs/conventions/rust.md`, `typescript.md`, `react.md`, `tailwind.md`, `linting.md`, `releases.md`; `docs/code-map.md`; `docs/glossary.md`.
- Vault, jeweils nur der Abschnitt „Fehlerklassen“: `sprachen/rust.md` (kein `#[cfg(debug_assertions)]`-Attribut; vor dem Tag deckt die Regel aus der README den Release-Bau ab), `frameworks/react.md` (kein `setState` direkt im Effect-Körper), `systeme/windows.md` (erschöpfte Speicherzusage lässt Prozessstarts scheitern: genau das verhindert die Bremse).

## Was die berührten Stellen heute tun

- `fire` (start.rs) läuft nach dem Countdown im Faden des Zeitgebers. Die Marke aus `take_countdown` entscheidet, ob der Countdown noch gilt; danach startet `start_now`, wenn „Automatisch weiter“ der Umsetzung an ist. `start_now` ist der einzige Startpunkt einer Station, auch für ▶.
- `settle_waiting` leitet für Stationen ohne Session den Zustand ab; `StationState` wird nie gespeichert. Ein laufender Countdown steht nur im Speicher (`Countdowns`), nach einem App-Neustart ist die Station „bereit“.
- `take_auto_handoff` löst einen Countdown von „Automatisch weiter“ nur ein, wenn die Marke noch gilt und der Stand `Countdown` ist; jede neue Antwort, Nachricht oder das Ausschalten erhöht die Marke und entwertet damit den Zeitgeber.
- `wait_and_resume` fragt alle 30 s, ob das Warten aufs Kontingent noch gilt, und schickt nach der Reset-Zeit den festen Text `RESUME_TEXT`.

## Abnahmekriterien

**Einstellungen**

1. `Settings` hat `auto_start_brake` (Schlüssel `auto_start_brake`, Vorgabe `Caution`) und `max_running_stations` (Schlüssel `max_running_stations`, Vorgabe 0, erlaubt 0–8; ein gespeicherter Wert außerhalb wird wie beim Lesen von `archive_purge_days` verworfen, `update` lehnt ihn mit „Obergrenze außerhalb 0–8“ ab).
2. Kategorie „App“, Abschnitt „Speicher“, nach „Ruhende Agenten beenden“: Zeile „Automatische Starts bei knappem Speicher“ mit der Auswahl „Aus“ · „Ab 85 %“ · „Ab 92 %“ (neues Bauteil `AutoStartBrakeSegment.tsx` nach dem Muster von `TerminalPlacementSegment.tsx`). ⓘ-Text: „Ist der Speicher (RAM + Auslagerung) so voll, startet der Verwalter nichts mehr von selbst: keine nächste Station einer Umsetzung, keine Folgesession über ‚Automatisch weiter‘, kein Weiter nach dem Kontingent-Limit. Der Start wartet und läuft an, sobald wieder Platz ist. Von Hand starten geht immer. Aus: der Verwalter startet auch bei vollem Speicher; dann können Starts scheitern und die Anzeige abstürzen.“ Suchwörter: `Speicher RAM Bremse Start Station automatisch`.
3. Kategorie „Agent“, Abschnitt „Umsetzungen“, nach „Nach Kontingent-Limit automatisch weiter“: Zeile „Gleichzeitig laufende Stationen“ mit einem Schieber 0–8, Schritt 1, Beschriftung „Obergrenze“, Anzeige „unbegrenzt“ bei 0, sonst „höchstens <n>“. ⓘ-Text: „So viele Stationen laufen höchstens gleichzeitig, über alle Umsetzungen zusammen. Eine weitere wartet, bis eine fertig ist oder auf dich wartet, und startet dann von selbst. Jede laufende Station kann Bau- und Testläufe starten, die mehrere Gigabyte Speicher belegen. Unbegrenzt: es zählt nur die Reihenfolge im Plan. Von Hand starten geht immer.“ Suchwörter: `Speicher parallel gleichzeitig Welle Obergrenze`.

**Bremse**

4. `memory::brake::holds(app, already_held)` liefert `None` bei `Off`, ohne Messwert und unter der Schwelle, sonst `Some(Prozent)`. Schwelle ist 85 bei `Caution` und 92 bei `Critical`; mit `already_held = true` liegt sie zwei Punkte tiefer.
5. `SessionRegistry` liest beide Einstellungen über `auto_start_brake()` und `max_running_stations()` neben `auto_continue_at_limit()`; ohne lesbare Einstellungen gelten `Off` und 0.

**Stationen**

6. Nach dem Countdown entscheidet `implementation::brake::start_or_hold` statt eines direkten `start_now`: hält die Speicherbremse, bekommt die Station einen Halt mit Grund `Memory`; ist `max_running_stations` größer als 0 und laufen schon so viele Stationen in den Zuständen `Starting`, `Running` oder `WaitsForScript` (über alle Umsetzungen aus `implementation_views()`), bekommt sie einen Halt mit Grund `Slot`; sonst startet sie über `start_now`. Speicher wird vor der Obergrenze geprüft. Prüfung und Start laufen unter einer gemeinsamen Sperre in `brake.rs`, damit zwei Zeitgeber, die gleichzeitig ablaufen, die Obergrenze nicht beide unterlaufen. Lässt sich die Zahl der laufenden Stationen nicht lesen, hält die Obergrenze nicht.
7. Ein Halt steht wie der Countdown nur im Speicher, in `Countdowns` (neue Zuordnung Station → Marke und Grund, eigene Funktionen `begin_hold`, `holds_hold`, `set_hold_reason`, `take_hold`, `cancel_hold`, `holds`; `begin_hold` entfernt einen Countdown derselben Station). `settle_waiting` setzt für eine startbare Station mit Halt `WaitsForMemory` bzw. `WaitsForSlot`; die Reihenfolge der Zweige ist: Station des Benutzers, Countdown, Halt, sonst `Ready`.
8. Je gehaltener Station läuft ein Faden `implementation-hold`, der alle 15 s prüft, in dieser Reihenfolge: gilt die Marke nicht mehr → Ende; Umsetzung abgebrochen, Abbruch-Anfrage offen, „Automatisch weiter“ aus oder Station nicht mehr in der Umsetzung → Halt wegnehmen, Umsetzung melden, Ende; „Anhalten nach dieser Session“ gesetzt → Halt einlösen wie in `fire` (Flags speichern), Halt wegnehmen, melden, Ende; sonst unter der gemeinsamen Sperre neu entscheiden mit `already_held = true`: kein Halt mehr und, falls der Grund `Memory` war, der letzte Start aus einem Halt mindestens 30 s her → Halt einlösen und `start_now`; anderer Grund als bisher → Grund ersetzen und melden; sonst weiter warten.
9. ▶ startet eine gehaltene Station sofort (`start_claimed` entfernt neben dem Countdown auch den Halt). „Abbrechen“ (`implementation_cancel_countdown`) entfernt auch einen Halt; die Station ist danach „bereit“. Schaltet der Benutzer „Automatisch weiter“ der Umsetzung aus, enden auch ihre Halte. `schedule_ready` plant eine gehaltene Station nicht neu, weil sie nicht `Ready` ist.
10. `StationState` hat `WaitsForMemory` und `WaitsForSlot`, `urgency_rank` gibt beiden 3. `is_active` bleibt unverändert (keine Session).
11. Oberfläche, Stationszustände: `LABEL` „wartet auf Speicher“ / „wartet auf Platz“; `ICON` beide `'script'`; `TONE` beide `'todo'`; `URGENCY_RANK` beide 4. `stateText`: „wartet auf freien Speicher · startet dann von selbst“ / „wartet, bis eine andere Station fertig ist · startet dann von selbst“. `stationMeta`: „wartet auf Speicher“ / „wartet auf Platz“. `phaseMeta`: neuer Eintrag `[['waitsForMemory', 'waitsForSlot'], 'wartet']` zwischen „läuft“ und „bereit“.
12. Beide Zustände kommen in genau diese Listen: `AWAITING_START` (stationState.ts), `LIVE_STATES` (implementationOrder.ts), `OPEN_STATES` (consumptionText.ts), `ACCEPTANCE_WAITING` (reportDigest.ts). Nicht in `TICKING_STATES` (SidebarStation.tsx) und nicht in die Liste für `isTicking` (ImplementationView.tsx Z. 155): dort läuft keine Uhr.
13. `StationCard.renderStartButtons` zeigt ▶ auch in beiden neuen Zuständen und „Abbrechen“ bei `countdown` und in beiden neuen Zuständen. Titel von „Abbrechen“ im Halt: „Der Start wartet nicht mehr von selbst; die Station bleibt bereit.“

**Automatisch weiter**

14. `AutoHandoff` hat den Stand `Held { model }`. In `auto_handoff::fire` steht nach den Prüfungen von `follow_up` und vor `take_auto_handoff`: hält die Speicherbremse, setzt `SessionRegistry::hold_auto_handoff(app, session, token)` den Stand von `Countdown` auf `Held`, **ohne die Marke zu erhöhen** (nur wenn Marke und Stand noch passen; sonst endet `fire`). Danach prüft der Faden alle 15 s: `holds_auto_handoff(session, token)` falsch → Ende; „Automatisch weiter“ des Vorhabens aus → `take_auto_handoff`, Ende; `follow_up.later_started` → `take_auto_handoff`, Ende; `follow_up.pending_new` → `halt_auto_handoff(…, PendingSession)`, Ende; Bremse hält nicht mehr (`already_held = true`) → weiter mit `take_auto_handoff` und dem bisherigen Ablauf.
15. `take_auto_handoff` und `cancel_auto_handoff` behandeln `Held` wie `Countdown`.
16. `HandoffBar` zeigt bei `held` eine Zeile im Aufbau von `AutoCountdown`: „Speicher ist knapp: startet automatisch, sobald Platz ist (<Ziel wie im Countdown>).“ mit „Abbrechen“ (`cancelAutoHandoff`). Die Knöpfe „In neuer Session weiter“ bleiben im Stand `held` sichtbar; nur `countdown` blendet sie aus.

**Weiter nach dem Kontingent-Limit**

17. In `wait_and_resume` folgt auf das Erreichen der Reset-Zeit: solange `memory::brake::holds` hält, setzt der Faden einmal `set_limit_resume_held(app, session_id, true)`, meldet die Station und fragt weiter im Takt `POLL`; gilt die Marke nicht mehr, endet er. Hält die Bremse nicht mehr, läuft der bisherige Ablauf (`take_limit_resume`, `set_limit_resume_at(None)`, senden).
18. `set_limit_resume_at(…, None)` setzt auch `limit_resume_held` zurück. Das Feld läuft neben `limit_resume_at` bzw. `resumes_at` durch dieselben Stellen: `SessionState`, `SessionSummary.limit_resume_held`, `SessionLive.resume_held` (in `live_of` aus dem Zustand der Session gelesen), `StationView.resume_held`.
19. Oberfläche: `limitText` liefert bei `resumeHeld` „Kontingent ist zurück · wartet auf freien Speicher“; `LimitResumeHint` zeigt bei `limitResumeHeld` „Das Kontingent ist zurück. Die Session macht weiter, sobald wieder Speicher frei ist. Eine eigene Nachricht ersetzt das.“

**Protokoll und Abschluss**

20. Jeder Halt und jede Freigabe schreibt eine Zeile: `[bremse] Station <ID> gehalten: Speicher 87 %` bzw. `… gehalten: 2 von 2 Stationen laufen`, `[bremse] Station <ID> gestartet nach 45 s`, entsprechend für „Automatisch weiter“ (`Folgesession von <Session-ID> …`) und das Weiter nach dem Limit (`Weiter nach Limit von <Session-ID> …`).
21. `scripts/check.ps1` endet mit Exit 0; `src-tauri/src/implementation/tests.rs` übersetzt mit den neuen Feldern und Parametern.

## Zielstruktur

- `src-tauri/src/memory/brake.rs` (neu): `RELEASE_MARGIN: u8 = 2`, `holds`.
- `src-tauri/src/implementation/brake.rs` (neu): `HoldReason { Memory, Slot }` (`Copy`), `start_or_hold(app, implementation_id, station_id) -> Result<bool, CommandError>` (`true` = gestartet, `false` = gehalten), der Faden `implementation-hold`, die gemeinsame Sperre und der Zeitpunkt des letzten Starts aus einem Halt als `static`, Konstanten `HOLD_POLL` (15 s) und `RELEASE_SPACING` (30 s).
- `start.rs`, in `fire`: der Zweig `else if view.auto_start` ruft `brake::start_or_hold`; `Ok(true)` beendet `fire`, `Ok(false)` und `Err` fallen wie bisher auf das Melden der Umsetzung durch (bei `Err` mit der bisherigen Zeile auf der Fehlerausgabe).
- `view_of` holt Countdowns und Halte in einem Zugriff auf `lock_countdowns()` und reicht beide an `build_view`, das sie an `settle_waiting` weitergibt.
- Die Sperre von `Countdowns` wird weiterhin nie zusammen mit einer anderen gehalten; die gemeinsame Sperre in `brake.rs` wird vor jedem Zugriff auf `Countdowns` genommen, nie danach.

## Checkliste

- [x] Einstellungen im Kern: `AutoStartBrake`, beide Felder, beide Änderungen, Schlüssel, Vorgaben, Bereich; `SessionRegistry::auto_start_brake()` und `max_running_stations()`.
- [x] `memory/brake.rs`.
- [x] `Countdowns` um Halte erweitern, Zugriffe in `registry/implementation.rs`, `view_of`, `build_view`, `settle_waiting`, `StationState` samt `urgency_rank`.
- [x] `implementation/brake.rs`; `fire` und `start_claimed` in `start.rs`; `implementation_cancel_countdown` und `implementation_set_auto_start` in `commands/implementation.rs`.
- [x] „Automatisch weiter“: `AutoHandoff::Held`, `hold_auto_handoff`, `holds_auto_handoff`, Erweiterung von `take_auto_handoff` und `cancel_auto_handoff`, Warteschleife in `auto_handoff::fire`.
- [x] Weiter nach dem Limit: `limit_resume_held` durch alle Stellen aus AK 18, `set_limit_resume_held`, Schleife in `wait_and_resume`.
- [x] Protokollzeilen (AK 20).
- [x] `pnpm bindings`; danach meldet der Typecheck jede Tabelle und jedes `switch` über `StationState` und `AutoHandoff`, das die neuen Werte nicht kennt. Listen mit `includes` meldet er nicht: die vier Listen aus AK 12 von Hand ergänzen.
- [x] Oberfläche: Einstellungszeilen (Katalog, `renderRow`, `AutoStartBrakeSegment.tsx`), Stationszustände, Texte, `StationCard`, `HandoffBar`, `LimitResumeHint`.
- [x] `implementation/tests.rs` nachziehen, bis es übersetzt.
- [x] Den Code gegen AK 1–20 lesen; im Report-Back steht „Laufzeit ungeprüft“.
- [x] `scripts/check.ps1` grün.
- [x] Doc: `docs/decisions/100-speicherbremse.md` (Kontext mit Verweis auf ADR 081 und die Störungsbeschreibung; verworfene Optionen: laufende Agenten bei Speichermangel pausieren oder beenden, weil das Arbeit verliert; nur warnen wie bisher; Obergrenze je Umsetzung statt über alle; Entscheidung mit Schwellen, Abstand beim Lösen, Takt; Konsequenzen: ein gehaltener Start überlebt keinen App-Neustart, Starts von Hand sind nicht gebremst, 🟡 Trefferquote der Schwelle 85 %).
- [x] Doc: `docs/code-map.md` (Bremse bei `memory` und `implementation`), `docs/glossary.md` („Speicherbremse“, „Halt“, „Obergrenze laufender Stationen“).
- [x] Commit und Push; `scripts/phase-done.ps1 -PlanDir docs/planning/2026-12-22_speichermangel-abfangen -Phase 3`.
- [x] Abschluss: Bottom-Sektionen der Plan-README füllen, finale Abnahmekriterien der README am Code abgleichen, in `docs/knowledge/stoerung-speichermangel.md` unter „Abhilfe“ die Version eintragen, Plan-Ordner nach `docs/archive/2026-12/` verschieben, `STATE.md` nachziehen, Release nach `docs/conventions/releases.md` mit der nächsten Minor-Nummer (Stand der Planung: 1.1.0) über `scripts/release.ps1`.

## Report-Back

- Umgesetzt nach AK 1–21, Code gegen die AK gelesen; `scripts/check.ps1` Exit 0 (Lint, Typecheck, Format, Build, rustfmt, Clippy mit `--all-targets`, also auch `implementation/tests.rs` und die Proben).
- Abweichung: `build_view` bekommt die Halte als fünften Parameter; `examples/implementation-probe.rs` und `examples/report-probe.rs` reichen eine leere Zuordnung.
- Die Protokollzeile „gestartet nach … s“ steht vor dem eigentlichen Start; scheitert `start_now`, steht der Fehler zusätzlich auf der Fehlerausgabe, die Station ist danach „bereit“.
- Laufzeit ungeprüft: Halt, Freigabe, Obergrenze, die Leisten und die Einstellungszeilen sind nicht in der laufenden App gesehen.
