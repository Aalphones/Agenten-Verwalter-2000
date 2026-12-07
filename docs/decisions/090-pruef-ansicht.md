# 090 — Prüf-Ansicht der Entwürfe: versteckte WebView2 statt Chrome headless

**Kontext:** Der Werkzeugsatz `design_` (Plan `docs/planning/2026-12-07_design-baukasten`, Phase 7) soll Entwurfsseiten in fester Breite und in beiden Themen prüfen (`pruefung.js`, 17 Regeln) und ein Bild liefern. Das Terminal-Werkzeug `werkzeuge/pruefe.py` der Bibliothek nutzt dafür Chrome headless; die Frage war, ob der Verwalter das ohne externen Browser mit einer versteckten WebView2 selbst kann.

**Optionen:** (a) versteckte WebView2 des Verwalters: Fenster `visible(false)` in Zielgröße, Seite über den Artefakt-Server (neuer Weg `…/<token>/~entwurf/<handle>/<pfad>`, ohne Kommentar-Brücke), Init-Skript mit Thema, Optionen und `pruefung.js`, Ergebnis per `ExecuteScript`, Bild per `CapturePreview` · (b) Chrome (sonst Edge) headless mit Rahmenseite und iframe in Zielgröße, Bericht per `--dump-dom`, Bild per `--screenshot`: zwei Läufe je Seite, Seitenkopie im Entwurfsordner.

**Messwerte** (Probe `design-probe`, je Lauf Seite `schlecht.html` und Muster `liste-detail`, 390×844 und 1440×900, hell und dunkel; 16 Läufe je Weg, Windows 11, Bildschirm mit 200 % Skalierung):

| Seite | Breite | Thema | WebView2 ms | innerWidth | Bild | Chrome ms | innerWidth | Bild | Befunde / Regeln |
|---|---|---|---|---|---|---|---|---|---|
| schlecht | 390 | hell | 820 | 390 | ja | 1443 | 390 | ja | 22 / 17 |
| schlecht | 390 | dunkel | 800 | 390 | ja | 2302 | 390 | ja | 22 / 17 |
| schlecht | 1440 | hell | 946 | 1440 | ja | 2643 | 1440 | ja | 22 / 17 |
| schlecht | 1440 | dunkel | 941 | 1440 | ja | 1654 | 1440 | ja | 22 / 17 |
| liste-detail | 390 | hell | 844 | 390 | ja | 1435 | 390 | ja | 0 / 0 |
| liste-detail | 390 | dunkel | 811 | 390 | ja | 1532 | 390 | ja | 0 / 0 |
| liste-detail | 1440 | hell | 863 | 1440 | ja | 1631 | 1440 | ja | 0 / 0 |
| liste-detail | 1440 | dunkel | 851 | 1440 | ja | 1818 | 1440 | ja | 0 / 0 |

Alle Bilder haben mehr als eine Farbe (Zählung bis 64) und wurden angesehen: Layout, Thema und die bewusst schlechten Bauteile stimmen bei beiden Wegen. WebView2-Bilder sind 85–133 KB groß und liegen in doppelter Auflösung des CSS-Maßes (Skalierung 200 %); Chrome-Bilder von `liste-detail` sind kleiner (37–43 KB), weil `--window-size` mindestens 500 px braucht und der iframe die Breite erzwingt.

**Entscheidung:** WebView2. Alle drei Bedingungen der Entscheidungsregel gelten: `innerWidth` ist gleich der verlangten Breite, auch bei 390; die Befunde von `schlecht.html` sind vollständig (17 Regeln) und kommen in unter 5 s (rund 0,8–0,95 s mit Bild); das Bild ist nicht leer und mehrfarbig bei 390 und 1440. Dazu ist sie etwa doppelt so schnell, braucht keinen installierten Browser und schreibt keine Kopie in den Entwurfsordner. Der Chrome-Weg wird aus dem Verwalter entfernt; er bleibt als Terminal-Weg in `werkzeuge/pruefe.py`.

**Konsequenzen:** Phase 7 baut `design_check` auf `design::render::check_webview(app, &CheckInput)` (Eingaben als Struktur statt einzelner Parameter). Der Aufrufer darf nicht auf dem Haupt-Thread laufen (`spawn_blocking`). `DesignFolders` (Handle → Ordner, höchstens 64) ist als State verwaltet; `ArtifactServer::design_url` baut die Adresse. Die Prüfung gibt es nur unter Windows (anderswo ein Fehler, Rückfall wäre `pruefe.py`). Ein Beispielprogramm mit Tauri-Fenster braucht unter Windows das Common-Controls-6-Manifest (`src-tauri/examples/windows-common-controls.manifest`, eingebunden in `build.rs`). Der Debug-Befehl `design_render_probe` bleibt bis Phase 7 und entfällt dann. 🟡 Nicht gemessen: andere Skalierungen als 200 % und ein Lauf des Debug-Befehls in der laufenden App (gemessen wurde im Beispiel `design-probe` mit eigenem Fenster).
