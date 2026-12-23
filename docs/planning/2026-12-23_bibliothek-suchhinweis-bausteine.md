# Bibliothek: Suchhinweis an jede Session, Bausteine in der Mini-Retro

| Phase | Inhalt | Rating | Status |
|---|---|---|---|
| 1 | Server-Anweisung der Vault-Werkzeuge, Rubrik „Wiederverwendbare Bausteine“ in der Mini-Retro, Doku, Release | standard | pending |

## Anlass

Die Bibliothek wird gefüllt, aber kaum befragt, und was Sessions an Wiederverwendbarem hervorbringen, kommt in keiner Retro an. Befund vom 23.12.2026:

- Die Regel „vor dem Bauen suchen“ steht nur in `_vault/AGENTS.md` innerhalb der Bibliothek. Keine Session lädt diese Datei. Stationen bekommen über die erste Nachricht bis zu drei Treffer (ADR 068), freie Sessions nichts. Von den Skills des Benutzers ruft nur der Entwurfs-Skill `vault_search` auf.
- Die Mini-Retro sammelt je Session `facts` („neue technische Fakten über Werkzeuge, Bibliotheken oder Systeme“). Entwurfsmuster, Rezepte, Skripte, Snippets und Vorlagen haben keine Rubrik, also sieht die Auswertung (`session-review`) sie nicht.

Der Skill `session-review` legt solche Bausteine seit dem 23.12.2026 nach Rückfrage in `_vault/inbox/` ab und nennt die neue Rubrik als Quelle, „sofern vorhanden“. Dieser Plan liefert die zwei Bausteine im Verwalter dazu.

## Finale Akzeptanzkriterien

1. Ist die Bibliothek eingerichtet und eingeschaltet (`VaultTools::offered` liefert `true`), enthalten die Server-Anweisungen des MCP-Zugangs (`instructions` in der Antwort auf `initialize`) den Text `VAULT_INSTRUCTIONS` aus Phase 1, wörtlich. Ist sie es nicht, fehlt der Text.
2. Der Text der Design-Werkzeuge (`design/tools.rs`, `INSTRUCTIONS`) steht unverändert daneben; beide sind durch eine Leerzeile getrennt (leistet `mcp_access/rpc.rs` → `instructions` schon heute).
3. `SESSION_SCHEMA` hat ein Pflichtfeld `patterns`: Liste von Objekten mit genau `pattern` und `quote` (beide Zeichenkette, beide Pflicht, `additionalProperties: false`).
4. `SESSION_SYSTEM_PROMPT` beschreibt `patterns` mit dem Satz aus Phase 1, wörtlich, zwischen der Beschreibung von `facts` und der von `open`.
5. `befunde.md` zeigt je Session zwischen „Neue technische Fakten“ und „Offen geblieben“ die Rubrik `### Wiederverwendbare Bausteine`, je Eintrag `- <pattern> · „<quote>“`, bei leerer Liste den vorhandenen Leertext (`EMPTY_LIST`).
6. Eine Antwort der Mini-Retro ohne das Feld `patterns` wird weiter gelesen (leere Liste), wie heute bei `tokenLevers`.
7. `scripts/check.ps1` endet mit `exit 0`; vorhandene Rust-Tests grün.
8. Glossar und `docs/konzept-vault.md` sind nachgezogen (Checkliste Phase 1), Plan archiviert, Release mit `scripts/release.ps1`.

## Von mir gesetzt

- **Ein Hinweis in den Server-Anweisungen statt einer Zeile in den Skills des Benutzers** — die Werkzeuge gibt es nur im Verwalter, und die Server-Anweisungen stehen dort in jeder Session im Systemprompt, auch wenn ein Projekt eigene Skills mitbringt, die die Skills des Benutzers ersetzen.
- **Der Hinweis nennt nur das Suchen, nicht das Ablegen** — der Verwalter liest die Bibliothek nur (ADR 068); abgelegt wird über die Retro nach Rückfrage.
- **`under: "_vault"` im Hinweis** — die Suche findet sonst auch Skills, Memories und Anweisungen (Probe 23.12.2026: Suche nach „Fehlerklassen“ lieferte 5 Treffer, alle unter `skills/`). `_vault` ist im Code schon fester Ort (`design/tools.rs` schreibt nach `_vault/design/`).
- **Rubrik als eigenes Feld `patterns`, nicht als erweiterte Beschreibung von `facts`** — ein Fakt wird nachgeschlagen, ein Baustein nachgebaut; die Auswertung schickt sie an zwei Orte (Wissens-Vault und Bibliothek).
- **`patterns` steht in `required` des Schemas und trägt im Typ `#[serde(default)]`** — dasselbe Paar wie bei `tokenLevers`: das Modell muss das Feld liefern, eine ältere oder abweichende Antwort scheitert trotzdem nicht.
- **Keine Vorschlagsliste im Verwalter** (Plan D aus `docs/konzept-vault.md`, Abschnitt 20) — die Rubrik ist nur die Zulieferung an die Auswertung; Kandidaten lokal sammeln und per Klick übernehmen bleibt ein eigener Plan.
- **Kein ADR, keine Migration** — genutzt wird die vorhandene Schnittstelle `ToolSet::instructions` (wie die Design-Werkzeuge, ADR 091) und das vorhandene Muster der Rubriken; nichts wird gespeichert.
- **Eine Phase, eine Station** — vier Rust-Dateien und zwei Doku-Dateien; eine zweite Session kostete mehr Grundlast als die Arbeit.

