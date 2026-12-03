# Speicheranzeige unter Linux

Die Speicher-Kachel fehlt unter Linux, weil der Core dort nicht misst (`MemoryService::start` ist außerhalb von Windows leer). Dieser Plan ergänzt die Messung, das Speicher-Fenster und das Beenden ganzer Prozessbäume unter Linux.

| Phase | Inhalt | Stufe | Status |
|---|---|---|---|
| 1 | Messung, Kachel und Texte | standard | complete |
| 2 | Prozessliste, Waisen und Beenden von Prozessbäumen, Doku, Release | heikel | complete |

Nicht gleichzeitig mit `docs/planning/2026-12-03_stations-stufe/` im selben Arbeitsbaum umsetzen.

## Entscheidungen

Vom Benutzer: Linux misst belegten RAM plus Swap (Vorschlag im Chat, mit „Bitte planen“ angenommen), Speicher-Fenster inklusive.

Von mir gesetzt:

- **Grenze = RAM + Swap, belegt = (`MemTotal` − `MemAvailable`) + (`SwapTotal` − `SwapFree`)**, Schwellen 85 % und 92 % wie unter Windows. Verworfen: `Committed_AS`/`CommitLimit`, weil Linux in der Standardeinstellung mehr zusagt, als da ist, und die Grenze nicht durchsetzt.
- **Verbrauch je Prozess = `RssAnon` + `VmSwap`** aus `/proc/<pid>/status`. Verworfen: PSS aus `smaps_rollup`, genauer, aber deutlich langsamer und nur für eigene Prozesse lesbar.
- **Waise unter Linux** = Claude- oder Codex-Kommandozeile mit der Umgebungsvariable `VERWALTER_AGENT`, deren Elternprozess PID 1 oder `systemd` ist. Die Windows-Regel „Elternprozess existiert nicht mehr“ greift nicht, weil Linux verwaiste Prozesse sofort umhängt. Die Variable verhindert, dass ein selbst eingerichteter Claude-Dienst des Benutzers als Waise mit Beenden-Knopf erscheint.
- **`kill_process_tree` funktioniert unter Linux** (Nebenbefund): heute ruft es `taskkill` auf und bewirkt dort nichts; Hilfsprozesse überleben „Agent beenden“ und abgelaufene Befehle. Ohne diese Reparatur wäre „Waise beenden“ ein Knopf ohne Wirkung.
- **Keine Fremdbibliothek** wie `sysinfo`; `libc` (schon in `Cargo.lock`) wird direkte Abhängigkeit nur für Linux.
- **Nicht enthalten:** macOS (Kachel bleibt dort leer) und ein Linux-Gegenstück zum Job Object (Agenten enden mit einem abgestürzten Verwalter). `PR_SET_PDEATHSIG` scheidet aus: das Signal kommt schon, wenn der startende *Thread* endet, und träfe laufende Agenten.

## Risiken

- 🟡 Ab 85 % gilt jetzt auch unter Linux die halbe Ruhefrist: ruhende Agenten enden nach 15 statt 30 Minuten. Die Session bleibt und läuft bei der nächsten Nachricht wieder an.
- 🟡 Auf Systemen mit zram (komprimierter Swap im RAM, z. B. Fedora) liegt die Grenze höher als der echte Platz; die Prozentzahl fällt dort zu niedrig aus. Check am Linux-Rechner: `swapon --show`, Name beginnt mit `/dev/zram`.
- 🟡 Der Prozessname der Claude-Kommandozeile unter Linux ist nicht am Gerät geprüft; deshalb vergleicht die Regel mehrere Quellen (Phase 2). Check am Linux-Rechner bei laufender Session: `ps -eo pid,ppid,comm,args | grep -E 'claude|codex'`.
- 🟡 Auf dem Windows-Rechner ist kein Linux-Lauf möglich (kein WSL, kein Docker). Belegt wird per Kompilier-Check; das Laufverhalten zeigt erst das Release auf dem Linux-Rechner.

## Finale Akzeptanzkriterien

