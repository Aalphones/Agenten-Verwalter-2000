# Phase 1 — Felder `vars` und `bericht`

Rating: standard · Modell: sonnet

## Kontext

- `README.md` dieses Plans → Abschnitt „Kontrakt“, Unterabschnitt „`vars` und `bericht`“ (Regeln für Schlüssel, Längen, Anzahl).
- `docs/conventions/rust.md`, `docs/conventions/typescript.md`, `docs/conventions/linting.md`, `docs/conventions/commits.md`.
- Bestand, zu ändern:
  - `src-tauri/src/db/migrations/` (letzte Datei `026_consumption.sql`) und `src-tauri/src/db/migrations.rs` (Liste `include_str!`).
  - `src-tauri/src/db/implementations.rs`: `insert` (Zeile ~95), `insert_phases` (~127), `read_implementation` (~296), `StoredPhase::read` (~320) und `into_row`, `replace_upcoming_phases` (~623).
  - `src-tauri/src/implementation/model.rs`: `PhaseInput` (~251), `PhaseView` (~149), `ImplementationView` (~203), Konstanten (`MAX_SOURCE_CHARS` ~11).
  - `src-tauri/src/implementation/tools.rs`: `CreateArguments` (~201), `SetPhasesArguments` (~211), `phases_schema` (~164), Schema von `implementation_create` (~40–60) und `implementation_complete_station` (~130–140), `CompleteArguments` (~334), `complete_station` (~342).
  - `src-tauri/src/implementation/mod.rs`: `complete_station` (~178) — Signatur bekommt `bericht: Option<&str>`; Aufrufer `src-tauri/src/commands/implementation.rs:255` übergibt `None`.
  - `src-tauri/src/sessions/registry/implementation.rs`: `create_implementation` (~117).
  - Validierung der Eingaben: dort, wo heute `check_length`/`validate` für `PhaseInput` laufen (in `tools.rs` und `implementation/model.rs` per Grep auf `fn validate` und `fn check_length` finden).
- Fehlerklassen (Vault `systeme/sqlite.md`): nicht einschlägig für ein `ALTER TABLE … ADD COLUMN` mit Vorgabewert; keine Prüfung nötig.

## AK

- [x] Migration `027_implementation_vars.sql` (bzw. nächste freie Nummer auf Platte) fügt `vars TEXT NOT NULL DEFAULT '{}'` zu `implementations` und zu `implementation_phases` hinzu; ein Start auf einer Kopie der echten Datenbank (`scripts/db-copy.ps1`, dann `implementation-probe <Kopie> show <ID>` einer vorhandenen Umsetzung) läuft ohne Fehler, `vars` ist leer.
- [x] `implementation_create` nimmt `vars` auf oberster Ebene und je Phase an, `implementation_set_phases` je Phase; beide stehen im JSON-Schema mit `description` („Werte für die Stations-Skripte des Projekts, z. B. {\"task\": \"GYMID-15\"}“).
- [x] Verletzte Regel (Schlüssel nicht `^[a-z][a-z0-9_]{0,31}$`, Wert > 200 Zeichen, > 20 Schlüssel, Wert kein String) wird mit einem Satz abgelehnt, der Schlüssel und Regel nennt; nichts wird angelegt.
- [x] `ImplementationView.vars` und `PhaseView.vars` (`BTreeMap<String, String>`) erscheinen in `implementation_get` mit `details: true`; `implementation-probe create` mit einer JSON-Datei samt `vars`, danach `show`, zeigt sie.
- [x] `implementation_set_phases` übernimmt `vars` der ersetzten kommenden Phasen; begonnene Phasen behalten ihre.
- [x] `implementation_complete_station` nimmt optional `bericht` (bis 20000 Zeichen, `MAX_BERICHT_CHARS` in `tools.rs`) an und reicht ihn als `Option<&str>` an `implementation::complete_station` durch; dort heißt der Parameter vorerst `_bericht` (noch ungenutzt; Phase 3 benennt ihn um und verwendet ihn).
- [x] `pnpm bindings` ist gelaufen, `pnpm check` (über `scripts/check.ps1`) ist grün.

## Checkliste

- [x] Migration anlegen und in `migrations.rs` eintragen.
- [x] `db/implementations.rs`: Spalte schreiben (`serde_json::to_string` der Map) und lesen (`serde_json::from_str`, leere/ungültige Zeichenkette → leere Map).
- [x] `model.rs`: Felder `vars` an `PhaseInput` (`#[serde(default)]`, `#[ts(optional)]` wie `description`), `PhaseView`, `ImplementationView`; Konstanten `MAX_VARS = 20`, `MAX_VAR_VALUE_CHARS = 200`; Prüffunktion `check_vars(&BTreeMap<String, String>) -> Result<(), String>` neben den übrigen Prüfungen.
- [x] `tools.rs`: `CreateArguments.vars`, Schemas, `CompleteArguments.bericht`, Längenprüfung mit `check_length("bericht", …, 0, MAX_BERICHT_CHARS)`.
- [x] `registry/implementation.rs::create_implementation` und der Weg von `set_phases` reichen `vars` bis zur Datenbank.
- [x] `pnpm bindings`, `scripts/check.ps1`.
- [x] Doc: `docs/glossary.md` Eintrag „Vars (Umsetzung)“ mit einem Satz; Commit nach `docs/conventions/commits.md`.

## Report-Back

Fertig am 2026-12-02. Prüfkette grün; keine Tests (Profil private).

- Migration `027_implementation_vars.sql`; auf einer Kopie der echten Datenbank (user_version 26 → 27) zeigt `implementation-probe show` die bestehende Umsetzung mit leeren Vars. `create` mit `vars` (Umsetzung und Phase) legt an und zeigt sie; Schlüssel mit Großbuchstaben und ein Wert, der kein Text ist, werden mit Feld, Schlüssel und Regel abgelehnt, ohne etwas anzulegen.
- Abweichung vom Plan: `check_vars(field, &serde_json::Map)` statt `&BTreeMap`, und `PhaseInput.vars` ist `Option<Map<String, Value>>` — nur so lässt sich „Wert kein String“ mit eigenem Satz ablehnen (ein BTreeMap<String,String> scheitert schon beim Lesen mit einer allgemeinen Meldung). `vars_of` wandelt die geprüfte Map in `BTreeMap<String, String>`. Zusätzlich Konstante `MAX_VAR_KEY_CHARS = 32`.
- `implementation::complete_station` nimmt `_bericht: Option<&str>` (ungenutzt bis Phase 3); der Tauri-Befehl übergibt `None`.
- Nicht geprüft: `implementation_set_phases` und `implementation_complete_station` mit `bericht` über den echten MCP-Zugang (nur Kompilierung und Probe der gemeinsamen Pfade); Schema-Schlüssel `propertyNames` in `vars` wird von der Claude-Kommandozeile nicht gegengeprüft.
