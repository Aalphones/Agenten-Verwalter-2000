# AGENTS.md — Agenten Verwalter 2000

🚧 Aktive Arbeit → [STATE.md](STATE.md)

Lokale Desktop-Kommandozentrale für Coding-Agenten: ein Vorhaben = eine Aufgabe über mehrere Git-Repositories; darin nacheinander eine oder mehrere Sessions mit frischem Kontext; ob der Agent im Haupt-Checkout oder in einem Ticket-Worktree arbeitet, bestimmen seine Anweisungen; der Chat ist die Hauptarbeitsfläche, Dateien-Ansicht (Dateibaum, Diffs, Git) die Prüfebene. Kontext, Scope, Meilensteine und offene Fragen: **[docs/PROJECT.md](docs/PROJECT.md)**. Ausführliches Ursprungskonzept: [docs/konzept.md](docs/konzept.md).

## Code finden — erst hier, dann suchen

**Bevor du im Code suchst, durchsuche [docs/code-map.md](docs/code-map.md) per Grep nach dem Feature** und lies nur die Treffer; die Datei ist groß, nie ganz lesen. Ein Feature heißt in jeder Schicht gleich (`src/features/<x>/`, `src/stores/<x>.ts`, `src-tauri/src/commands/<x>.rs`, `src-tauri/src/<x>/`, `src-tauri/src/db/<x>.rs`) — den Pfad kannst du meist raten statt ihn zu suchen. Begriffe: [docs/glossary.md](docs/glossary.md).

[docs/decisions/079-betriebsart-je-session.md](docs/decisions/079-betriebsart-je-session.md) ist groß: erst die Überschriften und Fundstellen per Grep, dann nur den betroffenen Abschnitt lesen.

## Stack

| Layer | Choice |
|---|---|
| Desktop | Tauri 2 |
| UI | React 19 + TypeScript (strict) |
| Styling | Tailwind v4 als Token-Pipeline + BEM-CSS pro Komponente |
| UI-State | Zustand (nur flüchtig) |
| Core | Rust |
| Datenbank | SQLite (rusqlite) |
| Git | native `git`-Kommandozeile aus dem Core |
| Diff | eigene Unified-Diff-Ansicht (virtualisiert) |
| Paketmanager | pnpm |
| Zielplattform | Windows zuerst |

Begründungen: [docs/decisions/001-stack-und-plattform.md](docs/decisions/001-stack-und-plattform.md).

## Konventionen

| Thema | Datei |
|---|---|
| TypeScript | [docs/conventions/typescript.md](docs/conventions/typescript.md) |
| React | [docs/conventions/react.md](docs/conventions/react.md) |
| Styling / Tailwind | [docs/conventions/tailwind.md](docs/conventions/tailwind.md) |
| Rust | [docs/conventions/rust.md](docs/conventions/rust.md) |
| Linting / Prüfkette | [docs/conventions/linting.md](docs/conventions/linting.md) |
| Commits | [docs/conventions/commits.md](docs/conventions/commits.md) |
| Releases / Versions-Tags | [docs/conventions/releases.md](docs/conventions/releases.md) |

## Befehle

