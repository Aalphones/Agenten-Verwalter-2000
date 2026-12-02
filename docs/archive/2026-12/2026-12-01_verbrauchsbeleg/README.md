# Verbrauchsbeleg je Session und Umsetzung, Vergleich über alle Sessions

Der Verwalter zeigt heute, was den Kontext belegt (Kontext-Fenster), aber nicht, was Kontingent kostet. Der Verbrauchsbeleg rechnet aus dem Verlauf der Claude-Kommandozeile jede Session auf: welcher Aufruf, welches Werkzeug-Ergebnis, welcher Skill, welche Anweisungsdatei, welches MCP-Werkzeug, welcher Screenshot wie viel gekostet hat — einschließlich der Kosten fürs Mitschleppen in jedem späteren Aufruf. Der Verwalter zählt seine eigenen Läufe (Review ordnen, TL;DR, Retro, Nebenfragen) in einem Kassenbuch mit, speichert die Kennzahlen jeder Session dauerhaft und vergleicht: jede Session mit dem Üblichen ihrer Stufe, jede Änderung an Skills und Anweisungen (automatisch erkannt oder von Hand markiert) mit ihrer Wirkung. Sichtbar wird das im Menü „Weitere Aktionen“ der Session und der Umsetzung, in einer Vergleichsansicht hinter dem Kontingent-Fenster, als MCP-Werkzeuge für die Agenten und als Dateien im Retro-Ordner; `session-review` leitet daraus Maßnahmen an den Skills ab, markiert sie beim Umsetzen und prüft beim nächsten Mal ihre Wirkung.

## Vorgaben des Benutzers (2026-12-02), gelten vor allem anderen im Plan

- **Direkt auf den Hauptzweig** (`main`) committen, kein Feature-Branch, kein Merge-Schritt.
- **Keine automatisierten Tests, keine Reviews, keine Abnahme-Artefakte** (keine Abnahmelisten, keine Berichte, keine Report-Back-Einträge). Die Abschnitte „Soll dieser Phase“ und „Soll-Zustand“ beschreiben das Ergebnis; sie werden nicht als Prüfliste abgearbeitet.
- **Zahlen-Abgleich mit `beleg.py` und `marken.txt`** (Referenzwerte der Phase 1 und 3) ist keine Abnahme. Wer sich beim Portieren der Rechnung unsicher ist, darf einmal von Hand vergleichen, hält aber nichts schriftlich fest.
- **`consumption-probe` ist ein Rechen- und Anschauungswerkzeug**, kein Prüfprogramm: bauen, soweit es hilft, das Ergebnis der Rechnung vor der Oberfläche zu sehen. Keine Dauer- oder Grenzwert-Prüfungen daran.
- `scripts/check.ps1` (Übersetzen und Formatprüfung) bleibt Pflicht vor jedem Commit.

## Overview

| Phase | Thema | Rating | Status |
|---|---|---|---|
| 1 | Beleg aus dem Transkript im Core, Prüfprogramm ([phase-1-kern-beleg.md](phase-1-kern-beleg.md)) | heikel | complete |
| 2 | Migration, Kassenbuch der Verwalter-Läufe ([phase-2-kassenbuch.md](phase-2-kassenbuch.md)) | standard | complete |
| 3 | Kennzahlen speichern, Nachrechnen, Vergleich und Marken im Core ([phase-3-vergleich-core.md](phase-3-vergleich-core.md)) | standard | complete |
| 4 | Befehle, MCP-Werkzeuge, Retro-Dateien ([phase-4-befehle-mcp-retro.md](phase-4-befehle-mcp-retro.md)) | standard | complete |
| 5 | Oberfläche: Verbrauch der Session ([phase-5-oberflaeche-session.md](phase-5-oberflaeche-session.md)) | standard | complete |
| 6 | Oberfläche: Verbrauch der Umsetzung ([phase-6-oberflaeche-umsetzung.md](phase-6-oberflaeche-umsetzung.md)) | standard | complete |
| 7 | Oberfläche: Vergleich über alle Sessions ([phase-7-oberflaeche-vergleich.md](phase-7-oberflaeche-vergleich.md)) | standard | complete |
| 8 | `session-review` leitet Maßnahmen ab und prüft ihre Wirkung ([phase-8-session-review.md](phase-8-session-review.md)) | standard | complete |
| 9 | Werkzeuge für Retros: Kontingent-Verlauf, Startkontext-Probe, Was-wäre-wenn, Regel-Inventar ([phase-9-retro-werkzeuge.md](phase-9-retro-werkzeuge.md)) | standard | complete |

