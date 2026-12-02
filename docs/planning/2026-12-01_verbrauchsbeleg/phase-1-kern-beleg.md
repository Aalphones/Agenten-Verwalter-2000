# Phase 1 — Beleg aus dem Transkript im Core, Prüfprogramm

Rating: heikel (neuer Algorithmus, Kontrakt wird hier gebaut). Ergebnis: ein Rust-Modul, das aus dem Transkript einer Session den `ConsumptionReceipt` rechnet und als Markdown ausgibt, dazu das Prüfprogramm `consumption-probe`. Noch keine Befehle, keine Oberfläche, keine Datenbank.

## Kontext (vorher lesen)

- `README.md` dieses Plans: Abschnitte „Von mir gesetzt“, „Kontrakt“ (Typen, Themen).
- `artifacts/referenz/beleg.py` vollständig — die Rust-Fassung ist eine Portierung dieser Datei: `weighted`, `units`, `classify_tool`, `ATTACH_SUB`, `parse`, `attribute`, `carried`, `subagent_files`, `head`, `session`, `FALLBACK`.
- `docs/knowledge/claude-stream-json.md` Abschnitte „Ereignisse vom Agenten“ und „Cache, Kontingent, Zusammenfassung, Kosten“.
- `src-tauri/src/agents/claude/locate.rs` (`transcript_paths`, `config_dir`).
- Muster für ts-rs-Typen: `src-tauri/src/context/model.rs`.
- `docs/conventions/rust.md`, `docs/conventions/linting.md`.
- Vault-Fehlerklassen: `~/.claude/knowledge/werkzeuge/claude-code.md` → Abschnitt `## Fehlerklassen`, Bullet „Fortsetzungen melden den Gesamtstand, nicht den Zuwachs“. Für Rust gibt es keine Entity im Vault.

## Fakten zum Transkript (belegt am 2026-12-01, Claude Code 2.1.330/2.1.332)

- Datei `~/.claude/projects/<Ordner>/<Session-ID>.jsonl`; die Session-ID des Verwalters ist die der Kommandozeile. Unteragenten: `<Ordner>/<Session-ID>/subagents/agent-<id>.jsonl` mit `agent-<id>.meta.json` (`agentType`, `description`, `toolUseId`).
- Zeilenarten: `assistant` (eine Zeile je Inhaltsblock; mehrere Zeilen derselben `message.id` sind **ein** Aufruf, `usage` steht auf jeder Zeile, die Ausgabe-Tokens wachsen — den größten `output_tokens`-Wert nehmen), `user` (Text als String oder Blöcke `text`, `tool_result`, `image`), `attachment` (`attachment.type`, z. B. `instructions` mit `files[{path,content}]`, `skill_listing`, `mcp_instructions_delta` mit `addedNames`/`addedBlocks`), `api-request-shape` (`shape.system[]` und `shape.tools[]` — Systemprompt und Werkzeugdefinitionen), `cost-state` (`modelUsage.<modell>` mit `costUSD` und Token-Summen, über den Prozess aufsummiert), `system` mit `subtype: "compact_boundary"`.
- `message.model == "<synthetic>"` ist eine Fehler- oder Abbruchmeldung der Kommandozeile, **kein** Aufruf; ohne diese Regel entsteht ein Sprung von 0 auf den vollen Kontext.
- Der Kontext fällt nie ohne `compact_boundary` (kein Kürzen alter Werkzeug-Ergebnisse); nach einer Zusammenfassung gilt nur noch die Grundlast als mitgeschleppt.
- Ein geladener Skill steht als `user`-Textblock, der mit `Base directory for this skill: <Pfad>` beginnt; eine Zusammenfassung als Text, der mit `This session is being continued` beginnt.

## Soll dieser Phase (Beschreibung des Ergebnisses, kein Nachweis, keine Abnahme)

