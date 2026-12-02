# Speicheranzeige, Session-Übersicht und Schutz vor verwaisten Agenten

Am 2026-12-02 um 11:11 ist der Verwalter abgestürzt, weil die Speicherzusage von Windows (RAM plus Auslagerungsdatei) voll war; neue Prozesse und Git-Befehle scheiterten. Treiber waren die Agenten selbst: rund 450–650 MB je laufender Session samt Hilfsprozessen, dazu eine verwaiste Claude-Kommandozeile mit 3,5 GB, die zu keinem Verwalter-Fenster mehr gehörte. Dieser Plan macht den Speicher sichtbar und steuert gegen: eine Speicher-Kachel in der Seitenleiste mit Detail-Fenster („Wer belegt“, „Wo es liegt“, Sessions mit Beenden, größte fremde Programme), eine Warnleiste ab 92 %, kürzere Ruhefrist für Agenten ab 85 %, ein Job Object, das Agenten beim Ende des Verwalters mitnimmt, und eine Session-Übersicht mit Kosten, Tempo, Kontext und Kontingent-Anteil je Vorhaben samt Prognose bis zum Reset. Beide Kacheln sind optional und standardmäßig aus; die kürzere Ruhefrist und das Job Object wirken immer.

## Overview

| Phase | Thema | Rating | Status |
|---|---|---|---|
| 1 | Speichermessung im Core: Zusage, Prozessbäume der Sessions, Waisen, fremde Programme ([phase-1-messung.md](phase-1-messung.md)) | heikel | complete |
| 2 | Job Object, Agent beenden, Waise beenden, Ruhefrist ab Gelb ([phase-2-job-object-beenden.md](phase-2-job-object-beenden.md)) | heikel | complete |
| 3 | Session-Übersicht im Core: Kosten, Tempo, Anteil, beendete Sessions, Prognose ([phase-3-uebersicht-core.md](phase-3-uebersicht-core.md)) | standard | complete |
| 4 | Beide Schalter (Core und Einstellungen), Kachel-Leiste mit Tacho und RAM-Riegel, Warnleiste ([phase-4-kacheln.md](phase-4-kacheln.md)) | standard | complete |
| 5 | Oberfläche: Speicher-Fenster ([phase-5-speicher-fenster.md](phase-5-speicher-fenster.md)) | standard | complete |
| 6 | Oberfläche: Sessions-Fenster ([phase-6-sessions-fenster.md](phase-6-sessions-fenster.md)) | standard | complete |

**Reihenfolge:** 1 → 2 → 4 → 5 → 3 → 6. Der Plan „Verbrauchsbeleg“ ist umgesetzt und archiviert (`docs/archive/2026-12/2026-12-01_verbrauchsbeleg/`); Phase 3 und 6 lesen `consumption_summaries` (Kosten je Session) und `quota_samples` (Kontingent-Verlauf) aus dessen Migration 026 und `QuotaWindow.usd_per_percent` aus dessen Phase 9. Der Speicher ist das akute Problem, deshalb kommen die Speicher-Phasen zuerst. Phase 4 baut die Kachel-Leiste so, dass die Session-Kachel in Phase 6 nur noch eingehängt wird.

## Entwurf

- Entwurf, freigegeben am 2026-12-02: [artifacts/entwurf/entwurf-speicheranzeige.html](artifacts/entwurf/entwurf-speicheranzeige.html) — verbindlich für Phase 4, 5 und 6; Beschreibung in [artifacts/README.md](artifacts/README.md).

## Entscheidungen des Benutzers (2026-12-02)