1. Unter Linux erscheint bei eingeschalteter Speicheranzeige spätestens beim ersten Messwert (nach 5 s) die Kachel; die Prozentzahl folgt der Formel oben.
2. Das Speicher-Fenster zeigt unter Linux Sessions samt Hilfsprozessen, Verwalter, andere Programme und Waisen; die Zeile „Zugesagt, noch nicht belegt“ fehlt, kein Text spricht dort von Zusage oder Windows.
3. Unter Linux endet mit `kill_process_tree` der ganze Baum eines eigenen Kindprozesses; eine inzwischen neu vergebene PID wird nie getroffen.
4. Unter Windows bleiben Messwerte, Waisen-Regel und Beenden unverändert; einzige sichtbare Änderung: „Windows und weitere Programme“ heißt „System und weitere Programme“.
5. `scripts/check.ps1` ist grün, der CI-Job `compile (ubuntu-latest)` ebenso (Stand vor dem Plan: grün).

## Kompilier-Check für Linux (beide Phasen)

Das ganze Projekt lässt sich unter Windows nicht für Linux prüfen (GTK fehlt). Die Linux-Dateien aber schon: einmalig `rustup target add x86_64-unknown-linux-gnu`, dann im Scratchpad ein kleines Bibliotheks-Crate (Edition 2024, Abhängigkeiten `libc`, `serde`, `ts-rs =12.0.1`) anlegen, das die betroffenen Module per `#[path = "<absoluter Pfad>"]` einbindet, und `cargo clippy --target x86_64-unknown-linux-gnu -- -D warnings` darin ausführen. Was an Tauri hängt (`MemoryService`), prüft erst die CI nach dem Push.

## Phase 1 — Messung, Kachel und Texte

**Kontext:** `docs/conventions/rust.md`, `docs/conventions/typescript.md`; `src-tauri/src/memory/{mod,model,system}.rs`, `src-tauri/examples/memory-probe.rs`; `src/features/memory/{MemoryPlacementBar,MemoryOwnersBar}.tsx`, `src/features/memory/memoryTexts.ts`, `src/features/usage/SidebarTiles.tsx` (`MemoryTile`). Fehlerklassen geprüft (`systeme/linux.md`, `frameworks/react.md`): keine einschlägig; für Rust gibt es im Vault keine Datei.

**Akzeptanzkriterien:** finale AK 1 am Code belegt; AK 2 für die Texte; Linux-Clippy im Scratchpad-Crate und `scripts/check.ps1` grün.

- [x] `memory/model.rs`: `MemorySnapshot` bekommt `counts_reserved: bool` („Reserviertes zählt mit: Windows ja, Linux nein“). `pnpm bindings`.
- [x] Neues Modul `memory/snapshot.rs`: `struct Reading { commit_bytes, limit_bytes, ram_used_bytes, ram_total_bytes, swap_used_bytes: u64, swap_measured, counts_reserved: bool }` und `pub fn build(reading: Reading) -> Option<MemorySnapshot>`. Dorthin wandern aus `system.rs` unverändert die Rechnung für Prozent (samt Schutz vor Grenze 0), Stufe, `VERWALTER_IDLE_SECONDS`/`idle_minutes` und `measured_at`. `system.rs` liefert nur noch die Messwerte mit `counts_reserved: true`.
- [x] Neue Datei `memory/system_linux.rs` mit derselben Schnittstelle wie `system.rs` (`Sampler::new()`, `snapshot(&mut self) -> Option<MemorySnapshot>`): liest `/proc/meminfo` (Werte in kB × 1024), rechnet nach der Formel oben, `swap_measured: true`, `counts_reserved: false`. Fehlt `MemTotal` oder `MemAvailable`, ist das Ergebnis `None`; fehlende Swap-Zeilen zählen als 0.
- [x] `memory/mod.rs`: unter Linux `#[cfg(target_os = "linux")] #[path = "system_linux.rs"] mod system;`. Messdienst (`start`, `update`, `SAMPLE_INTERVAL`, zugehörige Importe) von `cfg(windows)` auf `cfg(any(windows, target_os = "linux"))` erweitern, die leere Fassung gilt nur noch für den Rest. `details`, `is_current_orphan` und `probe_once` bleiben bis Phase 2 reine Windows-Funktionen.
- [x] `MemoryTile`: bei `countsReserved === false` lautet der Tooltip `Speicher: <x> von <y> belegt (RAM + Auslagerung) — Klick für Details`, sonst wie bisher.
- [x] `MemoryPlacementBar`: bei `countsReserved === false` entfallen Balkenabschnitt, Legendenzeile samt Info-Knopf und der Teil im `aria-label` zu `PLACEMENT_RESERVED`.
- [x] `MemoryOwnersBar`: neue Eigenschaft `countsReserved: boolean` (aus `MemoryPopover`, `details.snapshot.countsReserved`); Text `… % der Zusage` bzw. `… % des belegten Speichers`.
- [x] `memoryTexts.ts`: `OWNER_REST = 'System und weitere Programme'`, `OWNER_REST_SHORT = 'System u. a.'`.
- [x] `scripts/check.ps1` grün, Commit.

