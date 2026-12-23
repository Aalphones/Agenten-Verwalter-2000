# Phase 2 — Erzeugte Kopie für die Betrachter

## Kontext

- Plan-README, Abschnitt „Kontrakt“ und „Von mir gesetzt“.
- `src/lib/mermaidCore.ts` (aus Phase 1).
- `src-tauri/src/artifacts/viewers/mod.rs` (`include_str!`, `render`, Muster `needs_tree`: ein Hilfsskript wird vor das Betrachter-Skript gesetzt).
- `src-tauri/src/artifacts/viewers/mermaid.js` (`drawDiagram`: `render`, Fehler-Element `ddiagram` entfernen, `viewer.setMeta`).
- `src-tauri/src/artifacts/viewers/markdown.js` (`drawDiagrams`: je Block `mermaid-<n>`, ungültiger Block bleibt Code).
- `src-tauri/src/artifacts/viewers/shell.html` (Platzhalter `__COMMON__`, `__SCRIPT__`).
- `docs/decisions/026-artefakte.md`, `docs/decisions/047-artefakte-alle-dateitypen.md` (abgeschotteter Rahmen, Bibliotheken per CDN).
- `package.json` (`scripts`, Kette `check`), `eslint.config.*` (ignoriert `src-tauri`), Prettier läuft nur über `src`.
- `docs/conventions/rust.md`, `docs/conventions/linting.md`.

## Abnahmekriterien

- `scripts/gen-viewer-mermaid.mjs` liest `src/lib/mermaidCore.ts`, übersetzt mit `typescript.transpileModule` (`module: CommonJS`, `target: ES2020`, Kommentare bleiben) und schreibt `src-tauri/src/artifacts/viewers/mermaid-core.js` in der Form: Kopfzeile aus dem Kontrakt, dann `(function () { const exports = {}; <übersetzter Code> window.mermaidCore = exports; })();`, Zeilenenden `\n`.
- Mit `--check` schreibt das Skript nichts, vergleicht (Zeilenenden normalisiert) und endet bei Abweichung mit Exit 1 und dem Satz `mermaid-core.js ist veraltet — pnpm viewers ausführen.`
- `package.json`: `"viewers": "node scripts/gen-viewer-mermaid.mjs"`, `"viewers:check": "node scripts/gen-viewer-mermaid.mjs --check"`; `check` beginnt mit `pnpm viewers:check && …`.
- `viewers/mod.rs`: `const MERMAID_CORE: &str = include_str!("mermaid-core.js");` und `fn needs_mermaid_core(kind)` (wahr für `Mermaid` und `Markdown`); `render` setzt `MERMAID_CORE` vor das Betrachter-Skript, wie `TREE`.
- `mermaid.js`: `drawDiagram` nimmt `window.mermaidCore.stripFence(source)`, zeichnet über `renderWithRepair(window.mermaid, …)` mit `removeStrays` = Entfernen von `d<id>` und `<id>`; bei Ausbesserung hängt `viewer.setMeta` ` · ${REPAIRED_TITLE} ${repairsText(…)}` an die Größenzeile; `%%{init}%%` bleibt unangetastet.
- `markdown.js`: `drawDiagrams` zeichnet jeden Block über `renderWithRepair`; bei Ausbesserung steht unter dem Schaubild ein `<p class="md-mermaid-note">` mit Titel und Satz (Stil: kleine, gedämpfte Schrift, in den vorhandenen `<style>` von `markdown.js`); ein auch nach Ausbesserung ungültiger Block bleibt wie heute als Code stehen.
- ADR `docs/decisions/077-mermaid-ein-kern.md` (Kontext, Optionen: Kopie von Hand · Import über Bundler · erzeugte, eingecheckte Kopie; Entscheidung; Konsequenzen inkl. „Rust-Prüfung bleibt zweite Fassung“).
- `pnpm check` grün; nach einer absichtlichen Änderung an `mermaidCore.ts` ohne `pnpm viewers` scheitert `pnpm viewers:check` mit dem Satz oben (einmal von Hand gefahren, Ergebnis im Report-Back, Änderung danach zurückgenommen).

## Checkliste

- [x] `scripts/gen-viewer-mermaid.mjs` schreiben (Fortschrittszeile nicht nötig, läuft unter einer Sekunde).
- [x] `pnpm viewers` ausführen, `mermaid-core.js` einchecken.
- [x] `package.json`-Skripte und `check`-Kette.
- [x] `viewers/mod.rs` erweitern.
- [x] `mermaid.js` und `markdown.js` umstellen.
- [x] Betrachter von Hand ansehen: eine `.mmd` mit `A[vault.ts (Baum)] --> B` im Artefakte-Ordner eines Vorhabens zeigt das Schaubild und den Hinweis; dasselbe als Block in einer `.md`.
- [x] ADR 077 schreiben.
- [x] Doc: `docs/code-map.md` (Artefakt-Betrachter: `mermaid-core.js` erzeugt aus `src/lib/mermaidCore.ts`), `docs/conventions/linting.md` (neuer erster Schritt `viewers:check`), `AGENTS.md`-Befehlstabelle (`pnpm viewers`).

## Report-Back

- Umgesetzt wie beschrieben. Zusätzlich: `pnpm viewers:check` läuft auch in `.github/workflows/check.yml`; `eslint.config.js` hat einen Block für `scripts/**/*.mjs`.
- Veraltet-Probe: nach einer angehängten Zeile in `mermaidCore.ts` ohne `pnpm viewers` endet `pnpm viewers:check` mit Exit 1 und dem Satz „mermaid-core.js ist veraltet — pnpm viewers ausführen.“; nach Rücknahme Exit 0.
- Sichtprobe headless im Browser (Seiten wie `viewers::render` zusammengesetzt, ohne Kommentar-Brücke und CSP des Artefakt-Servers, dunkles Thema): `.mmd` zeigt Schaubild und Hinweis; `.md` zeigt Schaubild mit Hinweis, der nicht ausbesserbare Block bleibt Code, der heile Block hat keinen Hinweis.
- Offen: nicht in der App selbst angesehen.