| Befehl | Wirkung |
|---|---|
| `pnpm tauri dev` | App im Entwicklungsmodus |
| `pnpm check` | gesamte Prüfkette (Lint, Typecheck, Format, Build, rustfmt, Clippy) — vor jedem Commit grün; läuft unter Windows direkt aus PowerShell, ohne Visual-Studio-Umgebung (kein `vswhere`/`VsDevCmd`); fehlt `cargo` im `PATH`, vorher `$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"` |
| `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1 [-SkipFormat] [-Tail <n>] [-LogPath <Datei>]` | für Agenten statt `pnpm check \| tail`: formatiert (Prettier + rustfmt), fährt `pnpm check` mit vollem Log in eine Datei, zeigt `exit <n>` und das Log-Ende, ergänzt Cargo im `PATH`; endet mit dem Exit-Code der Prüfkette; ohne `-ExecutionPolicy Bypass` blockiert die Ausführungsrichtlinie das Skript (ebenso `pnpm.ps1`, dann `pnpm.cmd`); Fehlerzeilen im Log mit dem Grep-Werkzeug auf `-LogPath` suchen, nicht wiederholt `tail` aufrufen; eine Fertigmeldung „Prüfkette grün“ nennt die `exit 0`-Zeile dieses Aufrufs als Beleg |
| `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/phase-done.ps1 -PlanDir <Planordner> -Phase <n> [-Status <Text>]` | für Agenten an der Phasengrenze statt `sed` und Einzel-Edits: hakt alle offenen Checkboxen in `phase-<n>-*.md` ab (erst aufrufen, wenn wirklich alle erledigt sind), setzt den Status in der Phasentabelle der Plan-README (Vorgabe `complete`) und zeigt die Tabelle; `STATE.md` bleibt Handarbeit |
| `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version <X.Y.Z> [-DryRun]` | Release nach dem Archivieren in einem Aufruf: Version in den drei Dateien, `cargo check`, Prüfkette, `chore(release)`-Commit, Tag, Push; `-DryRun` prüft nur die Voraussetzungen ([releases.md](docs/conventions/releases.md)) |
| `powershell -File scripts/db-copy.ps1 -Target <Datei>` | legt die `<Datenbank-Kopie>` für die Proben unten an: liest `%USERPROFILE%\.verwalter\verwalter.db` nur lesend und schreibt sie per SQLite-Backup samt WAL-Inhalt in die Zieldatei (Scratchpad), gibt Pfad und Schema-Version aus; findet Python über `PATH` oder `%APPDATA%\uv\python` (der Store-Alias zählt nicht); statt eigener Kopier-Skripte |
| `powershell -File scripts/probe.ps1 -Folder <Scratchpad-Ordner> [-Filter <Regex>] [-Head <n>] [-KeepDatabase] <Probe-Argumente>` | für `report-probe` in einem Aufruf statt Kopie, Build und Lauf einzeln: kopiert die Datenbank (`-KeepDatabase` nimmt die vorhandene Kopie), baut, ruft die Probe mit den Argumenten hinter `<Datenbank-Kopie>` auf, schreibt die volle Ausgabe nach `<Ordner>\probe.txt` (UTF-8) und zeigt davon die ersten `-Head` Zeilen (Standard 40), mit `-Filter` nur passende; aus PowerShell aufrufen, aus Bash sperrt die Ausführungsrichtlinie |
| `pnpm viewers` | erzeugt `src-tauri/src/artifacts/viewers/mermaid-core.js` aus `src/lib/mermaidCore.ts` neu — nach jeder Änderung am Mermaid-Kern; `pnpm check` scheitert sonst |
| `cargo run --manifest-path src-tauri/Cargo.toml --example mermaid-probe -- src-tauri/src/report/mermaid_cases.txt` | fährt die Fallliste gegen die Mermaid-Prüfung beim Einreichen: je Fall `[i/n] <name>: soll <x> ist <y>`, am Ende `<k> Abweichungen`, Exit 1 bei Abweichungen |
| `node scripts/mermaid-probe.mjs` | fährt dieselbe Fallliste gegen den Mermaid-Kern (`mermaid-core.js`, Einlesen ohne Browser): gleiche Ausgabe und Exit-Codes |
| `pnpm bindings` | TS-Typen aus Rust neu erzeugen — nach jeder Änderung an Typen, die die Tauri-Grenze überqueren |
| `pnpm format` | Prettier schreibt `src/` neu |
| `cargo run --manifest-path src-tauri/Cargo.toml --example <name>-probe -- …` | Proben gegen Datenbank-Kopien, Aufzeichnungen, Vault, MCP u. a.: Aufruf und Grenzen je Probe stehen in [docs/probes.md](docs/probes.md), vor jedem Probe-Lauf die Zeile dort lesen; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `VERWALTER_RETENTION_NOW_OFFSET_DAYS` (Umgebungsvariable, nur Debug-Bau) | verschiebt für die Aufbewahrung „jetzt“ um so viele ganze Tage in die Zukunft, damit sich die Frist prüfen lässt; in einem Release wirkungslos. 🔴 `pnpm tauri dev` arbeitet auf dem echten Datenordner: bei eingeschaltetem „Löschen nach Frist“ löscht der Lauf echte archivierte Vorhaben unwiderruflich — nur mit ausdrücklicher Freigabe des Benutzers |
| `VERWALTER_APP_VERSION` (Umgebungsvariable, nur `pnpm tauri dev`) | ersetzt die laufende Version für den Vergleich mit den GitHub-Releases (z. B. `0.0.1`), damit „Update verfügbar“ im Dev-Lauf erscheint; in einem Release wirkungslos |
| `VERWALTER_RECOVERY_TEST` (Umgebungsvariable, nur `pnpm tauri dev`) | `renderer` oder `browser`: 20 s nach dem Start beendet die App den Renderer bzw. den Browser-Prozess ihrer Anzeige, um den Neuaufbau der Anzeige zu prüfen; in einem Release wirkungslos. 🔴 `pnpm tauri dev` arbeitet auf dem echten Datenordner — nur mit Freigabe des Benutzers |
| `pnpm tauri build` | NSIS-Installer unter `src-tauri/target/release/bundle/nsis/`, lose exe unter `src-tauri/target/release/verwalter.exe` |
| `pnpm tauri build --no-bundle` | nur die lose exe, ohne Installer |
| `VERWALTER_IDLE_SECONDS` (Umgebungsvariable) | Sekunden, nach denen der Agent einer ruhenden Session beendet wird (Standard 1800); der nächste Klick auf Senden startet ihn neu; eine Session mit laufendem Hintergrundprozess oder Subagent gilt nicht als ruhend |
| `VERWALTER_LMSTUDIO_URL` (Umgebungsvariable) | Adresse des lokalen Servers von LM Studio für die Betriebsart „Claude Code + LM Studio“ (Standard `http://localhost:1234`) |
| `VERWALTER_BASH_PATH` (Umgebungsvariable) | Pfad zu `bash.exe` von Git für den Agenten der Betriebsart „Autark“, falls Git nicht unter `C:\Program Files\Git` liegt |
| `VERWALTER_AUTARK_TOOL_LIMIT` (Umgebungsvariable, optional, positive ganze Zahl z. B. 64) | lädt MCP-Werkzeuge für alle Autark-Ziele (lokal und Cloud) über `McpToolSearch` nur bei Bedarf nach, auch unterhalb der gewählten Obergrenze. Ohne Variable bleiben andere Anbieter unverändert; Venice erhält automatisch höchstens 150 Werkzeuge (mit Variable die kleinere Grenze). Beim Start des Verwalters setzen. Claude Code, Codex und Gemini steuern ihre Werkzeuge weiterhin nativ. |
| `VERWALTER_BRAVE_API_KEY` (Umgebungsvariable) | Schlüssel der Brave Search API für die Websuche des Agenten in der Betriebsart „Autark“; ohne ihn sucht der Agent nicht im Web. Muss beim Start des Verwalters gesetzt sein. |
| `VERWALTER_CODEX_PATH` (Umgebungsvariable) | Pfad zu `codex.exe` für die Betriebsart „Codex“, falls sie weder im `PATH` noch in der jüngsten VS-Code-Erweiterung von Codex liegt |
| `VERWALTER_GEMINI_PATH` (Umgebungsvariable) | Pfad zu `agy.exe` (Antigravity CLI) für die Betriebsart „Gemini“, falls sie weder im `PATH` noch unter `%LOCALAPPDATA%\agy\bin` liegt |
| `VITE_VERWALTER_CHAT_PAGE_SIZE` (Umgebungsvariable, nur `pnpm tauri dev`) | Seitengröße beim Nachladen des Verlaufs (1–500, Standard 200); klein gesetzt lässt sich das Nachladen beim Hochscrollen mit kurzen Verläufen prüfen |