## Konfidenz

- 🟡 Ob Agenten wegen des Hinweises tatsächlich suchen, zeigt erst der Betrieb. Prüfweg danach: in der Werkzeug-Retro (`werkzeuge.md`) die Aufrufe von `vault_search` außerhalb von Entwurfs-Sessions zählen. Kein Check vorab möglich.
- 🟡 Die App darf für die Prüfung nicht gestartet werden (echter Datenordner). AK 1 und 2 werden am Code belegt, nicht über `mcp-probe` (die braucht die laufende App); Report-Back nennt das als „Laufzeit ungeprüft“.
- 🟡 Der Hinweis kostet in jeder Session im Verwalter 407 Zeichen Systemprompt. Der Text unten ist darauf gekürzt; nicht erweitern.
- Fehlerklassen geprüft (Rust, `knowledge/sprachen/rust.md` → `## Fehlerklassen`): „Release-only-Kompilierfehler“ ist einschlägig als Verbot — kein Code hinter `#[cfg(debug_assertions)]`; „Cargo-Beispiele unter Windows“ nicht einschlägig (keine neue Probe).
- Belegt am Code: `SessionFindings` wird nirgends als Literal gebaut (Suche nach `SessionFindings {` trifft nur die Definition), ein neues Feld bricht also keinen Test. Die Rubrik-Namen stehen in keiner Doku außerhalb des Archivs (Suche nach „Neue technische Fakten“ trifft nur `retro/findings.rs`).

## Phase 1 — Hinweis, Rubrik, Doku, Release

### Kontext

Lesen, bevor die erste Zeile geändert wird:

- `src-tauri/src/vault/tools.rs` Zeilen 24–30 (Konstanten) und 52–114 (`impl ToolSet for VaultTools`).
- `src-tauri/src/design/tools.rs` Zeilen 30–32 und 137–139 — das Muster: Konstante `INSTRUCTIONS`, Methode `instructions`.
- `src-tauri/src/mcp_access/tools.rs` Zeilen 18–23 (Vorgabe der Methode) und `src-tauri/src/mcp_access/rpc.rs` Zeilen 82–91 (Zusammenbau); beide bleiben unverändert.
- `src-tauri/src/retro/prompt.rs` Zeilen 12 und 14, `src-tauri/src/retro/model.rs` Zeilen 55–102, `src-tauri/src/retro/findings.rs` Zeilen 1–2 und 109–117.
- `docs/conventions/rust.md`, `docs/conventions/commits.md`, `docs/conventions/releases.md`.
- Fehlerklassen: `~/.claude/knowledge/sprachen/rust.md`, nur der Abschnitt `## Fehlerklassen`.
- 🔴 Die App nicht starten, weder `pnpm tauri dev` noch die gebaute exe; sie arbeitet auf dem echten Datenordner.
- Keine neuen automatisierten Tests (Profil des Projekts).

### Akzeptanzkriterien der Phase

Die finalen Akzeptanzkriterien 1 bis 8 oben.

### Checkliste

**Hinweis**

- [ ] `src-tauri/src/vault/tools.rs`: nach `GET_DESCRIPTION` die Konstante einfügen, mit Doc-Kommentar „Steht in den Server-Anweisungen des MCP-Zugangs (`initialize`).“:

  ```rust
  const VAULT_INSTRUCTIONS: &str = "Bibliothek: Suche einmal mit vault_search (under: \"_vault\"), bevor du (1) etwas planst oder baust, das es als Snippet, Rezept, Vorlage, Skript oder Entwurf schon geben könnte, (2) einen Fehler untersuchst, der nach einer Falle von Werkzeug, Sprache oder Umgebung aussieht. Treffer gezielt mit vault_get laden, anpassen statt blind kopieren und den Pfad im Ergebnis nennen. Kein Treffer: ohne weiterarbeiten.";
  ```