- Speicheranzeige optional, Schalter in Einstellungen → App, Vorgabe aus.
- Gegensteuern nur mit Anzeige und Warnung, kein automatisches Beenden aktiver Agenten.
- Job Object gegen Waisen.
- Gemessen wird die Speicherzusage (Commit) gegen die Grenze von Windows; RAM, ausgelagert und nur zugesagt optisch getrennt.
- Gelb ab 85 %, Rot ab 92 %; bei Rot Warnleiste über der Session.
- Speicher-Fenster: Sessions samt Hilfsprozessen plus die fünf größten fremden Programme; Balken „Wer belegt“ nach Vorhaben gefärbt, Klick hebt das Vorhaben in der Liste hervor.
- Agent beenden aus der Liste; Rückfrage nur bei laufender Antwort oder Hintergrund-Aufgabe.
- Ab Gelb ruhende Agenten nach 15 statt 30 Minuten beenden, auch bei ausgeschalteter Anzeige.
- Eigener Schalter „Session-Übersicht“, Vorgabe aus. Sessions-Fenster zeigt je Session RAM, Kosten ($), Tempo ($/min), Kontext, Zwischenspeicher, Kontingent-Anteil, Modell, Denkstufe, Laufzeit; Beenden auch hier.
- Sessions je Vorhaben gruppiert: aktive zuerst, größter Verbraucher oben; darunter die heute beendeten gedämpft, ebenfalls größter Verbraucher oben; ausgelegt auf 30–50 Sessions je Vorhaben.
- Kontingent-Kachel als Tacho.
- Farblinien nie auf einer gerundeten Seite; dichte Listen mit Abstand und Zebra.

## Von mir gesetzt

- **Messung über `windows-sys`** (nur `cfg(windows)`), keine Fremdbibliothek wie `sysinfo`. Grund: drei Aufrufe genügen (`GetPerformanceInfo`, Toolhelp-Schnappschuss, `GetProcessMemoryInfo`); `sysinfo` misst Arbeitsspeicher statt Zusage.
- **Speicher eines Prozesses = `PrivateUsage`** (zugesagter privater Speicher) aus `PROCESS_MEMORY_COUNTERS_EX`. Grund: dieselbe Größe wie die Zusage, gegen die die Grenze gilt; was keinem Prozess gehört (Kernel, gemeinsame Seiten), steht als Rest.
- **Gruppenfarbe eines Vorhabens** = acht neue Tokens `--color-group-1` … `-8`, Index aus einem Hash der Vorhaben-ID. Grund: die App hat keine Vorhaben-Farbe; ein Hash bleibt stabil, wenn sich die Reihenfolge ändert. Zwei Vorhaben können dieselbe Farbe bekommen — der Name steht immer daneben.
- **Ausgelagert = Belegung der Auslagerungsdateien** über den Leistungszähler `\Paging File(_Total)\% Usage` mal Größe der Auslagerungsdateien (`CommitLimit − PhysicalTotal`). „Nur zugesagt“ = Zusage − im RAM − ausgelagert, nie negativ.
- **Messtakt:** Gesamtwerte alle 5 s, immer (auch bei ausgeschalteter Anzeige, weil die Ruhefrist davon abhängt). Prozessliste nur auf Abruf (`memory_details`), solange ein Fenster offen ist, alle 5 s. Ereignis `memory://changed` nur bei einer Änderung um mindestens 1 Prozentpunkt oder einem Wechsel der Stufe.
- **Waise** = Prozess `claude.exe` oder `codex.exe` (dazu `node.exe`, wenn ein Elternteil oder Kind im selben Baum `claude.exe` heißt), der in keinem Session-Baum liegt und dessen Elternprozess nicht mehr existiert. Grund: eine Claude-Kommandozeile in einem offenen Terminal hat einen lebenden Elternprozess und ist keine Waise, sondern ein fremdes Programm.
- **Fremde Programme** werden nach Programmname (`exe`) zusammengefasst, „n Prozesse“ als Zusatz; das Verwalter-Fenster (eigener Prozess samt WebView2-Kindern) ist eine eigene Zeile. Der Rest bis zur Zusage heißt „Windows und weitere Programme“.
- **Job Object je Kindprozess, nicht für den Verwalter selbst.** Grund: der Updater (`app_update/swap.rs`) muss das Ende des Verwalters überleben; ein Job um den eigenen Prozess risse ihn mit. Aufgenommen werden der Claude-Prozess und `codex app-server`; ihre Kinder erben die Mitgliedschaft.
- **Agent beenden = derselbe Weg wie die Ruhefrist** (`retire_idle_process`), danach Baum-Abschuss nach `KILL_GRACE`. Die Session bleibt, die nächste Nachricht startet den Agenten mit `--resume`. Waise beenden = Baum-Abschuss, nur wenn PID, Startzeit und Waisen-Eigenschaft beim Klick noch stimmen.
- **Ruhefrist ab Gelb = Hälfte der normalen Frist** (Standard 30 → 15 Min, `VERWALTER_IDLE_SECONDS` bleibt Grundlage). Stufe ohne Nachlauf: der Reaper liest bei jedem Durchlauf die aktuelle Stufe.
- **Warnleiste nur bei eingeschalteter Anzeige**, „Ausblenden“ gilt bis die Stufe Rot verlässt und wiederkommt.
- **Kontingent-Anteil einer Session** = Kosten der Session im laufenden 5-Stunden-Fenster ÷ `usd_per_percent` des Fensters; fehlt der Wert, Median der letzten 14 Fenster; fehlt auch der, steht „—“. Der Rest bis zum Kontingent-Stand heißt „Andere Geräte und claude.ai“.
- **Tempo** = Anstieg des Kontingents in Prozentpunkten je Minute über die letzten 15 Minuten aus `quota_samples`; Prognose = Stand + Tempo × Minuten bis zum Reset. „Reicht“ unter 85 %, „Wird knapp“ ab 85 %, „Läuft vor dem Reset ins Limit“ ab 100 %. Kosten-Tempo einer Session = Kosten der letzten 15 Minuten ÷ 15.
- **Beendete Sessions „heute“** = Sessions ohne laufenden Agenten mit letztem Aufruf seit 0:00 Ortszeit; fünf sichtbar, Rest hinter „n weitere beendete zeigen“.
- **Kein Handy-Layout**: die App hat keins; geprüft werden 860, 1366 und volle Breite.
- **ADR 081** „Speicheranzeige und Schutz vor verwaisten Agenten“ (Messgröße, Job Object je Kind, Waisen-Regel), angelegt in Phase 2. Nummer geprüft: höchste vorhandene 080 (Verbrauchsbeleg), in geparkten Plänen keine reserviert.