**Reihenfolge:** 1 → 2 → 3 → 4 → 9, danach 5, 6, 7 und 8 in beliebiger Reihenfolge (8 nutzt die Werkzeuge aus 9). **Der Plan „Modellwahl je Session“ ist archiviert (`docs/archive/2026-12/2026-11-30_modellwahl-je-session/`), der Start ist frei** — er änderte dieselben Stellen (`print.rs`, Menü der Session-Kopfzeile, Betriebsart an der Session, Kontingent-Fenster).

## Entwurf und Referenz

- Entwurf, freigegeben am 2026-12-01 in zwei Runden: [artifacts/entwurf/entwurf-verbrauch.html](artifacts/entwurf/entwurf-verbrauch.html) — verbindlich für Phase 5, 6 und 7; Beschreibung in [artifacts/README.md](artifacts/README.md). Die Daten im Repository sind anonymisiert (das Repository ist öffentlich).
- Referenz-Rechnung in Python: [artifacts/referenz/beleg.py](artifacts/referenz/beleg.py) (Beleg einer Session) und [artifacts/referenz/basis.py](artifacts/referenz/basis.py) (Kennzahlen aller Sessions); erwartete automatische Marken in [artifacts/referenz/marken.txt](artifacts/referenz/marken.txt). Phase 1 und 3 portieren sie nach Rust.

## Entscheidungen des Benutzers (2026-12-01)

- Beleg zusätzlich zu den Retro-Dateien sichtbar: Ansicht je Session, Stationstabelle je Umsetzung, MCP-Werkzeug für Sessions.
- Der Beleg wird ohne Modell gerechnet; Optimierungsvorschläge macht `session-review`.
- Einstieg nur über den Eintrag „Verbrauch“ im Menü „Weitere Aktionen“ (neben Pause, Nebenfragen), kein Reiter, kein Symbol, kein Indikator.
- Ausdrücklich sichtbar: Screenshots, Aufrufe für den Review-Bericht, der Haiku-Lauf zum Ordnen des Reviews, Manager-Aufrufe getrennt nach Tickettexte lesen und Pflegen — Gliederung nach Thema, ein Werkzeug-Aufruf zählt mit Argumenten und Ergebnis.
- Vergleichbarkeit: Kennzahlen jeder Session dauerhaft speichern und alle vorhandenen Verläufe einmal nachrechnen; Änderungen automatisch erkennen (Größensprung geladener Skills und Anweisungen) und von Hand markieren; im Beleg je Kennzahl der Median vergleichbarer Sessions, dazu eine eigene Vergleichsansicht; `session-review` und die Retro-Dateien greifen auf Werte und Vergleiche zu.
- Entwurf zuerst; beide Runden freigegeben.
- Zusätzlich (2026-12-01, nach der Quota-Analyse): Kontingent-Verlauf, Startkontext-Probe, Was-wäre-wenn-Rechner und Regel-Inventar als Werkzeuge für Mini-Retro, Vorhaben-Retro und `session-review` (Phase 9).

## Von mir gesetzt

