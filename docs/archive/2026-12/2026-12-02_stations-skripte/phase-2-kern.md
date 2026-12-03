# Phase 2 — Kern: Manifest, Platzhalter, Ausführung, Probe

Rating: heikel (Prozesse mit Zeitlimit, Eingaben aus dem Repo, keine Shell-Einschleusung) · Modell: opusplan

## Kontext

- `README.md` dieses Plans → „Kontrakt“ vollständig (Manifest, Platzhalter, Umgebung, Ausgabe-Block) und „Von mir gesetzt“.
- `docs/conventions/rust.md`, `docs/conventions/linting.md`, `docs/code-map.md` (Kopf: Namensschema `src-tauri/src/<x>/`).
- Wiederverwenden, nicht kopieren:
  - `src-tauri/src/standalone/tools/shell.rs`: `wait_for(&mut Child, Duration, &AtomicBool) -> Waited` (~252), `Waited` (~47) — beendet bei Zeitlimit den ganzen Prozessbaum.
  - `src-tauri/src/processes/mod.rs`: `hide_console` (~7).
  - Vorbild für Start, Leser-Threads und Auswertung: `run_hook` in `src-tauri/src/standalone/hooks.rs` (~236) samt `spawn_reader`/`collect` (dort privat; eigene kleine Leser im neuen Modul schreiben, `hooks.rs` nicht ändern).
  - `src-tauri/src/standalone/mcp/config.rs`: `load(home, cwd, mcp_config_files, settings_files) -> Vec<ServerConfig>` (~86), `disabled(cwd)` (~341), `switched_off` (~316).
  - `src-tauri/src/standalone/mcp/client.rs`: `McpClient::connect_in(&ServerConfig, Option<&Path>, &AtomicBool)` (~74), `call(tool, &Value, &AtomicBool) -> Result<(String, bool), String>` (~113, `bool` = `isError`), `close` (~129).
  - Ein vorhandenes Probe-Beispiel als Muster für Argumente und Ausgabe: `src-tauri/examples/mcp-probe.rs`.
- Fehlerklassen (Vault):
  - `werkzeuge/bash-shell.md` → „Backticks in einem `bash -c "…"`“: Programme nie über eine Shell starten; Platzhalter nur als ganze argv-Elemente einsetzen. Prüfen per Probe mit `bericht`-Ersatz, der `` `whoami` `` und `"; echo x` enthält — er muss wörtlich beim Programm ankommen.
  - `werkzeuge/bash-shell.md` → „Regex-Ersetzung in einer CRLF-Datei“: Manifest mit CRLF-Zeilenenden muss gelesen werden (serde_json tut das; in der Probe mit einer CRLF-Datei belegen).
  - `werkzeuge/bash-shell.md` → „Filter-Pipe verfälscht den Exit-Code“: Erfolg nur aus dem Exit-Code des Kindprozesses lesen, nie aus der Ausgabe.
  - `sprachen/python.md` → „`python -I` bricht eigene Hilfsskripte“ / Kodierung: `PYTHONUTF8=1` setzen, Ausgabe verlustfrei als UTF-8 lesen (`from_utf8_lossy`); in der Probe ein Python-Skript mit „Größe“ ausgeben lassen.

## AK

