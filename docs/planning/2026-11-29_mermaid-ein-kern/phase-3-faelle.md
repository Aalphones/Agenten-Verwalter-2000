# Phase 3 — Gemeinsame Fallliste und Proben

## Kontext

- Plan-README, Abschnitt „Kontrakt“.
- `src-tauri/src/report/mermaid_check.rs` (`pub fn problems`).
- `src-tauri/src/artifacts/viewers/mermaid-core.js` (aus Phase 2; `window.mermaidCore`).
- Muster für Proben: `src-tauri/examples/report-probe.rs` und die Befehlstabelle in `AGENTS.md`.
- Vault `werkzeuge/mermaid.md`, Abschnitt „Fehlerklassen“ (Einstiegsdateien in `dist/` sind Stubs; `mermaid.core.mjs` lädt aus `node_modules/mermaid/dist/`).
- Mermaid ohne Browser: `mermaid.parse` endet nach erfolgreichem Einlesen mit `DOMPurify.addHook is not a function` — das gilt als „gelesen“, jeder andere Fehler als „nicht lesbar“.

## Abnahmekriterien

- `src-tauri/src/report/mermaid_cases.txt`: Fälle getrennt durch Kopfzeilen `=== <name> | kern: <durch|abgewiesen> | zeichnen: <lesbar|ausgebessert|kaputt>`, darunter der Mermaid-Text. Mindestens diese Fälle: Schaubild aus dem Screenshot (Diff-Marker, Doppelpunkt im Text), schon gequotete Texte, Sequenz mit `alt x; y`, `End` großgeschrieben, Zaun, `init`-Kopf, Klammer im Knotentext, Klammer im Kantentext, `end` als Knoten, `;` in Sequenz-Nachricht, `;` im Knotentext (`kern: durch`, `zeichnen: lesbar`), `|` im Knotentext.
- `src-tauri/examples/mermaid-probe.rs` liest die Datei (Pfad als Argument), ruft `verwalter_lib::report::mermaid_check::problems` (Crate-Pfad wie in `report-probe.rs`) und druckt je Fall `[i/n] <name>: soll <x> ist <y>` und am Ende `<k> Abweichungen`; Exit 1 bei Abweichungen.
- `scripts/mermaid-probe.mjs` lädt `mermaid-core.js` (per `vm` mit einem `window`-Objekt) und `node_modules/mermaid/dist/mermaid.core.mjs`, wendet `stripFence` und `stripInit` an, liest mit `mermaid.parse`, bei „nicht lesbar“ nach `repairSyntax` erneut, und druckt je Fall `[i/n] <name>: soll <x> ist <y>` und am Ende `<k> Abweichungen`; Exit 1 bei Abweichungen.
- Beide Proben laufen mit 0 Abweichungen.
- `AGENTS.md`-Befehlstabelle nennt beide Proben mit Aufruf und Ausgabe.

## Checkliste

- [ ] Fallliste anlegen (Fälle aus `docs/planning/2026-11-29_mermaid-ein-kern/` README und AK oben).
- [ ] `examples/mermaid-probe.rs` schreiben; `cargo clippy --all-targets -- -D warnings` grün.
- [ ] `scripts/mermaid-probe.mjs` schreiben.
- [ ] Beide Proben fahren, Ausgabe im Report-Back.
- [ ] Doc: `AGENTS.md` (zwei Zeilen Befehlstabelle), `docs/code-map.md` (Fallliste und Proben in der Bericht-Zeile).

## Report-Back