1. `cargo run --release --manifest-path src-tauri/Cargo.toml --example consumption-probe -- <Transkript.jsonl>` druckt eine Kopfzeile wie `beleg.py` (`<id8> Aufrufe <n> · <usd> $ · Start <k> · Spitze <k> · Grundlast <k> · Zusf. <n> · Neu-Schreiben <n> · Unteragenten <n>`), danach je Thema eine Zeile mit Anteil und den vier größten Untergruppen, dann `Summe Themen: <x> %`; Dauer in ms auf stderr.
2. Referenzwerte (Rechner des Benutzers; liegt ein Transkript nicht mehr vor, `beleg.py` gegen zwei aktuelle Transkripte fahren und vergleichen):
   - `39e89838-243e-4da9-bf4a-29384aa34a20`: Aufrufe 207, 35,13 $ ± 1 %, Start 68k, Spitze 791k, Zusammenfassungen 1, Neu-Schreiben 0, Unteragenten 2.
   - `a87bbb4f-df8e-4bce-931f-d95d201199d1`: Aufrufe 73, 4,11 $ ± 1 %, Start 48k, Spitze 249k, 1, 1, 0.
   - `adfb601f-95d5-4b27-a249-c64e7847cc81`: Aufrufe 73, 3,56 $ ± 1 %, Start 69k, Spitze 245k, 1, 2, 0.
   - Summe der Themen jeweils 100 % ± 0,5.
3. Für `39e89838…` (24 MB) unter 2 s im Release-Bau.
4. `--md kurz` druckt höchstens 4 000 Zeichen; `--md voll` druckt alle Abschnitte in der Reihenfolge unten.
5. Jeder `tool_use` und sein `tool_result` landen im selben Thema, derselben Untergruppe und demselben Eintrag; der Eintrag zählt einen Aufruf, nicht zwei.
6. ADR 080 liegt vor.

## Checkliste