## Kontrakt

### Typen (Rust → TS über `pnpm bindings`, Modul `src-tauri/src/memory/model.rs`)

```rust
pub enum MemoryLevel { Ok, Caution, Critical }          // serde rename_all = "lowercase"
pub struct MemorySnapshot {
    pub commit_bytes: u64,        // CommitTotal × PageSize
    pub limit_bytes: u64,         // CommitLimit × PageSize
    pub ram_used_bytes: u64,      // (PhysicalTotal − PhysicalAvailable) × PageSize
    pub ram_total_bytes: u64,
    pub swap_used_bytes: u64,     // Auslagerungsdateien belegt
    pub swap_measured: bool,      // false, wenn der Leistungszähler scheitert
    pub percent: u8,              // commit / limit, gerundet
    pub level: MemoryLevel,       // ab 85 caution, ab 92 critical
    pub idle_minutes: u32,        // aktuelle Ruhefrist des Reapers (30 bzw. 15)
    pub measured_at: f64,         // ms seit 1970
}
pub struct MemoryProcessTree { pub pid: u32, pub bytes: u64, pub helpers: u32 }
pub struct MemorySessionUsage {
    pub session_id: String, pub project_id: String,
    pub tree: MemoryProcessTree,
    pub busy: bool,               // Antwort läuft
    pub background: bool,         // Hintergrund-Aufgabe läuft
}
pub struct MemoryOrphan { pub pid: u32, pub started_at: f64, pub bytes: u64, pub helpers: u32, pub image: String }
pub struct MemoryProgram { pub name: String, pub processes: u32, pub bytes: u64 }
pub struct MemoryDetails {
    pub snapshot: MemorySnapshot,
    pub sessions: Vec<MemorySessionUsage>,   // nach bytes absteigend
    pub orphans: Vec<MemoryOrphan>,
    pub app: MemoryProgram,                  // Verwalter-Fenster
    pub programs: Vec<MemoryProgram>,        // größte 5, ohne Agenten, Waisen und Verwalter
    pub rest_bytes: u64,                     // commit − alles Gemessene, nie negativ
}
```

### Befehle und Ereignis