Die Prüfkette im Einzelnen und ihre Reihenfolge: [docs/conventions/linting.md](docs/conventions/linting.md).

## Dokumentation

| Datei | Inhalt |
|---|---|
| [docs/PROJECT.md](docs/PROJECT.md) | Ziel, Scope, Nicht-Ziele, Constraints, Meilensteine, offene Fragen |
| [docs/konzept-vault.md](docs/konzept-vault.md) | Konzept Developer Vault und Zusammenarbeit der Sessions, Bestand und Schnitt der Folgepläne |
| [docs/code-map.md](docs/code-map.md) | Feature → Ordner |
| [docs/glossary.md](docs/glossary.md) | Verbindliches Vokabular |
| [docs/probes.md](docs/probes.md) | Proben (`cargo run --example …`): Aufruf, Wirkung, Grenzen |
| [docs/stations-skripte.md](docs/stations-skripte.md) | Manifest `.verwalter/stationen.json` für Projekt-Autoren: Schritte bei Start, Gate und Abschluss einer Station |
| [docs/decisions/](docs/decisions/) | Architektur-Entscheidungen (ADRs) |
| [docs/planning/](docs/planning/) | Aktive Pläne |
| [docs/archive/](docs/archive/) | Abgeschlossene Pläne |
| [docs/design/](docs/design/) | UI-Entwürfe und Mockups |
| [docs/knowledge/](docs/knowledge/) | Projektwissen (Fakten, Referenzen), offene Recherchefragen |
| [docs/memory/](docs/memory/) | Projekt-Notizen für Agenten |