## Phase 2 — Prozessliste, Waisen und Beenden

**Kontext:** Ergebnis von Phase 1; `docs/decisions/081-speicheranzeige-und-waisenschutz.md`; `src-tauri/src/memory/{mod,processes,job}.rs`, `src-tauri/src/processes/mod.rs`, `src-tauri/src/commands/memory.rs`, `src-tauri/src/agents/claude/process.rs` (`build_command`). Aufrufer von `kill_process_tree`, alle mit eigenem Kindprozess: `sessions/registry.rs` (`retire_process`), `standalone/tasks.rs`, `standalone/mcp/client.rs`, `standalone/tools/shell.rs`.

**Zweck des Vorhandenen:** `retire_process` schließt die Eingabe des Agenten und schießt 5 s später den ganzen Baum ab. Unter Windows hält das offene Handle die PID so lange frei; unter Linux kann sie nach dem Ende des Agenten neu vergeben sein. Deshalb die Eltern-Prüfung unten.

**Akzeptanzkriterien:** finale AK 2 bis 5.

### Prozessliste

- [x] `memory/processes.rs` bleibt der gemeinsame Teil (`ProcessRecord`, `details`, `collect_orphans`, `is_current_orphan`, `descendants`, `program_for_members`, `current_image`). Alles mit `windows_sys` (`list`, `process_metrics`, `OwnedHandle`, Konstanten) sowie `is_orphan_image` wandert in `memory/process_list.rs`.
- [x] Beide Plattform-Dateien bieten `list() -> Vec<ProcessRecord>` und `orphan_name(process, processes, by_pid) -> Option<String>`. Windows: bisherige Bedingungen aus `collect_orphans` (Elternprozess ungleich 0 und nicht mehr vorhanden) plus `is_orphan_image`; Name = `image`. `collect_orphans` prüft selbst nur noch `claimed` und setzt den Namen in `MemoryOrphan::image`.
- [x] Neue Datei `memory/process_list_linux.rs`, eingebunden per `#[path]` wie in Phase 1. `list` geht die Zahlen-Ordner unter `/proc` durch; ein zwischendurch verschwundener Prozess wird übersprungen:
  - `stat`: Name zwischen erster `(` und **letzter** `)` (Namen dürfen Leerzeichen und Klammern enthalten); danach an Leerzeichen trennen: Feld 1 = Eltern-PID, Feld 19 = Startzeit in Takten (von 0 gezählt).
  - `status`: `RssAnon` + `VmSwap` in kB; fehlen sie (Kernel-Threads), 0.
  - Startzeit in Millisekunden = `btime` aus `/proc/stat` × 1000 + Takte × 1000 / `sysconf(_SC_CLK_TCK)`. `btime` **einmal je App-Lauf** lesen (`OnceLock`): der Wert kann bei einer Uhrkorrektur springen, und „Waise beenden“ vergleicht die Startzeit auf die Millisekunde.
  - Name: endet er auf `MainThread` (Node benennt seinen Haupt-Thread um), gilt der Dateiname von `/proc/<pid>/exe`, falls lesbar.
- [x] `orphan_name` unter Linux, in dieser Reihenfolge (billig zuerst): Elternprozess hat PID 1 oder heißt `systemd`; `claude` oder `codex` ist gleich dem Prozessnamen oder dem Dateinamen eines der ersten beiden Einträge von `/proc/<pid>/cmdline`; `/proc/<pid>/environ` enthält einen Eintrag, der mit `VERWALTER_AGENT=` beginnt. Nicht lesbar = keine Waise. Ergebnis: `claude` bzw. `codex`.
- [x] `agents/claude/process.rs`, `build_command`: `.env("VERWALTER_AGENT", "1")` über eine Konstante `AGENT_VARIABLE` in `memory/mod.rs`. Der Codex-Prozess erbt sie über den Übersetzer.
- [x] `memory/mod.rs`: `details`, `is_current_orphan`, `probe_once` gelten für Windows und Linux; `examples/memory-probe.rs` ebenso.

