# Phase 6 — Probe: Prüf-Ansicht im Verwalter (WebView2 oder Chrome) + ADR 090

Entscheidet, womit `design_check` (Phase 7) rendert. Kein Werkzeug für Agenten in dieser Phase.

## Kontext

- `AGENTS.md`, `docs/code-map.md` (Zeilen „Artefakte“, „MCP-Zugang“), `docs/conventions/rust.md`
- `src-tauri/src/artifacts/server.rs` (Kopf Zeile 1–16: Adressen, Token, CSP; `answer_file` Zeile 218, `answer_artifact` Zeile 247), `src-tauri/src/artifacts/` (`ViewHandles`)
- README dieses Plans → Kontrakt „Prüfergebnis“; `_vault/design/baukasten/kit/pruefung.js` (Phase 5)
- Chrome-Weg: `_vault/design/werkzeuge/pruefe.py` (Phase 5) — belegt und Ersatz
- Tauri 2: `tauri::webview::WebviewWindowBuilder` (`visible(false)`, `inner_size`, `initialization_script`), `WebviewWindow::with_webview` → unter Windows `PlatformWebview::controller()` (WebView2 `ICoreWebView2Controller`), Bild über `ICoreWebView2::CapturePreview` (Crate `webview2-com`, dieselbe Version wie in `Cargo.lock` von `wry`)

## Auftrag

1. Neues Feature-Modul `src-tauri/src/design/` mit `mod.rs` und `render.rs`. Weg für Entwurfsordner im Artefakt-Server: `…/<token>/~entwurf/<handle>/<pfad>` liefert Dateien unterhalb eines registrierten Ordners (Handle → Ordner, Pfad bleibt innerhalb, `..` abgewiesen), damit `_baukasten/` relativ auflöst.
2. `render::check_webview(app, ordner, datei, breite, hoehe, thema, regeln_json) -> Result<RenderOutcome, String>`: versteckte `WebviewWindow` in der Größe, lädt die Entwurfsadresse, Init-Skript setzt `data-theme` und `window.__uiPruefRegeln`, lädt `pruefung.js`; das Ergebnis kommt per `window.location.hash`-Wechsel oder Titel-Änderung zurück (Seiten von `127.0.0.1` dürfen keine Befehle aufrufen); danach `CapturePreview` als PNG; Fenster schließen. Zeitlimit 15 s.
3. `render::check_chrome(...)`: gleicher Vertrag über Chrome headless und Rahmenseite (Logik wie `pruefe.py`), Chrome-Pfadsuche Chrome → Edge.
4. Vorübergehender Befehl nur im Debug-Bau `design_render_probe` (in `src-tauri/src/commands/design.rs`, registriert in `lib.rs` hinter `#[cfg(debug_assertions)]`), Aufruf aus den Entwicklerwerkzeugen. Probe mit `testfaelle/schlecht.html` und `muster/liste-detail` bei 390 × 844 und 1440 × 900, hell und dunkel.
5. **Entscheidungsregel:** WebView2, wenn alle drei gelten — `innerWidth` gleich der verlangten Breite (auch 390), Befunde von `schlecht.html` vollständig (17 Regeln) zurück in unter 5 s, PNG nicht leer (mehr als eine Farbe) bei 390 und 1440. Sonst Chrome. Ergebnis als `docs/decisions/090-pruef-ansicht.md` (Kontext, Optionen, Messwerte, Entscheidung, Folgen) und Zeile in `docs/code-map.md`.
6. Der unterlegene Weg wird entfernt; der Debug-Befehl bleibt bis Phase 7.

## AK

- ADR 090 mit Messwerten beider Wege (Zeit, Breite, Bild ja/nein) liegt vor.
- Der gewählte Weg liefert für `schlecht.html` 17 Regeln und für `muster/liste-detail` keinen Befund, je bei 390 und 1440, hell und dunkel; die PNGs sind angesehen.
- `pnpm check` grün.

## Report-Back