- **Beleg je Session, Stationen eingeschlossen.** Grund: die teuerste Session der Vormessung (23 % eines Tages) war keine Station.
- **Nur Sessions der Betriebsart Claude** (`SessionSummary.operatingMode === 'claude'`). Sonst fehlt der Menüeintrag. Grund: nur die Claude-Kommandozeile schreibt dieses Transkript.
- **Quelle ist das Transkript, gerechnet beim Abruf.** Grund: es enthält Anfrage-Form (Systemprompt, Werkzeuge), Anhänge, Nutzung je Aufruf, Kostenstand und Unteragenten, wirkt rückwirkend und braucht für den Beleg selbst keine Migration. Zwischenspeicher im Speicher, gültig solange Größe und Änderungszeit der Datei gleich bleiben. Nachrechnen aller 1 174 Sessions dieses Rechners dauerte in Python 36 s.
- **Betrag = API-Gegenwert in Dollar.** Gewichte je Token: Eingabe 1, Cache schreiben 1 h 2, 5 min 1,25, Cache lesen 0,1, Ausgabe 5. Dollar je Gewichts-Token je Modell aus dem letzten `cost-state` desselben Transkripts; fehlt er, Ersatzfaktor (Median über 14 Tage: Opus 2,96, Sonnet 1,53, Haiku 0,51, Fable 5,62 $ je Million Gewichts-Token), der Beleg trägt dann „geschätzt“.
- **Themen und Beschriftungen liegen im Core** (eine Quelle für Oberfläche, MCP-Werkzeuge und Retro-Dateien).
- **„Mitgeschleppt“ zählt die Aufrufe bis zur nächsten Zusammenfassung.**
- **Neu-Schreiben** = ein Aufruf schreibt mehr als 2 000 Tokens über dem Zuwachs in den Cache; Grund „nach Zusammenfassung“, „nach Pause“ (≥ 55 min seit dem vorigen Aufruf) oder „Cache-Anfang verändert“.
- **Vergleichsgruppe** = gleiche Stufe (Stationsstufe bzw. „Session“) und gleiche Modellfamilie (opus, sonnet, haiku, fable), erster Aufruf in den 30 Tagen vor dem der Session, mindestens 5 Sessions; **„über dem Üblichen“** ab dem oberen Viertel der Gruppe (75 %-Quantil). Grund: statistische Grenze statt gesetzter Schwelle.
- **Automatische Marke**: Tagesmedian der Größe (Zeichen) eines geladenen Skills bzw. eines Grundlast-Teils (Skill-Liste, CLAUDE.md, Systemwerkzeuge; Stationen und Sessions getrennt) weicht mehr als 10 % (Grundlast-Teile 8 %) vom bisherigen Niveau ab und hält an den zwei folgenden Tagen mit Daten innerhalb von 10 %; Werte unter 30 % des Gesamtmedians zählen nicht (verkürzte Ladungen). Grund: Skill-Texte unterscheiden sich fast bei jeder Ladung (837 verschiedene Texte eines Skills in 30 Tagen), ein Inhalts-Hash taugt nicht als Fassung.
- **Wirkung einer Marke** = Median der 7 Tage danach gegen die 7 Tage davor, gleiche Filter, beide Seiten mindestens 3 Sessions; sonst „zu wenig“.
- **Die Kopfzeile der Umsetzung bekommt ein Menü „Weitere Aktionen“** mit dem einen Eintrag „Verbrauch“.
- **Vergleichsansicht** übernimmt den Hauptbereich wie die Bibliothek (`showLibrary`), Einstieg „Verbrauch vergleichen“ im Kontingent-Fenster.
- **MCP-Werkzeuge ohne Schalter**; Beleg standardmäßig als Kurzfassung (höchstens 4 000 Zeichen), Vergleich höchstens 6 000 Zeichen, weil beides selbst Kontext kostet.
- **Live-Aktualisierung**, solange der Beleg offen ist und die Session läuft: auf `context://changed` derselben Session, höchstens alle 10 s.
- **Kassenbuch nur ab Einführung**, nicht rückwirkend; Läufe ohne Claude-Betrag (Codex, LM Studio) mit Tokens, Betrag leer.
- **Phase 9 ohne Oberfläche:** Kontingent-Verlauf, Probe, Was-wäre-wenn und Regel-Inventar gibt es nur als MCP-Werkzeuge, Probe-Modi und Abschnitte in `verbrauch.md`. Grund: Konsument sind die Retros; eine Ansicht braucht erst einen Entwurf.
- **Kontingent rückwirkend nur über Limit-Meldungen:** Auslastungswerte gibt es erst ab Einführung; aus alten Transkripten kommen nur die Fenster, in denen das Limit erreicht wurde. Grund: mehr steht nicht in den Verläufen.
- **Startkontext-Probe auf Haiku mit `/context`**, Stationsstil und gesperrten Stationswerkzeugen, ohne Persistenz. Grund: misst die Grundlast einer Station ohne Arbeitsauftrag; gemessen am 2026-12-01 mit 46,2k Tokens in facepass.
- **Was-wäre-wenn ohne Zusammenfassungen gerechnet** (jede gestrichene Grundlast-Tokens zählt bei jedem Aufruf). Grund: einfache, nachrechenbare Obergrenze; die Ausgabe sagt das in der Zeile „Methode“.

