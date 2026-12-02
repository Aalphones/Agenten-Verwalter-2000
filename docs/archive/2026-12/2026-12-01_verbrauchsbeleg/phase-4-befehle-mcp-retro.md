# Phase 4 — Befehle, MCP-Werkzeuge, Retro-Dateien

Rating: standard. Status: complete. Ergebnis: die Oberfläche kann Beleg, Umsetzung und Vergleich abrufen; Agenten bekommen `consumption_receipt`, `consumption_compare`, `consumption_mark`; der Retro-Lauf schreibt `verbrauch-<N>.md` und `verbrauch.md`.

## Kontext (vorher lesen)

- `README.md`: „Kontrakt“ (Befehle, Werkzeuge, Ereignis, Dateien).
- Muster Befehle mit Hintergrund-Arbeit: `src-tauri/src/commands/report.rs`; Registrierung im `invoke_handler` in `src-tauri/src/lib.rs`; Wrapper-Muster `src/lib/report.ts`; `pnpm bindings`.
- Muster MCP-Satz: `src-tauri/src/artifacts/tools.rs` (Trait `ToolSet` in `src-tauri/src/mcp_access/tools.rs`), Registrierung in `tool_sets` in `src-tauri/src/mcp_access/mod.rs`; Probe `src-tauri/examples/mcp-probe.rs`.
- Retro-Lauf: `run_retro` in `src-tauri/src/sessions/registry/retro.rs`, Werkzeug-Spur `src-tauri/src/retro/tools.rs` und `tools_report.rs` (`spur-<N>.md`, `werkzeuge.md`), `is_retro_session` in `src-tauri/src/retro/transcript.rs`; Probe `src-tauri/examples/retro-probe.rs`; ADR 028 und 062.
- Ergebnis von Phase 1–3.

## Soll dieser Phase (Beschreibung des Ergebnisses, kein Nachweis, keine Abnahme)

1. Befehle `consumption_session`, `consumption_implementation`, `consumption_compare`, `consumption_backfill`, `consumption_mark_add`, `consumption_mark_remove` laufen über `tauri::async_runtime::spawn_blocking`; Bindings und Wrapper `src/lib/consumption.ts` (inkl. `onConsumptionBackfill`) existieren.
2. Zwischenspeicher: ein zweiter `consumption_session` derselben Session ohne Änderung am Verlauf antwortet in unter 50 ms (Dauer im Log der Probe `consumption-probe -- cache <Transkript>`, die zweimal rechnet und beide Zeiten druckt).
3. `mcp-probe … call consumption_receipt {}` aus einer Session liefert Markdown mit höchstens 4 000 Zeichen; `{"session": <Nr>}` den Beleg einer anderen Session desselben Vorhabens; `{"implementation": "<ID>"}` den einer Umsetzung des Vorhabens; eine Nummer außerhalb des Vorhabens → Fehlersatz „Diese Session gehört nicht zu deinem Vorhaben.“
4. `call consumption_compare {"stage": "Umsetzung"}` liefert höchstens 6 000 Zeichen: Kennzahlen, Marken der letzten 30 Tage mit Wirkung für `usd` und `start`, Skill-Größen.
5. `call consumption_mark {"label": "Test"}` legt eine Marke mit heutigem Datum und `created_by` = Session-ID an und antwortet „Marke gesetzt: <Datum> · <Text>“.
6. `retro-probe -- <Kopie> <Session-ID> --verbrauch <Ordner>` schreibt `verbrauch-<N>.md` je aktiver Session des Vorhabens und `verbrauch.md`; der echte Retro-Lauf schreibt dieselben Dateien neben `spur-<N>.md`; Retro-Sessions selbst fehlen.

## Checkliste

- [x] `src-tauri/src/commands/consumption.rs` mit den sechs Befehlen; `ConsumptionCache` (Session-ID → Länge, Änderungszeit, Beleg) als verwalteter Zustand in `lib.rs`; `consumption_compare` startet `start_backfill`, wenn Zeilen fehlen, und liefert den aktuellen Stand (mit `backfill.running`).
- [x] `src/lib/consumption.ts`: `loadSessionConsumption`, `loadImplementationConsumption`, `loadConsumptionCompare`, `startConsumptionBackfill`, `addConsumptionMark`, `removeConsumptionMark`, `onConsumptionBackfill`.
- [x] `src-tauri/src/consumption/tools.rs`: `ConsumptionTools` mit den drei Werkzeugen; Beschreibungen kurz (je höchstens 300 Zeichen), weil sie Grundlast sind; Ausgabe aus `render.rs` (`render_markdown`, neu `render_compare(view, max_chars)`, `render_implementation(view)`); Auflösung `session` = Nummer im Vorhaben der aufrufenden Session.
- [x] `mcp_access/mod.rs` `tool_sets`: `ConsumptionTools` eintragen.
- [x] Retro: in `run_retro` nach den Werkzeug-Spuren je Session `verbrauch-<N>.md` (`render_markdown(Full)` samt Vergleichszeilen) und einmal `verbrauch.md` (`render_retro_overview`): Tabelle der Sessions (N, Name, Stufe, Modell, Aufrufe, Betrag, Start, Spitze, größtes Thema, ggü. Stufe), Themen über alle Sessions, Skills über alle Sessions (Skill, Sessions, Ladungen, Tokens je Ladung, Betrag samt Mitschleppen), Dateien, die in mindestens zwei Sessions gelesen wurden, Läufe des Verwalters des Vorhabens, Marken der letzten 30 Tage mit Wirkung (Filter „alle Stationen“, Kennzahlen `usd` und `start`), Abschnitt „Methode“. Fehler beim Rechnen einer Session → eine Zeile in `verbrauch.md`, kein Abbruch.
- [x] `retro-probe`: Schalter `--verbrauch <Ordner>`.
- [x] `docs/code-map.md`: Befehle, Wrapper, MCP-Satz, Retro-Dateien in der Zeile „Verbrauch“ und in „Vorhaben-Retro“; `docs/glossary.md`: Retro um `verbrauch-<N>.md`/`verbrauch.md`; ADR 028 bekommt einen Nachtrag „Verbrauch“ (zwei Sätze); `AGENTS.md`: Probe-Modi.
- [x] `powershell -File scripts/check.ps1` grün.