- [ ] `src-tauri/src/consumption/model.rs`: alle Typen aus dem Kontrakt außer `CompareFilter`/`CompareView` und Unterteilen (die kommen in Phase 3), mit `#[derive(Serialize, TS)]`, `#[serde(rename_all = "camelCase")]` und `#[ts(export)]` wie in `src-tauri/src/context/model.rs`. `comparison` bleibt in dieser Phase leer, `stage` = `"Session"`, `own_runs` leer.
- [ ] `src-tauri/src/consumption/weights.rs`: Gewichte (Eingabe 1, 1 h 2, 5 min 1,25, Lesen 0,1, Ausgabe 5), `CHARS_PER_TOKEN = 3.6`, `REWRITE_MIN_TOKENS = 2000`, `PAUSE_MINUTES = 55`, Ersatzfaktoren je Modellfamilie (opus 2.96e-6, sonnet 1.53e-6, haiku 0.51e-6, fable 5.62e-6; unbekannt → sonnet) mit Kommentar „Median über 14 Tage, gemessen 2026-12-01“.
- [ ] `src-tauri/src/consumption/classify.rs`: Portierung von `classify_tool`, `is_rule_path`, `skill_of_path`, Themen-Konstanten (Namen exakt wie im Kontrakt), Anhang-Beschriftungen: vor dem ersten Aufruf `skill_listing` → „Skill-Liste“, `deferred_tools_record`/`deferred_tools_delta`/`agent_listing_delta` → „Werkzeug-Listen“, `output_style`/`output_style_instructions` → „Ausgabestil“, `mcp_instructions_delta` → „MCP-Anweisungen“ (je Server), `instructions`/`nested_memory` → „Anweisungen“ (je Datei), alles andere → „Sonstiges“; nach dem ersten Aufruf Thema „Hinweise des Systems“ mit Untergruppen `prompt_snapshot` → „Prompt-Schnappschuss“, `environment` → „Umgebung“, `hook_success`/`hook_additional_context` → „Hook-Ausgabe“, `invoked_skills` → „Aufgerufene Skills“, `edited_text_file` → „Datei geändert“, `todo_reminder` → „Aufgaben-Erinnerung“, `output_style` → „Erinnerung Ausgabestil“, sonst der Typname; `instructions`/`nested_memory` nach dem ersten Aufruf → „Anweisungen & Skills“ / „Anweisungen nachgeladen“. Befehls-Untergruppen mit denselben regulären Ausdrücken wie in `beleg.py` (Kiste `regex` ist vorhanden).
- [ ] `src-tauri/src/consumption/transcript.rs`: Portierung von `parse` — Datei zeilenweise mit `BufReader` lesen, je Zeile `serde_json::Value`, nie die ganze Datei als String; unlesbare Zeilen überspringen; `api-request-shape` nur die erste; `cost-state`: Faktor je Modell = `costUSD` / Gewichts-Tokens, der letzte gewinnt (Bullet „Fortsetzungen melden den Gesamtstand“: nie addieren); `<synthetic>` überspringen; gleiche `message.id` zusammenführen, größter `output_tokens`.
- [ ] `src-tauri/src/consumption/attribute.rs`: Portierung von `attribute` und `carried` samt Neu-Schreiben mit Grund (`"nach Zusammenfassung"`, `"nach <n> min Pause (Cache abgelaufen)"`, `"Cache-Anfang verändert"`).
- [ ] `src-tauri/src/consumption/receipt.rs`: Portierung von `session` → `ConsumptionReceipt` (Unteragenten über `subagent_files`, Einträge je Untergruppe höchstens 40 plus `more`, `top` 25, `repeated` 15, Betrag in Dollar).
- [ ] `src-tauri/src/consumption/render.rs`: `pub fn render_markdown(receipt: &ConsumptionReceipt, detail: Detail) -> String`, `Detail::Short` (Kopf mit Kennzahlen, Abrechnung, Themen mit Anteil und je zwei größten Untergruppen, 10 teuerste Blöcke; höchstens 4 000 Zeichen, sonst Blöcke kürzen) und `Detail::Full` (Kopf, Abrechnung, Themen mit allen Untergruppen und je 10 Einträgen, 25 teuerste Blöcke, Mehrfach gelesen, Unteragenten, Neu-Schreiben, Zusammenfassungen, Läufe des Verwalters, Vergleich, Abschnitt „Methode“ mit zwei Sätzen: Gewichte und „Tokens je Block geschätzt aus dem Zuwachs zwischen zwei Aufrufen“). Zahlen deutsch formatiert (`35,13 $`, `68k`, `5,4 %`).
- [ ] `src-tauri/src/consumption/mod.rs`: `pub fn receipt_from_transcript(path: &Path) -> Result<ConsumptionReceipt, String>`, `pub fn transcript_of(session_id: &str) -> Option<PathBuf>` (erste `.jsonl` aus `locate::transcript_paths`). Fehlersätze: „Für diese Session gibt es keinen Verlauf der Claude-Kommandozeile.“, „Verlauf nicht lesbar: <Grund>“.
- [ ] `src-tauri/src/lib.rs`: `pub mod consumption;`.
- [ ] `src-tauri/examples/consumption-probe.rs`: `-- <Transkript.jsonl> [--md kurz|voll] [--json]`.
- [ ] `docs/decisions/080-verbrauchsbeleg.md` (10 Zeilen): Kontext, Optionen (Transkript nachträglich lesen / stream-json mitschreiben), Entscheidung, Konsequenzen (internes Format, Schätzung je Block, Rückwirkung).
- [ ] `docs/knowledge/claude-stream-json.md`: neuer Abschnitt „Transkript-Datei“ mit den Fakten oben.
- [ ] `AGENTS.md` Befehlstabelle: Zeile für `consumption-probe`.
- [ ] `docs/code-map.md`: Zeile „Verbrauch (Beleg je Session, Vergleich)“ mit `src-tauri/src/consumption/`; `docs/glossary.md`: Verbrauchsbeleg, API-Gegenwert, Grundlast, Mitschleppen, Neu-Schreiben, Thema (Verbrauch).
- [ ] `powershell -File scripts/check.ps1` grün.
