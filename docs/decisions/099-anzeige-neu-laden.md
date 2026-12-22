# ADR 099 — Neuaufbau der Anzeige nach einem Ausfall von WebView2

**Status:** angenommen · **Datum:** 2026-12-22

## Kontext

Geht Windows die Speicherzusage aus, beendet es Prozesse der Anzeige (WebView2) mit dem Ausnahmecode `0xe0000008` ([Befund](../knowledge/stoerung-speichermangel.md)). Danach bleibt das Fenster weiß, bis der Benutzer die App neu startet; Sessions und Agenten im Kern laufen dabei weiter. Weder der Kern noch die Fensterbibliothek `wry` hören auf das Ereignis `ProcessFailed` der WebView2.

## Optionen

- **(a) Die App als Ganzes neu starten** — verworfen: ein Neustart beendet alle laufenden Agenten; gerade die sollen den Ausfall der Anzeige überstehen.
- **(b) Nur einen Hinweis zeigen und den Benutzer neu starten lassen** — verworfen: ohne Anzeige gibt es keinen Ort für den Hinweis, und der Neustart hätte dieselbe Folge wie (a).
- **(c) Auch bei „Renderer reagiert nicht“ neu laden** — verworfen: unter Speicherdruck reagiert der Renderer oft nur verzögert; ein Neuladen verlöre dann ohne Not Eingaben und Scrollstand. Die Art steht nur im Protokoll.
- **(d) Im Kern auf `ProcessFailed` hören, Oberfläche neu laden bzw. Fenster neu aufbauen** — gewählt.

## Entscheidung

`src-tauri/src/recovery/` hängt beim Start am Fenster `main` einen Handler für `ProcessFailed` ein und startet den Faden `ui-recovery`; Faden, Kanal und Zustand (`RecoveryState`) entstehen beim Start, weil bei erschöpfter Zusage kein neuer Faden mehr entsteht. Der Handler liest nur die Ereignisdaten, schreibt `[anzeige] Prozess ausgefallen: <Art>, Grund <n>, Exit-Code 0x…` ins Protokoll und meldet `RENDER_PROCESS_EXITED` als `Renderer`, `BROWSER_PROCESS_EXITED` als `Browser`. Alle anderen Arten stehen nur im Protokoll.

Der Faden fasst Meldungen binnen 1 s zu einem Ausfall zusammen (`Browser` gewinnt) und hält vorher einen Hinweis fest (Zeitpunkt, Art, Speicherzusage, gezeigte Session).

- **Renderer:** `WebviewWindow::navigate` auf die Startadresse, die `recovery_take_notice` beim ersten Aufruf gemerkt hat; ohne sie `reload`. Scheitert das, folgt der Weg für Browser.
- **Browser:** Lage, Größe und „maximiert“ merken, `destroy`, bis 5 s warten, bis das Fenster weg ist, aus dem ersten Fenster der Konfiguration mit demselben Namen `main` neu bauen (an ihm hängen die Rechte der Oberfläche), Lage wiederherstellen, Symbol des Stilpakets setzen, Handler erneut einhängen. Während des Neuaufbaus (höchstens 10 s) verhindert `RunEvent::ExitRequested` ohne Exit-Code das Beenden der App.
- **Schleifenschutz:** nach zwei Wiederherstellungen in 120 s stellt der dritte Ausfall nicht von selbst wieder her, sondern zeigt ein natives Fenster mit „Erneut laden“ und „App beenden“; dasselbe Fenster erscheint, wenn der Neuaufbau scheitert.

Die Oberfläche holt den Hinweis beim Start einmal ab (`recovery_take_notice`), wählt die gezeigte Session wieder aus und zeigt `RecoveryBar` über der Speicher-Warnleiste.

## Konsequenzen

- Nach einem Ausfall des Renderers ist die Oberfläche ohne Zutun wieder da; nicht gesendeter Text in der Eingabeleiste ist verloren, die Leiste sagt das.
- Der Kern hält einen dauerhaft schlafenden Faden `ui-recovery`.
- Außerhalb von Windows tut `watch` nichts, `recovery_take_notice` liefert `None`.
- Prüfweg: im Debug-Bau lenkt `VERWALTER_RECOVERY_TEST=renderer` bzw. `browser` das Fenster 20 s nach dem Start auf `edge://kill` bzw. `edge://inducebrowsercrashforrealz`.
- 🟡 Der Neuaufbau des Fensters nach einem Ende des Browser-Prozesses ist nur am Code gelesen. Ob `destroy` auf einem Fenster mit totem Browser-Prozess sauber endet und das neue Fenster eine neue Umgebung der WebView2 bekommt, zeigt erst der Check mit `VERWALTER_RECOVERY_TEST=browser`.