- `memory_load()` → `Option<MemorySnapshot>` (None = Messung nicht möglich; dann entfällt die Kachel ganz).
- `memory_details()` → `MemoryDetails` (Fehlersatz, wenn die Messung scheitert).
- `session_retire_agent(session_id: String)` → `()` — beendet den Agenten, die Session bleibt.
- `memory_kill_orphan(pid: u32, started_at: f64)` → `()` — Fehlersatz „Prozess ist keine Waise mehr“, wenn sich etwas geändert hat.
- Ereignis `memory://changed` mit `MemorySnapshot` (Konstante `MEMORY_CHANGED_EVENT` in `memory/mod.rs`).
- Ab Phase 3: `session_overview()` → `SessionOverview` (Typen in [phase-3-uebersicht-core.md](phase-3-uebersicht-core.md)).

### Einstellungen

- `Settings.memory_display: bool` (Schlüssel `memory_display`, Vorgabe `false`), `Settings.session_overview: bool` (Schlüssel `session_overview`, Vorgabe `false`); `SettingsChange::MemoryDisplay { value: bool }`, `SettingsChange::SessionOverview { value: bool }` (Muster `AutoContinueAtLimit`).

## Ergebnis (AK des ganzen Plans)

1. Mit eingeschalteter Speicheranzeige steht in der Seitenleiste neben dem Kontingent-Tacho ein RAM-Riegel mit Prozentwert; Farbe gelb ab 85 %, rot ab 92 %; ohne Messung entfällt die Kachel.
2. Ein Klick öffnet das Speicher-Fenster: Summe, Balken „Wer belegt“ nach Vorhaben (Klick hebt hervor), Balken „Wo es liegt“ (RAM, ausgelagert, nur zugesagt), Sessions mit Speicher samt Hilfsprozessen, Waisen markiert, Beenden je Zeile, die fünf größten anderen Programme, Fuß mit aktueller Ruhefrist und Stand.
3. Ab 92 % steht bei eingeschalteter Anzeige eine Warnleiste über der Session mit „Details“ und „Ausblenden“.
4. Ab 85 % beendet der Verwalter ruhende Agenten nach 15 statt 30 Minuten, unabhängig vom Schalter.
5. Stirbt der Verwalter (auch per Task-Manager), enden seine Claude- und Codex-Prozesse samt Kindern; der Updater überlebt.
6. „Agent beenden“ beendet Prozess samt Hilfsprozessen und gibt den Speicher frei; die Session bleibt und läuft bei der nächsten Nachricht weiter; Rückfrage nur bei laufender Antwort oder Hintergrund-Aufgabe.
7. Mit eingeschalteter Session-Übersicht zeigt eine dritte Kachel die Zahl laufender Agenten; ihr Fenster zeigt Kennzahlen, Prognose-Balken nach Vorhaben, Sortierung und Vorhaben-Karten mit aktiven Sessions als Karten und heute beendeten als gedämpfte Zeilen, je Gruppe nach Verbrauch absteigend.

## Konfidenz-Ausweis

- 🟡 **Ausgelagert-Wert über den Leistungszähler.** Geprüft am 2026-12-02 ohne Admin-Rechte: der englische Pfad `\Paging File(_Total)\% Usage` ist auf diesem deutschen Windows unbekannt, der deutsche `\Auslagerungsdatei(_Total)\Belegung (%)` liefert Werte (1,7 %). Deshalb zwingend `PdhAddEnglishCounterW`, das englische Namen auf jedem Sprachsystem auflöst. Check in Phase 1: Wert des Programms gegen `Get-Counter '\Auslagerungsdatei(_Total)\Belegung (%)'` halten; scheitert der Zähler, Ausgelagert = 0 und die Legende zeigt „nicht messbar“.
- 🟡 **Wettlauf beim Job Object.** Zwischen `spawn` und `AssignProcessToJobObject` kann die Claude-Kommandozeile schon Kinder gestartet haben, die dann außerhalb des Jobs liegen. Check in Phase 2: nach dem Start einer Session im Task-Manager (Spalte „Auftragsobjekt“ bzw. Process Explorer) prüfen, ob alle Kinder im Job liegen; MCP-Server starten erst nach der Initialisierung, das Fenster ist klein.
- 🟡 **„Windows und weitere Programme“ ist ein Rest**, kein Messwert: Zusage minus Summe der `PrivateUsage`-Werte. Gemeinsam genutzte Seiten und Kernel-Speicher stecken darin. Gemessen am 2026-12-02 um 13:40: Summe aller privaten Prozess-Speicher 11,4 GB bei 16,3 GB Zusage — der Rest ist also rund 5 GB groß und gehört sichtbar beschriftet, nicht versteckt.