- [ ] Im `impl ToolSet for VaultTools` zwischen `offered` und `unavailable_message` einfügen:

  ```rust
  fn instructions(&self) -> Option<&'static str> {
      Some(VAULT_INSTRUCTIONS)
  }
  ```

**Rubrik**

- [ ] `src-tauri/src/retro/prompt.rs`, `SESSION_SYSTEM_PROMPT`: direkt hinter dem Satz, der mit „fact = der Fakt, ein Satz.“ endet, einfügen: ` patterns: wiederverwendbare Bausteine, die in der Sitzung entstanden sind oder angewandt wurden und in einem anderen Projekt wieder taugen — ein Entwurfsmuster, eine Schrittfolge für ein wiederkehrendes Problem, ein Skript, ein Snippet oder eine Vorlage; pattern = was der Baustein löst, ein Satz, ohne projektspezifische Namen. Gewöhnlicher Projektcode und einmalige Handgriffe gehören nicht dazu.`
- [ ] `src-tauri/src/retro/prompt.rs`, `SESSION_SCHEMA`: in `properties` hinter `facts` einfügen `"patterns":{"type":"array","items":{"type":"object","properties":{"pattern":{"type":"string"},"quote":{"type":"string"}},"required":["pattern","quote"],"additionalProperties":false}}` und in der obersten `required`-Liste `"patterns"` hinter `"facts"`.
- [ ] `src-tauri/src/retro/model.rs`: in `SessionFindings` hinter `facts` das Feld `#[serde(default)] pub patterns: Vec<Pattern>,`; hinter der Definition von `Fact` den Typ `Pattern` mit denselben Ableitungen wie `Fact` und den Feldern `pub pattern: String` und `pub quote: String`.
- [ ] `src-tauri/src/retro/findings.rs`: `Pattern` in die `use`-Zeile aufnehmen; zwischen dem Block „Neue technische Fakten“ und „Offen geblieben“ einen `push_rubric`-Aufruf mit der Überschrift `"Wiederverwendbare Bausteine"`, der Liste `&findings.patterns` und der Darstellung `format!("{} · „{}“", one_line(&item.pattern), one_line(&item.quote))`.

**Prüfen**

- [ ] `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1 -LogPath <Scratchpad>\check.log` → `exit 0`.
- [ ] `cargo check --release --manifest-path src-tauri/Cargo.toml` → ohne Fehler (Fehlerklasse Release-only).
- [ ] AK 1 bis 6 je mit Fundstelle `datei:zeile` im Report-Back belegen; für AK 3 die Schema-Konstante mit einem JSON-Parser prüfen (z. B. den Inhalt der Konstante in eine Datei im Scratchpad kopieren und mit `node -e` einlesen), nicht nur lesen.

**Doku**

- [ ] `docs/glossary.md`, Zeile **Vault-Werkzeuge**: anhängen „Sind sie angeboten, steht in den Server-Anweisungen des MCP-Zugangs der Hinweis, vor dem Planen, Bauen und bei der Fehlersuche einmal unter `_vault` zu suchen.“
- [ ] `docs/glossary.md`, Zeile **Mini-Retro**: anhängen „Rubriken: Korrekturen, Fehlversuche, wirksame Regeln, Behauptungen ohne Beleg, neue technische Fakten, wiederverwendbare Bausteine, Offenes, Verbrauch.“
- [ ] `docs/konzept-vault.md`, Abschnitt 20, Punkt 4 („D — Wissenskandidaten aus Retros“): anhängen „**Zulieferung vorgezogen:** die Mini-Retro sammelt je Session wiederverwendbare Bausteine (`patterns`), der Skill `session-review` legt sie nach Rückfrage in `inbox/` ab; die Vorschlagsliste im Verwalter bleibt offen.“
- [ ] `docs/code-map.md`: nur ändern, falls eine Zeile die Rubriken der Mini-Retro oder die Server-Anweisungen aufzählt (Suche nach `instructions` und `befunde`); sonst unverändert lassen und das im Report-Back sagen.

**Abschluss**

- [ ] Commit(s) nach `docs/conventions/commits.md`: Code und Doku in einem `feat`-Commit.
- [ ] Bottom-Sektionen füllen, Plan nach `docs/archive/2026-12/` verschieben, `STATE.md` nachziehen.
- [ ] `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version <nächste Minor-Version nach docs/conventions/releases.md>`.

### Report-Back

## Summary

## Files touched

## Commits

## Deviations from plan

## Follow-ups
