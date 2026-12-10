# Phase 3 — Retro nennt das echte Modell

Rating: standard.

## Kontext

Heute steht in jedem Retro-Bericht der Claude-Name der Session (`SessionState.model: ModelId`), auch wenn die Session unter Codex oder LM Studio lief (ADR 079: das Claude-Modell bleibt dort unberührt, wirkt aber nicht). Fundstellen, alle gelesen:

- `src-tauri/src/sessions/registry/retro.rs`: `PreparedSession.model: ModelId` (Zeile 51), `prepare_session` liest `(state.name, state.status, state.model)` (Zeile 239–245), zwei Fehlerzweige und der Normalzweig setzen `model` (Zeilen 255, 282 und weiter unten), `SessionResult { model: session.model, … }` (Zeile 194), Verbrauchsziel `model: session.model.cli_id().to_owned()` (Zeile 162).
- `src-tauri/src/retro/findings.rs`: `SessionResult.model: ModelId` (Zeile 17), Kopfzeile „Modell: …“ in `push_session` (Zeile 55–58, `session.model.cli_id()`), `use crate::agents::event::ModelId;` (Zeile 2).
- `src-tauri/src/retro/transcript.rs`: `session_file(…, model: ModelId, …)` (Zeile 98–123, Zeile 118 `model.cli_id()`).
- `src-tauri/src/consumption/retro.rs:184–207`: `entry.target.model` ist nur der Anzeigetext, wenn keine Quittung vorliegt (kein Preisschlüssel) — der Zeichenfolge-Typ bleibt.
- `SessionState` (`src-tauri/src/sessions/registry.rs:249`) trägt `model`, `codex_model: Option<String>` (`None` = Standardmodell von Codex), `operating_mode: OperatingMode` (`crate::settings::model::OperatingMode`), `local_model: Option<String>`.
- Fehlerklassen Rust: keine einschlägig.

## Zielform (entschieden)

Neue Funktion in `src-tauri/src/retro/model.rs`:

```rust
/// Das Modell, das die Session tatsächlich nutzt; das Claude-Modell gilt nur in den Betriebsarten Claude.
pub fn session_model_label(
    mode: OperatingMode,
    claude: ModelId,
    codex: Option<&str>,
    local: Option<&str>,
) -> String
```

Regel: `Claude` → `claude.cli_id()`; `Codex` → die Kennung aus `codex`, sonst `"Codex-Standardmodell"`; `ClaudeCodeLocal` und `Standalone` → die Kennung aus `local`, sonst `"LM-Studio-Modell"`. Leere Zeichenketten zählen als fehlend. Anzeigetext in der Kopfzeile bleibt „Modell: <Wert>“.

`PreparedSession.model`, `SessionResult.model` und der Parameter von `session_file` werden `String` (Parameter `&str`); die Anzeigestellen verwenden den String direkt, `use ModelId` entfällt dort, wo er ungenutzt wird (Clippy meldet es).

## Checkliste

- [x] `session_model_label` in `retro/model.rs` angelegt, mit Unit-Test in derselben Datei (vier Fälle: Claude, Codex mit Kennung, Codex ohne Kennung, lokal ohne Kennung).
- [x] `prepare_session` liest zusätzlich `state.operating_mode`, `state.codex_model`, `state.local_model` in derselben Sperre und baut den Text; alle drei `PreparedSession`-Zweige setzen ihn.
- [x] `SessionResult.model`, `findings.rs` und `session_file` auf den Text umgestellt; Verbrauchsziel (`RetroConsumptionTarget.model`) bekommt denselben Text.
- [x] `cargo test --manifest-path src-tauri/Cargo.toml retro` grün; `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1` grün.
- [x] `docs/code-map.md`/`docs/glossary.md`: nur nachziehen, wenn dort die Retro-Kopfzeile beschrieben ist.
- [x] Commit nach `docs/conventions/commits.md`.

## AK

- Eine Session mit `operating_mode = Codex` und `codex_model = Some("gpt-6.2-sol")` erscheint in `befunde.md` und `session-<N>.md` mit „Modell: gpt-6.2-sol“.
- Eine Claude-Session erscheint unverändert mit ihrem Claude-Namen.
- Keine Stelle im Retro-Pfad ruft für Codex- oder lokale Sessions noch `ModelId::cli_id()` der Session auf.

## Report-Back

- `session_model_label` in `retro/model.rs` mit Test; `PreparedSession.model`, `SessionResult.model` und das Verbrauchsziel sind `String`, `session_file` nimmt `&str`. `prepare_session` baut den Text einmal unter der ersten Sperre und nutzt ihn in allen drei Zweigen.
- Zusätzlich `examples/retro-probe.rs` umgestellt (rief `session_file` und das Verbrauchsziel noch mit `ModelId` auf; sonst brach `clippy --all-targets`).
- `scripts/check.ps1` grün, `cargo test` 85 Tests grün. `code-map.md`/`glossary.md` beschreiben die Kopfzeile nicht, nichts nachzuziehen.
- 🟡 Nur per Test und Prüfkette belegt, nicht in einer echten Codex-Retro gesehen (Phase 5 deckt die Probe ab).