Nach Code-Änderungen: Code-Map, Glossar und betroffene Konventionen im selben Commit nachziehen.

## Critical Rules

1. **Chat first, Changes second** — keine UI-Elemente, die nicht aktiv beim Agent-Workflow helfen, dauerhaft auf den Bildschirm.
2. **Git-Zustand ist deterministisch** — Git läuft nur über `src-tauri/src/git/`; die UI zeigt den Zustand aus Git, nie aus Aussagen des Agenten.
3. **Persistentes gehört in SQLite, nicht in den UI-State** — der Speicherbedarf der UI wächst mit dem Sichtbaren, nicht mit der Zahl der Sessions oder Events.
4. **Sessions überleben die UI** — ein Fenster-Absturz verliert keine Session und keinen Worktree; der Agent wird mit der nächsten Nachricht wieder gestartet; eine Station einer Umsetzung wird nach dem Neustart nicht von selbst gestartet.
5. **Der Workspace des Vorhabens ist die Sicherheitsgrenze** — Agenten bekommen den Ordner des Vorhabens (alle seine Sessions teilen ihn) als Arbeitsverzeichnis, je Repository den Haupt-Checkout bzw. den Ordner ohne Git per `--add-dir` und Lese-/Schreibfreigabe für dessen Ticket-Worktrees `<repo>-wt-*` (Sessions vor ADR 010: ihre App-Worktrees), nicht das Benutzerverzeichnis.
6. **Ein vollständig abgeschlossener Plan endet mit einem Versions-Tag** — beim Archivieren Version in den drei Dateien anheben, `chore(release)`-Commit, Tag `vX.Y.Z` setzen und pushen — alles in einem Aufruf mit `scripts/release.ps1`, nie von Hand; der Tag baut das Release. Ablauf und Versionsregel: [docs/conventions/releases.md](docs/conventions/releases.md).
7. **Stationen: die eigenen Commits nach `origin/main` zu pushen ist beauftragt, außer es bräuchte einen Force-Push.**
