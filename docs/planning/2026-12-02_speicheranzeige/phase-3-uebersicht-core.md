# Phase 3 — Session-Übersicht im Core

Rating: standard. Ergebnis: ein Befehl `session_overview`, der je Session Kosten, Kosten-Tempo und Kontingent-Anteil liefert, dazu die heute beendeten Sessions und die Prognose bis zum Reset. Die beiden Schalter legt Phase 4 an.

## Kontext (vorher lesen)

- `README.md` dieses Plans: „Von mir gesetzt“ (Kontingent-Anteil, Tempo, Prognose, beendete Sessions) und „Kontrakt“.
- Verbrauchsbeleg (archiviert unter `docs/archive/2026-12/2026-12-01_verbrauchsbeleg/`, ADR 080): `src-tauri/src/consumption/` — `transcript.rs` (`Call` mit Zeitstempel `at` je Aufruf), `mod.rs` (`receipt_for_session_cached`, Zwischenspeicher nach Größe und Änderungszeit), `quota.rs` (`quota_windows`, `usd_per_percent`), `src-tauri/src/db/quota.rs` (`samples_since`), `src-tauri/src/commands/consumption.rs`, Tabellen `consumption_summaries` (u. a. `session_id`, `transcript_modified`, `usd`) und `quota_samples` (`at`, `source`, `five_hour` als Anteil 0–1, `resets_at`), Typ `QuotaWindow.usd_per_percent`.
- `SessionSummary` (`src-tauri/src/sessions/model.rs` ~26): `model`, `effort`, `context_used`, `context_window`, `running_ms`, `prompt_cache`, `operating_mode` — diese Werte liefert die Oberfläche selbst aus dem Session-Store, der Befehl liefert sie **nicht** doppelt.
- Vault-Fehlerklasse `~/.claude/knowledge/systeme/sqlite.md` → „Eine lange Leseverbindung lässt das WAL unbegrenzt wachsen“: jede Abfrage dieser Phase kurz halten, keine Leseverbindung über die Transkript-Rechnung offen lassen.

## Typen (`src-tauri/src/consumption/overview.rs`, exportiert über `gen-bindings`)

```rust
pub struct SessionCost {
    pub session_id: String,
    pub usd: f64,                 // ganze Session, API-Gegenwert
    pub usd_per_min: f64,         // Kosten der letzten 15 Min ÷ 15
    pub quota_share: Option<f64>, // Prozentpunkte des laufenden 5-h-Fensters
    pub usd_estimated: bool,
}
pub struct EndedSession {
    pub session_id: String, pub project_id: String, pub name: String,
    pub ended_at: f64,            // Änderungszeit des Transkripts
    pub model: String,            // Anzeigename des Hauptmodells
    pub usd: f64, pub quota_share: Option<f64>, pub running_ms: f64,
}
pub enum ForecastKind { Ok, Caution, Critical }   // rename_all = "lowercase"
pub struct QuotaForecast {
    pub percent: f64,             // aktueller Stand
    pub tempo: Option<f64>,       // Prozentpunkte je Minute, None ohne zwei Messpunkte in 15 Min
    pub resets_at: Option<f64>,
    pub at_reset: Option<f64>,    // Stand + Tempo × Minuten bis Reset
    pub hits_limit_at: Option<f64>, // nur wenn vor dem Reset
    pub kind: ForecastKind,
}
pub struct SessionOverview {
    pub live: Vec<SessionCost>,   // Sessions mit laufendem Agenten
    pub ended: Vec<EndedSession>, // heute beendet, alle (Oberfläche kürzt)
    pub foreign_share: Option<f64>, // Stand − Summe aller Anteile: andere Geräte und claude.ai
    pub forecast: Option<QuotaForecast>,
    pub computed_at: f64,
}
```

## AK dieser Phase

1. Neue Funktion im Verbrauchsbeleg-Core `usd_since(session_id, since_ms) -> f64`: Summe der Kosten aller Aufrufe mit Zeitstempel `>= since_ms` aus demselben zwischengespeicherten Durchlauf wie der Beleg (keine zweite Datei-Lesung).
2. `usd_per_min = usd_since(jetzt − 15 Min) / 15`. `quota_share = usd_since(Fensterbeginn) / usd_per_percent`, Fensterbeginn = `resets_at − 5 h` aus dem jüngsten `quota_samples`-Eintrag; `usd_per_percent` aus dem laufenden Fenster, sonst Median der letzten 14 Fenster, sonst `None`.
3. `ended`: Claude-Sessions nicht archivierter Vorhaben ohne laufenden Agenten, deren Transkript seit 0:00 Ortszeit geändert wurde und deren `usd_since(0:00) > 0`. Betrag = `usd_since(0:00)`.
4. `forecast`: Punkte aus `quota_samples` der letzten 15 Minuten mit gleichem `resets_at`; Tempo = (letzter − erster Anteil) × 100 ÷ Minuten dazwischen, nur bei mindestens 2 Punkten und ≥ 2 Minuten Abstand; `kind` nach den Schwellen in „Von mir gesetzt“ (unter 85 / ab 85 / ab 100 am Reset).
5. Befehl `session_overview()` in `commands/consumption.rs`; Laufzeit bei 50 Sessions mit warmem Zwischenspeicher unter 200 ms (einmal gemessen, Wert in `FINDINGS.md`). Nur Sessions mit `operating_mode = claude`; Codex- und lokale Sessions erscheinen in der Oberfläche mit „—“.

## Checkliste

- [ ] `consumption/`: `usd_since`, `overview.rs` mit Typen und Rechnung.
- [ ] `commands/consumption.rs`: `session_overview`, `lib.rs`, `gen-bindings`, `pnpm bindings`, `src/lib/consumption.ts` um `loadSessionOverview`.
- [ ] `docs/code-map.md` Zeile „Speicher“ um die Session-Übersicht ergänzen; `docs/glossary.md`: „Kontingent-Anteil“, „Tempo“.
- [ ] `powershell -File scripts/check.ps1` ohne Fehler.