Fehlerklassen geprüft: der Vault hat keine Einträge für Rust, Tauri und Windows. Einschlägig sind `~/.claude/knowledge/frameworks/react.md` (`setState` im Effect-Körper, Phase 4–6) und `~/.claude/knowledge/systeme/sqlite.md` (lange Leseverbindung lässt das WAL wachsen, Phase 3); beide stehen als Prüfpunkt in der Phase.

## Summary

Speichermessung samt Prozessbäumen, Job Object und Beenden von Agenten und Waisen, Speicher-Kachel mit Fenster und Warnleiste, Ruhefrist ab Gelb, Session-Übersicht im Core (Kosten, Tempo, Kontingent-Anteil, heute beendete Sessions, Prognose) und das Sessions-Fenster mit dritter Kachel und Prognose-Symbol an der Kontingent-Kachel. Alle sechs Phasen complete; belegt nur per Prüfkette (Lint, Typecheck, Format, Build, clippy), nichts davon in der laufenden App.

## Files touched

Core: `src-tauri/src/memory/`, `src-tauri/src/consumption/overview.rs`, `src-tauri/src/commands/{memory,consumption}.rs`, `src-tauri/src/settings/`, `src-tauri/src/sessions/registry.rs`. Oberfläche: `src/features/memory/`, `src/features/sessions-overview/`, `src/features/usage/SidebarTiles.{tsx,css}`, `src/features/settings/{SettingsView.tsx,settingsCatalog.ts}`, `src/stores/{memory,sessionOverview}.ts`, `src/lib/{memory,consumption}.ts`, `docs/code-map.md`.

## Commits

99c9876, a81d80a, 3db70cc, dbc1be2, 44e9974, fb4f298 sowie der Commit von Phase 6 (`feat(sessions-overview): …`, siehe Git-Log).

## Deviations from plan

- Phase 6: Die Zahl der Session-Kachel zählt die Vereinigung aus Kostenrechnung (`live`, nur Claude) und Prozessmessung (alle Betriebsarten), damit auch Codex- und lokale Sessions mit laufendem Agenten mitzählen; ihre Kosten und ihr Anteil zeigen „—“. Ein Hook `useSessionOverview` lädt Übersicht und Prozessmessung alle 15 s, solange der Schalter an ist, und reicht sie an Kachel und Fenster weiter; „lädt beim Öffnen“ ist ein `reload()` im Klick der Kachel. Denkstufen-Punkte: drei Punkte, low und medium = 1, high = 2, xhigh und max = 3. Das Flammen-Symbol ist selbst gezeichnet (Entwurfsdatei lag nicht im Repository).

- Phase 5: Bei nicht gemessener Auslagerung zeigen „Ausgelagert“ und „Zugesagt, noch nicht belegt“ beide „nicht messbar“ (der Rest wäre sonst falsch beschriftet); der Balken zeigt dann nur den RAM. Tooltips der Balkenabschnitte per `title` statt eigenem Tooltip.

## Follow-ups

- Nicht in der laufenden App geprüft: Sessions-Fenster gegen den Entwurf (hell/dunkel, 860 / 1366 / voll), 50 Sessions je Vorhaben, Laufzeit von `session_overview` unter 200 ms (die erste Abfrage nach dem Start rechnet kalt), echter Lauf von „Agent beenden“ aus dem Sessions-Fenster.
- Offen aus Phase 2: Process-Explorer-Check, dass Kinder im Job liegen, und ein echter Lauf von „Agent beenden“/„Waise beenden“.
- Der Hook lädt bei eingeschaltetem Schalter dauerhaft alle 15 s Übersicht und Prozessmessung, auch bei geschlossenem Fenster (nötig für die Zahl der Kachel und das Prognose-Symbol).