### Beenden

- [x] `Cargo.toml`: `[target.'cfg(target_os = "linux")'.dependencies] libc = "0.2"`.
- [x] Neue Datei `processes/tree_linux.rs` mit `kill_tree(root: u32)`: PID 0, 1, die eigene und Werte über `i32::MAX` ablehnen (`kill(0)` und `kill(-1)` träfen ganze Gruppen). Dann von der Wurzel abwärts je Prozess erst `SIGSTOP`, danach seine Kinder aus `/proc/*/stat` sammeln, zuletzt allen `SIGKILL`. Das Anhalten verhindert, dass währenddessen neue Kinder entstehen.
- [x] `processes::kill_process_tree(pid)` unter Linux: nur wenn die Eltern-PID von `pid` laut `/proc/<pid>/stat` der eigene Prozess ist, dann `kill_tree`. Windows unverändert `taskkill`; übrige Systeme: kein Aufruf.
- [x] Neu `processes::kill_orphan_tree(pid)` ohne Eltern-Prüfung (Windows: derselbe `taskkill`); einziger Aufrufer `memory_kill_orphan`, direkt nach `is_current_orphan`.

### Doku und Abschluss

- [x] ADR `docs/decisions/085-speicheranzeige-linux.md` (083 ist für „Stufe je Station“ reserviert): Formel, Waisen-Regel, Abschuss mit Eltern-Prüfung, verworfene Wege aus „Von mir gesetzt“.
- [x] `docs/glossary.md` („Speicherzusage“, „Waise“), `docs/code-map.md` (Zeile „Speicherzusage und Prozessverbrauch“) und `docs/conventions/releases.md` (Satz zu `taskkill` unter Linux) nachziehen.
- [x] Linux-Clippy im Scratchpad-Crate und `scripts/check.ps1` grün, Commit, Push; CI-Job `compile (ubuntu-latest)` grün, **bevor** getaggt wird.
- [x] Plan archivieren, `STATE.md` nachziehen, Release nach `docs/conventions/releases.md` (Minor-Version).

## Summary

Abgeschlossen am 2026-12-03. Unter Linux misst der Core RAM plus Swap, das Speicher-Fenster listet Sessions, Verwalter, andere Programme und Waisen, und das Beenden nimmt den ganzen Prozessbaum mit. Die finalen Akzeptanzkriterien sind am Code abgeglichen; `scripts/check.ps1` und der CI-Job `compile (ubuntu-latest)` waren grün. Nichts davon ist auf einem Linux-Rechner gelaufen.

## Files touched

- `src-tauri/src/memory/`: `mod.rs`, `model.rs`, `snapshot.rs`, `system.rs`, `system_linux.rs`, `processes.rs`, `process_list.rs`, `process_list_linux.rs`
- `src-tauri/src/processes/`: `mod.rs`, `stat_linux.rs`, `tree_linux.rs`
- `src-tauri/src/commands/memory.rs`, `agents/claude/process.rs`, `Cargo.toml`, `examples/memory-probe.rs`
- `src/features/memory/`, `src/features/usage/SidebarTiles.tsx`
- ADR 085, `docs/glossary.md`, `docs/code-map.md`, `docs/conventions/releases.md`

## Commits

- `48c72e9` feat(memory): Speicher unter Linux messen
- `b5d6f7d` feat(memory): Speicher-Fenster und Baum-Abschuss unter Linux

## Deviations from plan

- Das Lesen von `/proc/<pid>/stat` liegt in `processes/stat_linux.rs`, weil Prozessliste und Baum-Abschuss es beide brauchen.
- `scripts/check.ps1` lief in Phase 2 mit `-SkipFormat`, weil beim Start fremde, nicht committete Dateien im Arbeitsbaum lagen; die Format-Prüfungen der Kette liefen grün.

## Follow-ups

- Am Linux-Rechner offen: die Checks aus „Risiken“ (zram, Prozessname der Claude-Kommandozeile) und ein echter Lauf von „Agent beenden“ und „Waise beenden“.