- [x] Neues Modul `src-tauri/src/station_hooks/` mit `mod.rs`, `manifest.rs`, `placeholders.rs`, `run.rs`, `mcp_step.rs`; in `lib.rs` (bzw. dort, wo die Module stehen) eingetragen.
- [x] `manifest::load(repo: &Path) -> Result<Option<Manifest>, String>`: keine Datei → `Ok(None)`; jede Regel aus dem Kontrakt geprüft; Fehlersatz nennt Hook-Punkt, Schritt-Name bzw. -Nummer und Feld. `#[serde(deny_unknown_fields)]` auf allen Strukturen.
- [x] `placeholders`: Platzhalter-Liste aus dem Kontrakt; unbekannter Name → Manifest-Fehler beim Laden (nicht erst beim Lauf); `{result}`/`{bericht}` außerhalb von `abschluss` → Manifest-Fehler; `{{`/`}}` → wörtliche Klammer; fehlender Wert → Schritt `Übersprungen("{vars.task} fehlt")`. Ersetzung rekursiv über alle Strings in `mcp.arguments`. `{skill:<name>}`: Name gegen die Regel aus dem Kontrakt beim Laden geprüft; Auflösung beim Lauf (Repo-Skills vor Benutzer-Skills, Benutzerordner per `dirs`/`home_dir` wie in `standalone/mcp/config.rs`), fehlender Ordner → `Gescheitert("Skill <name> nicht gefunden")`. Probe-Lauf (f): ein `run`-Schritt `["bash","{skill:probe-skill}/hallo.sh"]` mit einem Skill-Ordner im Test-Repo unter `.claude/skills/probe-skill/` druckt die Skript-Ausgabe; mit `--dry` steht der aufgelöste Pfad da.
- [x] `run`: `Command::new(argv[0]).args(&argv[1..])`, Arbeitsordner Haupt-Checkout, Umgebung laut Kontrakt, stdin leer, `hide_console`, Zeitlimit über `shell::wait_for`; Ergebnis `Ok(stdout)` bei Exit 0, sonst `Gescheitert("Exit <n>" | "Zeitlimit <s> s" | "startet nicht: <Fehler>", stderr-Ende 20 Zeilen)`.
- [x] `mcp_step`: Server aus `config::load(home, repo, &[], &[repo/.claude/settings.json, repo/.claude/settings.local.json])` per Name; unbekannt → `Gescheitert("Server <name> nicht eingerichtet")`, ausgeschaltet (`disabled`/`switched_off`) → `Gescheitert("Server <name> ist ausgeschaltet")`; eine Verbindung je Server und Hook-Lauf, nach dem Lauf `close`; `isError` = gescheitert mit dem Text als Grund.
- [x] Öffentliche Funktion `run_hook(point: HookPoint, context: &HookContext) -> HookReport` mit `HookPoint { Start, Gate, Abschluss }`, `HookContext { repos: Vec<(String /*Name*/, PathBuf /*Haupt-Checkout*/)>, workspace, source, implementation, phase_key, phase_title, stage, vars: BTreeMap (Phase über Umsetzung gemischt), result: Option<String>, bericht: Option<String> }`, `HookReport { text: String /*Ausgabe-Block, leer wenn kein Schritt lief*/, failed: bool, bericht_steps: Vec<String>, runs: Vec<StepRun> }` mit `StepRun { repo, step, outcome: Ok|Failed|Skipped, reason: Option<String> (≤200 Zeichen), duration_ms: u64, output_chars: usize }` je ausgeführtem oder übersprungenem Schritt (Grundlage des Laufprotokolls in Phase 3). `bericht_steps` = Namen der `abschluss`-Schritte, die `{bericht}` enthalten und zur Stufe passen (für Phase 3).
- [x] Ausgabe-Block genau im Format des Kontrakts, Kürzung je Schritt (`max_chars`) und gesamt (30000).
- [x] Probe `src-tauri/examples/station-hooks-probe.rs`: `-- <Repo-Ordner> <start|gate|abschluss> [--stage <s>] [--var k=v …] [--source <s>] [--bericht-datei <Datei>] [--dry] [--nur <Schrittname>]`; `--dry` druckt je Schritt die aufgelösten argv bzw. `server.tool` + Argumente, ohne etwas auszuführen; sonst druckt sie den Ausgabe-Block und `failed=<bool>`. Probe-Läufe belegen: (a) Manifest mit unbekanntem Feld → Fehlersatz; (b) `run`-Schritt mit Zeitlimit 2 s auf `powershell -NoProfile -Command Start-Sleep 5` → „Zeitlimit 2 s“, kein Prozess bleibt übrig (`Get-Process powershell` vorher/nachher); (c) Einschleus-Test aus „Fehlerklassen“; (d) Umlaute aus Python; (e) `--dry` gegen ein MCP-Beispiel.
- [x] `scripts/check.ps1` grün.