## Kontrakt

### Typen (Rust → TS über `pnpm bindings`, Modul `src-tauri/src/consumption/model.rs`)

```rust
pub struct ConsumptionReceipt {
    pub session_id: String,
    pub calls: u32,                       // API-Aufrufe = verschiedene message.id ohne "<synthetic>"
    pub usd: f64,                         // gesamt inkl. Unteragenten und Läufe des Verwalters
    pub usd_estimated: bool,
    pub models: Vec<ModelShare>,          // { model: String, share: f64 } nach Kosten absteigend
    pub start_context: u32,
    pub peak_context: u32,
    pub base_tokens: u32,
    pub billing: Billing,                 // { read, write, input, output: f64 } in Dollar, nur Hauptverlauf
    pub thinking_share: f64,
    pub compactions: Vec<Compaction>,     // { at_call: u32, pre_tokens: Option<u32>, trigger: Option<String> }
    pub rewrites: Vec<Rewrite>,           // { at_call: u32, tokens: u32, usd: f64, reason: String }
    pub curve: Vec<CallPoint>,            // { index: u32, context: u32, usd: f64, model: String }
    pub themes: Vec<Theme>,
    pub top: Vec<ReceiptBlock>,           // 25
    pub repeated: Vec<RepeatedRead>,      // { path, name, count: u32, tokens: u32, usd: f64 }, count >= 2, höchstens 15
    pub subagents: Vec<SubagentReceipt>,  // { agent_type, description, model, calls: u32, peak_context: u32, usd: f64 }
    pub own_runs: Vec<OwnRunSum>,         // { purpose: String, model: String, runs: u32, tokens: u32, usd: Option<f64> }
    pub comparison: Vec<ComparisonLine>,  // ab Phase 3: { metric: String, median: f64, p75: f64, n: u32, high: bool }
    pub stage: String,                    // Stationsstufe oder "Session"
    pub first_call_at: f64,               // ms seit 1970
    pub computed_at: f64,
    pub transcript_bytes: u64,
}
pub struct Theme { pub name: String, pub usd: f64, pub tokens: u32, pub subs: Vec<ThemeSub> }
pub struct ThemeSub { pub name: String, pub usd: f64, pub tokens: u32, pub calls: u32, pub items: Vec<ReceiptItem>, pub more: u32 }
pub struct ReceiptItem { pub label: String, pub detail: String, pub calls: u32, pub tokens: u32, pub at_call: u32, pub carried: u32, pub usd: f64 } // höchstens 40 je ThemeSub
pub struct ReceiptBlock { pub theme: String, pub sub: String, pub label: String, pub detail: String, pub tokens: u32, pub at_call: u32, pub carried: u32, pub usd: f64 }

pub struct ImplementationConsumption {
    pub implementation_id: String,
    pub usd: f64, pub calls: u32, pub opus_share: f64,
    pub stations: Vec<StationConsumption>,
    pub themes: Vec<Theme>,               // Summe über alle Stationen, items leer
    pub stages: Vec<StageSum>,            // { stage: String, stations: u32, calls: u32, usd: f64 }
    pub own_runs: Vec<OwnRunSum>,
}
pub struct StationConsumption {
    pub station_id: String, pub phase_key: String, pub phase_title: String, pub stage: String,
    pub session_id: Option<String>, pub session_number: Option<u32>,
    pub state: String,                    // "done" | "not_started" | "no_transcript" | "not_claude"
    pub model: Option<String>, pub calls: u32, pub usd: f64,
    pub start_context: u32, pub peak_context: u32, pub compactions: u32, pub rewrites: u32,
    pub top_theme: Option<String>, pub top_theme_share: f64,
    pub vs_stage: Option<f64>, pub vs_stage_median_usd: Option<f64>, pub vs_stage_n: Option<u32>, pub vs_stage_high: bool, // ab Phase 3
}

pub struct CompareFilter { pub range_days: Option<u32>, pub stage: String /* "all" | "stations" | "Session" | Stufe */, pub model_family: Option<String> }
pub struct CompareView {
    pub total_sessions: u32, pub sessions: u32,
    pub kpis: CompareKpis,                // { usd_sum, median_usd, median_usd_per_call, median_start, opus_share }
    pub series: Vec<MetricSeries>,        // je Kennzahl: { metric: String, points: Vec<WeekPoint{ week_start: String, n: u32, median: f64, p25: f64, p75: f64 }> }
    pub marks: Vec<MarkEffect>,           // { id: Option<i64>, date: String, label: String, kind: String /* "auto"|"hand" */, from_tokens: Option<u32>, to_tokens: Option<u32>, effects: Vec<Effect{ metric, before_n, before_median, after_n, after_median, delta: Option<f64> }> }
    pub skills: Vec<SkillSize>,           // { name, loads_since: u32, now_tokens: Option<u32>, before_tokens: Option<u32>, changed: Option<String> }
    pub backfill: BackfillState,          // { running: bool, done: u32, total: u32, last_at: Option<f64> }
}
```

