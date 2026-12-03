# AGENTS.md — Agenten Verwalter 2000

🚧 Aktive Arbeit → [STATE.md](STATE.md)

Lokale Desktop-Kommandozentrale für Coding-Agenten: ein Vorhaben = eine Aufgabe über mehrere Git-Repositories; darin nacheinander eine oder mehrere Sessions mit frischem Kontext; ob der Agent im Haupt-Checkout oder in einem Ticket-Worktree arbeitet, bestimmen seine Anweisungen; der Chat ist die Hauptarbeitsfläche, Dateien-Ansicht (Dateibaum, Diffs, Git) die Prüfebene. Kontext, Scope, Meilensteine und offene Fragen: **[docs/PROJECT.md](docs/PROJECT.md)**. Ausführliches Ursprungskonzept: [docs/konzept.md](docs/konzept.md).

## Code finden — erst hier, dann suchen

**Bevor du im Code suchst, lies [docs/code-map.md](docs/code-map.md).** Ein Feature heißt in jeder Schicht gleich (`src/features/<x>/`, `src/stores/<x>.ts`, `src-tauri/src/commands/<x>.rs`, `src-tauri/src/<x>/`, `src-tauri/src/db/<x>.rs`) — den Pfad kannst du meist raten statt ihn zu suchen. Begriffe: [docs/glossary.md](docs/glossary.md).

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
| `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1 [-SkipFormat] [-Tail <n>] [-LogPath <Datei>]` | für Agenten statt `pnpm check \| tail`: formatiert (Prettier + rustfmt), fährt `pnpm check` mit vollem Log in eine Datei, zeigt `exit <n>` und das Log-Ende, ergänzt Cargo im `PATH`; endet mit dem Exit-Code der Prüfkette; ohne `-ExecutionPolicy Bypass` blockiert die Ausführungsrichtlinie das Skript (ebenso `pnpm.ps1`, dann `pnpm.cmd`); Fehlerzeilen im Log mit dem Grep-Werkzeug auf `-LogPath` suchen, nicht wiederholt `tail` aufrufen |
| `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/phase-done.ps1 -PlanDir <Planordner> -Phase <n> [-Status <Text>]` | für Agenten an der Phasengrenze statt `sed` und Einzel-Edits: hakt alle offenen Checkboxen in `phase-<n>-*.md` ab (erst aufrufen, wenn wirklich alle erledigt sind), setzt den Status in der Phasentabelle der Plan-README (Vorgabe `complete`) und zeigt die Tabelle; `STATE.md` bleibt Handarbeit |
| `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version <X.Y.Z> [-DryRun]` | Release nach dem Archivieren in einem Aufruf: Version in den drei Dateien, `cargo check`, Prüfkette, `chore(release)`-Commit, Tag, Push; `-DryRun` prüft nur die Voraussetzungen ([releases.md](docs/conventions/releases.md)) |
| `powershell -File scripts/db-copy.ps1 -Target <Datei>` | legt die `<Datenbank-Kopie>` für die Proben unten an: liest `%USERPROFILE%\.verwalter\verwalter.db` nur lesend und schreibt sie per SQLite-Backup samt WAL-Inhalt in die Zieldatei (Scratchpad), gibt Pfad und Schema-Version aus; findet Python über `PATH` oder `%APPDATA%\uv\python` (der Store-Alias zählt nicht); statt eigener Kopier-Skripte |
| `powershell -File scripts/probe.ps1 -Folder <Scratchpad-Ordner> [-Filter <Regex>] [-Head <n>] [-KeepDatabase] <Probe-Argumente>` | für `report-probe` in einem Aufruf statt Kopie, Build und Lauf einzeln: kopiert die Datenbank (`-KeepDatabase` nimmt die vorhandene Kopie), baut, ruft die Probe mit den Argumenten hinter `<Datenbank-Kopie>` auf, schreibt die volle Ausgabe nach `<Ordner>\probe.txt` (UTF-8) und zeigt davon die ersten `-Head` Zeilen (Standard 40), mit `-Filter` nur passende; aus PowerShell aufrufen, aus Bash sperrt die Ausführungsrichtlinie |
| `pnpm bindings` | TS-Typen aus Rust neu erzeugen — nach jeder Änderung an Typen, die die Tauri-Grenze überqueren |
| `pnpm format` | Prettier schreibt `src/` neu |
| `cargo run --manifest-path src-tauri/Cargo.toml --example changes-probe -- <Datenbank-Kopie> <Session-ID> [session\|project] [<Schlüssel> <Pfad> [<von> <bis>]]` | zeigt, was die Changes einer Session aus einer Kopie der Datenbank ermitteln (Einträge, Diff mit Zeilenzahl der neuen Fassung, mit `<von> <bis>` zusätzlich diese Zeilen, Suchordner der Commit-Suche; `PROBE_SCOPE=committed\|uncommitted` wählt einen anderen Blickwinkel als „alles“); nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example git-probe -- <Datenbank-Kopie> <Session-ID> [<Schlüssel>]` | zeigt den Git-Zustand der Changes einer Session aus einer Kopie der Datenbank (Branch, ↓/↑, fremde Änderungen, eigene Commits), mit Schlüssel die Branch-Liste des Eintrags; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example runs-probe -- key "<Befehl>"` · `… estimate <Datenbank-Kopie> <Vorhaben-ID> "<Befehl>"` · `… backfill <Datenbank-Kopie>` | druckt den Schlüssel eines vereinheitlichten Befehls · die Schätzung in ms (oder `keine`) mit der Zahl der Läufe · die Zahl der aus `background_items` übernommenen Läufe; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example file-link-probe -- --base <Ordner> [--base …] [--allow <Ordner> …] [--entry <Schlüssel>=<Ordner> …] [--artifacts <Ordner>] <Pfad>` | zeigt, wohin ein Dateiverweis aus dem Chat führt (`ZIEL view <Schlüssel> <Pfad> <Zeile>` / `ZIEL external` / `ZIEL name <Name>` / `ZIEL session <Pfad> <Zeile>` / `ZIEL artifact <Datei>`) und ob das Standardprogramm ihn bekäme (`OK <Pfad>` oder `FEHLER <Variante>: <Text>`), ohne etwas zu öffnen |
| `cargo run --manifest-path src-tauri/Cargo.toml --example session-files-probe -- <Datenbank-Kopie> <Session-ID>` | druckt die „Session-Dateien“ des Vorhabens der Session: je Session `#<Nr> <Name>`, je Datei Ort, Ordner, Name, `[w]` geschrieben, `[l]` verlinkt, `[x]` ausführbar, `[fehlt]`, Bytes; dazu Fehlersätze und `gekürzt`, die Dauer auf stderr; der erste Aufruf liest ältere Antworten nach und schreibt das in die Kopie; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example retention-probe -- trim <Ordner>` | dünnt `<Ordner>\.scratchpad` aus wie die App beim Archivieren und druckt `gelöscht <n> Dateien · <bytes> Bytes`, ohne Datenbank; **löscht wirklich**, nur gegen einen Probe-Ordner im Scratchpad, nie gegen einen Workspace (ein Ordner direkt unter `.verwalter\workspaces` wird abgelehnt) |
| `cargo run --manifest-path src-tauri/Cargo.toml --example retention-probe -- purge <Datenbank-Kopie> <Tage> [--dry]` · `… compact <Datenbank-Kopie>` | `purge` druckt je Vorhaben, das länger als `<Tage>` archiviert ist, Name, Sessions, die vorhandenen Pfade, die das Löschen nach Frist träfe, und das Ergebnis der Schutzprüfungen; ohne `--dry` löscht es die Zeilen in der Kopie, nie Dateien. `compact` verdichtet die Kopie wie der App-Start (nur bei `archive_purge` = an in der Kopie) und druckt die Größe vorher und nachher. Beide lehnen eine Datei direkt in einem Ordner `.verwalter` ab |
| `cargo run --release --manifest-path src-tauri/Cargo.toml --example consumption-probe -- <Transkript.jsonl> [--db <Kopie> --session <ID>] [--md kurz\|voll] [--json]` · `… own-run <Datenbank-Kopie>` · `… quota <Kopie>` · `… whatif <Kopie> [--base-minus <n>] [--stage <s> --model <m>] [--days <d>]` · `… rules <Kopie> [--days <d>]` · `… context <Kopie> <Session-ID>` | rechnet den Verbrauchsbeleg; `quota`, `whatif` und `rules` lesen eine Datenbank-Kopie, `context` startet eine Claude-Kontext-Probe für die Session; `own-run` führt einen echten Haiku-Aufruf aus und schreibt ihn in die Kopie. Nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example translate-probe -- <Aufzeichnung.jsonl>` | gibt jede Zeile einer Aufzeichnung der Claude-Kommandozeile an den Übersetzer und druckt je Ereignis eine Zeile (`{:?}`, gekürzt auf 200 Zeichen, `Unknown` ohne Inhalt); ohne Datenbank und Netz. Aufzeichnungen liegen z. B. unter `docs/archive/2026-11/2026-11-17_befehle-verstehen/artifacts/` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example codex-instructions-probe -- <Arbeitsordner> [--add-dir <Ordner> …] [--full]` | druckt das Anweisungspaket, das die Betriebsart Codex als `developerInstructions` bekommt: Größe in Bytes, geschätzte Tokens und je Abschnitt Größe und Überschrift; mit `--full` steht auf stdout nur das ganze Paket, die Übersicht geht auf stderr (aus Git Bash in eine Datei umgeleitet bleibt das Paket byte-genau). Weitere Argumente gehen wie vom Verwalter an den Übersetzer (`--append-system-prompt <Text>`, `--settings '{"outputStyle":"station"}'`); ohne Datenbank und Netz |
| `cargo run --manifest-path src-tauri/Cargo.toml --example codex-limit-probe -- <JSON-Datei mit turn/completed> [<JSON-Datei mit account/rateLimits/updated>]` | druckt die Zeilen, die der Codex-Übersetzer zu einem gescheiterten Turn schreibt: bei einem Limit-Fehler erst `rate_limit_event`, dann die Fehlerzeile; jede Datei hält die ganze Benachrichtigung oder nur ihre `params`. In eine Datei umgeleitet liest `translate-probe` die Ausgabe wie der Verwalter; ohne Datenbank und Netz |
| `cargo run --manifest-path src-tauri/Cargo.toml --example app-update-probe -- check [--current <Version>] \| download <Ordner> [--current <Version>] \| swap \| pick \| kind <Ordner>` | prüft die Bausteine des App-Updates ohne Datenbank und ohne laufende App: Status gegen die echten Releases, Download mit Prüfsumme, Tausch einer laufenden exe samt Rücknahme und Neustart, Wahl der Release-Datei, Art der Installation |
| `cargo run --manifest-path src-tauri/Cargo.toml --example side-probe -- <Datenbank-Kopie> <Session-ID> "<Frage>" [--twice]` | stellt eine Nebenfrage an eine Session mit denselben Argumenten wie die App und druckt Antwort, Züge, Eingabe-Token samt Anteil aus dem Cache, Zeilen und Größe des Session-Transkripts vorher und nachher und neue Dateien im Projektordner der Kommandozeile; `--twice` fragt zweimal; nur Betriebsart Claude; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example mcp-probe -- <Konfigurationsdatei> \| <URL> <Schlüssel> [list \| call <Name> <JSON>] [--negative]` | spricht gegen den MCP-Zugang der laufenden App: `initialize`, `notifications/initialized`, dann `tools/list` oder `tools/call`, druckt Status, Köpfe und Körper; `--negative` prüft zusätzlich die Fehlfälle (ohne/falscher Schlüssel 401, falscher Host 403, GET/OPTIONS 405, text/plain 415, 2 MiB 413, nie `Access-Control-*`). Die Konfigurationsdatei schreibt der Verwalter beim Agenten-Start nach `%USERPROFILE%\.verwalter\mcp\<Session-ID>.json` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example retro-probe -- <Datenbank-Kopie> [<Session-ID> [--werkzeuge <Ordner> [--haiku] [--sessions <Nr>,<Nr>,…]]]` | ohne Session-ID: alle aktiven Sessions (`<id> · #<Nr> · <Name> · <Ordner>`); mit: `session-<N>.md` so, wie die Retro es schreibt, danach die Hook-Sperren mit Grund; mit `--werkzeuge`: stattdessen `spur-<N>.md`, `skripte\` und `werkzeuge.md` (Teil A) für alle aktiven Sessions des Vorhabens der Session in den Ordner, ohne Modell; mit `--haiku` zusätzlich Teil B (ein Haiku-Aufruf je Session, druckt `#<N>: ok` oder den Fehler), `--sessions` begrenzt auf diese Session-Nummern; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example retro-probe --verbrauch` | schreibt `verbrauch-<N>.md` und `verbrauch.md` für aktive Sessions des Vorhabens; nur gegen eine Datenbank-Kopie |
| `cargo run --manifest-path src-tauri/Cargo.toml --example artifacts-probe -- <Datenbank-Kopie> <Session-ID>` | druckt die Artefakt-Liste des Vorhabens der Session wie der Reiter „Artefakte“ sie bekommt: je Artefakt Name, Typ, Größe, Ansicht oder Rest-Karte, Titel, anlegende und zuletzt schreibende Session; danach die Einträge des Ordners, die als Zubehör oder versteckt fehlen; auch für beendete Sessions; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --release --manifest-path src-tauri/Cargo.toml --example parakeet-probe -- download <Ordner> [--cancel-after <Sekunden>] \| ready <Ordner> \| recognize <Ordner> <WAV> [--reference "<Text>"]` | prüft das Diktat über dieselben Bausteine wie die App: lädt den Modellsatz mit Prüfsumme in einen Ordner (fertige Dateien werden übersprungen, `--cancel-after` bricht nach der Zeit ab, ein Altmodell `ggml-small-q5_1.bin` im Eltern-Ordner wird danach gelöscht), sagt, ob der Satz vollständig ist, oder erkennt eine WAV-Aufnahme und druckt Ladezeit, Erkennungszeit, Echtzeitfaktor, Text und mit `--reference` die Wortfehlerrate |
| `cargo run --manifest-path src-tauri/Cargo.toml --example implementation-probe -- <Datenbank-Kopie> create <Session-ID> <JSON-Datei> \| show <ID> \| report <ID> \| complete <ID> <Station-ID> "<Ergebnis>" [--fix] \| set-phases <ID> <JSON-Datei>` | legt eine Umsetzung aus der Eingabe von `implementation_create` an, zeigt sie, druckt den Lagebericht, meldet eine Station fertig (`--fix` mit `fix_needed`) und sagt, welche Stationen danach starten, oder spielt eine Änderung von `implementation_set_phases` ein und druckt Unterschiede sowie die Stationen vorher und nachher — ohne etwas zu starten; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example report-probe -- <Datenbank-Kopie> <Umsetzungs-ID> raw <Phasen-Key> \| <Datenbank-Kopie> <Umsetzungs-ID> tidy <Phasen-Key> [--haiku] \| <Datenbank-Kopie> [<Umsetzungs-ID>] anchor <Session-ID> \| <Datenbank-Kopie> <Umsetzungs-ID> view \| <Datenbank-Kopie> <Umsetzungs-ID> checks <Phasen-Key> \| <Datenbank-Kopie> <Umsetzungs-ID> gap <Station-ID>` | druckt mit `gap` den Hinweis, mit dem die Fertigmeldung der Station abgelehnt würde, oder `keine Lücke` (ohne das Merken, dass der Hinweis schon kam), mit `checks` die durchsuchten Ordner, die gefundenen Berichtsdateien, die Prüfwerte und die Lücken einer Phase, ohne zu speichern, mit `view` den ganzen Bericht wie `report_load` (Commits, Dateizahlen, Repositorys, Weg, Stopps mit abgeleitet/außen, Code-Blöcke mit ausgelassenen Zeilen und Frische, Review-Abschnitt; Dauer auf stderr), sonst die Rohfassung des Review-Berichts einer Phase, die Eingabe der Haiku-Ordnung (mit `--haiku` ein echter Aufruf samt Antwort und Prüfergebnis, ohne zu speichern) bzw. den Ort, den ein `report_note` ohne `at` für die Session jetzt bekäme (mit `<at>` dahinter: den Ort dieses `at`, aufgelöst wie im Werkzeug), oder den Fehlersatz; nie gegen `%USERPROFILE%\.verwalter\verwalter.db` |
| `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- scan <Vault-Ordner> <Index-Datei>` | gleicht einen Vault-Ordner mit einer eigenen Index-Datei ab und druckt `gesehen · gelesen · entfernt · übersprungen · ms`; ein zweiter Lauf ohne Änderung meldet `gelesen 0`; nie mit einer Datei im Datenordner der App |
| `cargo run --manifest-path src-tauri/Cargo.toml --example station-hooks-probe -- <Repo-Ordner> <start\|gate\|abschluss> [--stage <Stufe>] [--var k=v …] [--source <Quelle>] [--result <Text>] [--bericht-datei <Datei>] [--dry] [--nur <Schrittname>]` | liest `<Repo-Ordner>/.verwalter/stationen.json` und druckt für den Hook-Punkt den Ausgabe-Block der Stations-Skripte, dann `failed=<bool>`, `bericht_steps=` und je Schritt eine Zeile (Ergebnis, Dauer, Zeichen, Grund); ein ungültiges Manifest erscheint als Hinweis im Block. `--dry` druckt je Schritt nur den aufgelösten Aufruf (argv bzw. `server.tool` mit Argumenten) und führt nichts aus; ohne `--dry` laufen die Programme und rufen echte MCP-Server — Schreib-Werkzeuge nur mit `--dry`; ohne Datenbank. `cargo run … --example station-hooks-probe -- stats <Datenbank-Kopie> [--tage <n>]` druckt das Laufprotokoll je Repo · Hook · Schritt (Läufe, gescheitert, übersprungen, Median-Dauer, letzter Lauf); öffnet die Datei wie die App (mit Migrationen) — nur gegen eine Kopie |
| `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- artifacts <Index-Datei>` | druckt je Artefakt der Probe-Index-Datei `<pfad> · <art> · <titel> · <tags> · <n> Dateien · <n> Abschnitte` (schreibgeschützt geöffnet) |
| `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- search <Index-Datei> "<Begriff>"` | druckt die Textausgabe von `vault_search` gegen eine Probe-Index-Datei (Kopfzeile `Treffer: <n> von <total>`, dann je Treffer eine Zeile mit ` · <group>/<subgroup>` am Ende; schreibgeschützt geöffnet) |
| `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- skeleton <Ordner>` | schreibt das Grundgerüst wie die App (bei einer Bibliothek nach `_vault\`, sonst in den Ordner) und druckt `ok` oder den Fehlersatz; nur gegen einen Probe-Ordner, nie gegen die echte Bibliothek |
| `cargo run --manifest-path src-tauri/Cargo.toml --example vault-probe -- tree <Ordner> <Index-Datei> \| read <Ordner> <Pfad> \| write <Ordner> <Pfad> <Textdatei> [<hash>\|neu] [--force] \| allowed <Ordner> <Pfad> \| delete <Ordner> <Pfad> <Papierkorb> [<claude-Ordner>] \| restore <Ordner> <Papierkorb> <Eintrag>` | fährt das Bearbeiten der Bibliothek ohne App und ohne Spiegeln: Baum aus der Probe-Index-Datei (nach `scan`), Zeilenende, BOM, Hash und Zeilenzahl, Speichern (`Saved`, `Changed`, `Exists`), Schreibgrenze (`ja` oder der Satz), Löschen in einen eigenen Papierkorb-Ordner samt Kopie im claude-Ordner, Zurückholen; `write`, `delete` und `restore` schreiben in `<Ordner>`, also nur gegen eine Kopie der Bibliothek |
| `VERWALTER_RETENTION_NOW_OFFSET_DAYS` (Umgebungsvariable, nur Debug-Bau) | verschiebt für die Aufbewahrung „jetzt“ um so viele ganze Tage in die Zukunft, damit sich die Frist prüfen lässt; in einem Release wirkungslos. 🔴 `pnpm tauri dev` arbeitet auf dem echten Datenordner: bei eingeschaltetem „Löschen nach Frist“ löscht der Lauf echte archivierte Vorhaben unwiderruflich — nur mit ausdrücklicher Freigabe des Benutzers |
| `VERWALTER_APP_VERSION` (Umgebungsvariable, nur `pnpm tauri dev`) | ersetzt die laufende Version für den Vergleich mit den GitHub-Releases (z. B. `0.0.1`), damit „Update verfügbar“ im Dev-Lauf erscheint; in einem Release wirkungslos |
| `pnpm tauri build` | NSIS-Installer unter `src-tauri/target/release/bundle/nsis/`, lose exe unter `src-tauri/target/release/verwalter.exe` |
| `pnpm tauri build --no-bundle` | nur die lose exe, ohne Installer |
| `VERWALTER_IDLE_SECONDS` (Umgebungsvariable) | Sekunden, nach denen der Agent einer ruhenden Session beendet wird (Standard 1800); der nächste Klick auf Senden startet ihn neu; eine Session mit laufendem Hintergrundprozess oder Subagent gilt nicht als ruhend |
| `VERWALTER_LMSTUDIO_URL` (Umgebungsvariable) | Adresse des lokalen Servers von LM Studio für die Betriebsart „Claude Code + LM Studio“ (Standard `http://localhost:1234`) |
| `VERWALTER_BASH_PATH` (Umgebungsvariable) | Pfad zu `bash.exe` von Git für den Agenten der Betriebsart „Autark“, falls Git nicht unter `C:\Program Files\Git` liegt |
| `VERWALTER_BRAVE_API_KEY` (Umgebungsvariable) | Schlüssel der Brave Search API für die Websuche des Agenten in der Betriebsart „Autark“; ohne ihn sucht der Agent nicht im Web. Muss beim Start des Verwalters gesetzt sein. |
| `VERWALTER_CODEX_PATH` (Umgebungsvariable) | Pfad zu `codex.exe` für die Betriebsart „Codex“, falls sie weder im `PATH` noch in der jüngsten VS-Code-Erweiterung von Codex liegt |
| `VITE_VERWALTER_CHAT_PAGE_SIZE` (Umgebungsvariable, nur `pnpm tauri dev`) | Seitengröße beim Nachladen des Verlaufs (1–500, Standard 200); klein gesetzt lässt sich das Nachladen beim Hochscrollen mit kurzen Verläufen prüfen |

Die Prüfkette im Einzelnen und ihre Reihenfolge: [docs/conventions/linting.md](docs/conventions/linting.md).

## Dokumentation

| Datei | Inhalt |
|---|---|
| [docs/PROJECT.md](docs/PROJECT.md) | Ziel, Scope, Nicht-Ziele, Constraints, Meilensteine, offene Fragen |
| [docs/konzept-vault.md](docs/konzept-vault.md) | Konzept Developer Vault und Zusammenarbeit der Sessions, Bestand und Schnitt der Folgepläne |
| [docs/code-map.md](docs/code-map.md) | Feature → Ordner |
| [docs/glossary.md](docs/glossary.md) | Verbindliches Vokabular |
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
6. **Ein vollständig abgeschlossener Plan endet mit einem Versions-Tag** — beim Archivieren Version in den drei Dateien anheben, `chore(release)`-Commit, Tag `vX.Y.Z` setzen und pushen; der Tag baut das Release. Ablauf und Versionsregel: [docs/conventions/releases.md](docs/conventions/releases.md).