## Checkliste

- [x] Modul und Typen anlegen; Manifest-Prüfung; Platzhalter.
- [x] `run.rs`, `mcp_step.rs`, `run_hook` mit Kürzung.
- [x] Probe schreiben und die sechs Läufe (a)–(f) fahren; Ausgaben im Report-Back zitieren (je höchstens 10 Zeilen). Test-Manifeste nur im Scratchpad anlegen, nie im Repo.
- [x] Doc: `docs/code-map.md` Zeile „Stations-Skripte“ → `src-tauri/src/station_hooks/`; `AGENTS.md` Befehlstabelle: Zeile für `station-hooks-probe` (Aufruf, was sie druckt, `--dry` führt nichts aus, ohne `--dry` ruft sie echte MCP-Server — Schreib-Werkzeuge nur mit `--dry`).
- [x] Commit.

## Report-Back

Status: complete. `pnpm check` (Format, Clippy `-D warnings`, Build) grün; keine automatisierten Tests (Profil private).

Umgesetzt: `src-tauri/src/station_hooks/` (`mod`, `manifest`, `placeholders`, `run`, `mcp_step`), `lib.rs`, Probe `station-hooks-probe`, `AGENTS.md`-Befehlszeile, `docs/code-map.md`-Zeile.

Probe-Läufe (Testrepo im Scratchpad, Manifest mit CRLF):
- (a) `gate · Schritt 2 („Kaputt“): unknown field `timeoutt_s`, expected one of `name`, `run`, `mcp`, `stages`, `timeout_s`, `max_chars`` — als Hinweis im Block, `failed=false`.
- (b) `## probe-repo · Zeitlimit — gescheitert: Zeitlimit 2 s`, 2380 ms; `Get-Process powershell` vorher 1, nachher 1.
- (c) `bericht` mit `` `whoami` `` und `"; echo x $(id) {vars.task}` kam wörtlich beim Python-Programm an (`Fertig `whoami` und "; echo x $(id) {vars.task}`); der Wert wird nicht erneut als Platzhalter gelesen.
- (d) `Größe und Übermaß: äöüß` aus Python unversehrt.
- (e) `--dry`: `manager.get_work_item {"ref":"GYMID-1","nested":{"list":["Umsetzung","a{b}"]}}`; ohne `--var task`: `übersprungen: {vars.task} fehlt`; `{{b}}` wird `{b}`.
- (f) `["bash","{skill:probe-skill}/hallo.sh"]` druckt `hallo aus dem Skill`; `--dry` zeigt den aufgelösten Pfad; unbekannter Skill: `gescheitert: Skill gibt-es-nicht nicht gefunden`.

Entscheidungen / Abweichungen:
- Zusätzlich zum Plan: `run_hook_with(point, context, &RunOptions { dry, only })` (Probe nutzt es; `run_hook` ruft es mit Vorgaben); Probe-Option `--result`.
- `bash` als Programm startet unter Windows Git Bash (`shell::bash_path`), nicht die WSL-`bash.exe` aus System32, die Windows-Pfade nicht kennt.
- Ein ungültiges Manifest erscheint als Zeile `## <repo> — Manifest ungültig: …` im Block (`text` ist dann nicht leer, `failed` bleibt `false`).
- Kürzung: `… gekürzt (<n> Zeichen)` nennt die abgeschnittenen Zeichen, nicht die Gesamtlänge.
- `bericht_steps` enthält den reinen Schrittnamen (ohne Repo) und wird bei jedem Hook-Punkt berechnet.
- Nach Prozessende wartet der Leser höchstens 2 s auf den Rest der Ausgabe (hält ein abgespaltener Enkel die Leitung offen).

Unsicherste Stelle: `mcp_step.rs` (`connect`/`call`) lief in keiner Probe gegen einen echten Server, nur `--dry`; die Fehlertexte „nicht eingerichtet“/„ausgeschaltet“ sind ungeprüft. Check: Probe ohne `--dry` mit einem Schritt gegen einen lesenden Server (z. B. `get_work_item`) und einem unbekannten Servernamen.