Kennzahlen (`metric`): `usd` (Kosten je Session), `usd_per_call`, `start` (Startkontext), `peak` (Spitze), `calls` (Aufrufe), `base_share` (Anteil Grundlast). Für alle gilt: kleiner ist besser.

### Themen (fest; Regeln im Einzelnen: `classify_tool` in `beleg.py`)

`Grundlast` (Systemprompt, Systemwerkzeuge je Werkzeug, MCP-Werkzeuge je Server, Anweisungen je Datei, Skill-Liste, Werkzeug-Listen, Ausgabestil, MCP-Anweisungen je Server, Sonstiges) · `Anweisungen & Skills` (`Skill <name>`, Anweisungen nachgelesen, Anweisungen nachgeladen, Bibliothek (vault)) · `Manager` (Tickets & Wiki lesen; Pflegen (Kommentar, Zeit, Status); Anleitungen (use_skill)) · `Review-Bericht` (Notizen, Schaubilder, Bildschirme) · `Screenshots & Bilder` · `Code lesen & suchen` · `Dateien schreiben` · `Befehle` (Git; Prüfkette & Tests; Proben & Skripte; Sonstige Befehle) · `Unteragenten` (Auftrag und Ergebnis; eigene Aufrufe) · `Umsetzung & Stationen` · `Verwalter` · `MCP · <server>` · `Web` · `Gespräch` · `Denken` · `Hinweise des Systems` · `Cache neu geschrieben` · `Zusammenfassung` · `Läufe des Verwalters` · `Sonstige Werkzeuge` · `Nicht zugeordnet`.

### Befehle, Werkzeuge, Ereignis, Dateien, Tabellen

- Befehle: `consumption_session(session_id)` → `ConsumptionReceipt` · `consumption_implementation(implementation_id)` → `ImplementationConsumption` · `consumption_compare(filter: CompareFilter)` → `CompareView` · `consumption_backfill()` → `()` · `consumption_mark_add(date: String, label: String)` → `i64` · `consumption_mark_remove(id: i64)` → `()`.
- Ereignis `consumption://backfill` mit `BackfillState`.
- MCP-Satz `ConsumptionTools`: `consumption_receipt` `{ "session"?: number, "implementation"?: string, "detail"?: "kurz" | "voll" }` · `consumption_compare` `{ "stage"?: string, "model"?: string, "range_days"?: number }` · `consumption_mark` `{ "label": string, "date"?: "YYYY-MM-DD" }`. Ausgabe Markdown aus `render.rs`; `session` ist die Nummer im Vorhaben der aufrufenden Session.
- Phase 9, ebenfalls im Satz `ConsumptionTools`: `quota_history` `{ "days"?: number }` · `context_probe` `{ "label"?: string }` · `consumption_whatif` `{ "base_minus_tokens"?: number, "stage"?: string, "model"?: "opus" | "sonnet" | "haiku" | "fable", "range_days"?: number }` · `consumption_rules` `{ "range_days"?: number }`. Typen in `consumption/model.rs`: `QuotaWindow { resets_at: i64, peak_share: f64, limited: bool, usd: f64, usd_per_percent: Option<f64>, sessions: u32, foreign_suspect: bool }` · `ContextProbe { at: f64, workspace: String, label: Option<String>, total: u32, categories: Vec<(String, u32)>, files: Vec<(String, u32)>, skills: Vec<(String, u32)> }` · `WhatIfResult { sessions: u32, usd: f64, saving_usd: f64, saving_share: f64, method: String }` · `RuleCost { key: String, loads: u32, tokens_per_load: u32, usd: f64, share: f64 }`, `RuleInventory { costs: Vec<RuleCost>, unused: Vec<(String, u32)> }`.
- Retro-Ordner `<Workspace>\.retro\lauf-<ms>\`: `verbrauch-<N>.md` je Session, `verbrauch.md` als Querschnitt mit Vergleich und Marken.
- Migration 026 (`026_consumption.sql`): `own_runs`, `consumption_summaries`, `consumption_marks`, `quota_samples`, `context_probes` (Spalten in Phase 2). `own_runs.purpose` ∈ `report_tidy`, `tldr_session`, `tldr_project`, `title`, `commit_message`, `mini_retro`, `tool_retro`, `side_question`.

## Soll-Zustand (Beschreibung des Ergebnisses, kein Abnahme-Nachweis)

1. `consumption-probe` liefert für die drei Referenz-Transkripte dieselben Kopfzahlen wie `beleg.py` (Aufrufe, Start- und Spitzenkontext, Zusammenfassungen und Neu-Schreiben gleich, Betrag ± 1 %); die Summe aller Themen ist 100 % ± 0,5.
2. Jeder Werkzeug-Aufruf steht genau einmal in einem Thema, mit Kosten aus Argumenten und Ergebnis; Manager-Aufrufe getrennt nach lesen, pflegen, Anleitungen; `report_*` unter „Review-Bericht“; jedes Bild einzeln unter „Screenshots & Bilder“.
3. Die Grundlast zeigt jedes Systemwerkzeug, jedes geladene MCP-Werkzeug je Server, jede Anweisungsdatei, die Skill-Liste und die MCP-Anweisungen je Server einzeln.
4. Jeder Lauf des Verwalters (Review ordnen, TL;DR, Titel, Commit-Vorschlag, Mini-Retro, Werkzeug-Retro, Nebenfrage) steht danach in `own_runs` und erscheint im Beleg der Session bzw. Umsetzung unter „Läufe des Verwalters“.
5. Nach dem Nachrechnen hat jede Claude-Session mit Verlauf eine Zeile in `consumption_summaries`; die Kennzahlen bleiben, wenn der Verlauf später gelöscht wird; der Vergleich erkennt die Marken aus `marken.txt`.
6. Session und Umsetzung haben im Menü „Weitere Aktionen“ den Eintrag „Verbrauch“; die Ansicht entspricht dem Entwurf (Abschnitte, Kennzahlen mit Median und „über dem Üblichen“, Themenbaum, Verlaufskurve, teuerste Blöcke, Mehrfach gelesen, Unteragenten, Läufe des Verwalters, Stationstabelle mit „ggü. Stufe“) und hat „Schließen“.
7. Ein Klick auf eine Station öffnet ihren Beleg; die Rückweg-Leiste führt zurück.
8. Das Kontingent-Fenster führt mit „Verbrauch vergleichen“ in die Vergleichsansicht (Filter, Kennzahlen, Wochenverlauf mit Marken, Marken-Tabelle mit Wirkung, „Marke setzen“ und Entfernen mit Rückgängig, Skills mit Tokens je Ladung, Fortschritt beim Nachrechnen).
9. `consumption_receipt`, `consumption_compare` und `consumption_mark` funktionieren aus einer Session; außerhalb des eigenen Vorhabens kommt ein Fehlersatz.
10. Ein Retro-Lauf schreibt `verbrauch-<N>.md` je Session und `verbrauch.md` mit Vergleich und Marken.
11. `session-review` nennt je Hebel Ursache, Beleg, betroffene Skills und Sessions und geschätzte Ersparnis; prüft die Wirkung früherer Marken; setzt nach jeder umgesetzten Skill-Änderung eine Marke über `consumption_mark`.
12. Der Beleg einer 24-MB-Session steht im Release-Bau in unter 2 s; ein zweiter Abruf ohne Änderung kommt in unter 50 ms aus dem Zwischenspeicher; das Nachrechnen aller Sessions dauert unter 60 s.
13. Jede Kontingent-Angabe einer Claude-Antwort und jeder Abruf landet in `quota_samples`; nach dem Nachrechnen stehen dort auch die Limit-Fenster aus alten Transkripten; `quota_history` zeigt je Fenster den Betrag je Prozent Kontingent und den Wochentrend.
14. `context_probe` liefert aus einer Session die zerlegte Grundlast einer Station samt Abweichung zur letzten Probe.
15. `consumption_whatif` beziffert eine gestrichene Grundlast und einen Modellwechsel je Stufe gegen die gespeicherten Kennzahlen in Dollar und Prozent.
16. `consumption_rules` zeigt je Regeldatei Ladungen, Tokens je Ladung, Kosten samt Mitschleppen und die Regeldateien ohne Ladung.
17. Die Mini-Retro bekommt die Kurzfassung des Belegs und nennt bis zu drei Hebel mit Zahl; `verbrauch.md` hat die Abschnitte „Kontingent“ und „Regeldateien“.

## Folgepläne (nicht Teil dieses Plans)

- **Grundlast senken:** in den 15 Stationen der Vormessung war die Grundlast mit 32–46 % je Station der größte Posten. Erst planen, wenn Beleg und Vergleich die Zahlen über mehrere Umsetzungen zeigen; Start nach diesem Plan (Entscheidung 2026-12-01). Vorentschieden am 2026-12-01:
  - **MCP-Server je Station:** Standard nur `manager` und `verwalter`; weitere Server nennt der Planer an der Station (neues Feld beim Anlegen der Umsetzung). Beleg per Probe: Start mit `--mcp-config <json> --strict-mcp-config` senkt die Werkzeugliste von 392 auf 33 Einträge.
  - **Skill-Liste:** nicht über den Verwalter. Einzelne Skills lassen sich beim Start nicht ausblenden (`permissions.deny` mit `Skill(...)` lässt sie in der Liste, `--disable-slash-commands` entfernt das Skill-Werkzeug samt Plugin-Skills); stattdessen wurden die Beschreibungen der User-Skills gekürzt.
  - **CLAUDE.md** lässt sich je Session nicht abschalten (`--setting-sources` ohne `user` lädt sie trotzdem; `--bare` nur mit API-Schlüssel, nicht mit dem Abo) — sie wurde selbst verkleinert.
  - Messbasis 2026-12-01 (Stationsstil, facepass): Systemwerkzeuge 18,7k, Skill-Liste 9,9k, CLAUDE.md 7,9k, AGENTS.md 4k, Memory 3,1k, MCP-Anweisungen 3,4k, Systemprompt 3,7k; erster Aufruf echter Stationen im Median 66k, rund 15k davon nicht zugeordnet.
