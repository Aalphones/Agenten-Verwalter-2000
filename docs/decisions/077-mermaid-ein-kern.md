# 077 — Mermaid: ein Kern für Review-Bericht und Artefakt-Betrachter

**Status:** angenommen · **Datum:** 2026-12-23 · ergänzt [ADR 047](047-artefakte-alle-dateitypen.md)

## Kontext

Mermaid-Text von Agenten wird im Review-Bericht, im Mermaid-Betrachter, im Markdown-Betrachter und in der Prüfung beim Einreichen verarbeitet. Aufräumen und Ausbessern gab es nur im Bericht; die Betrachter scheiterten an denselben Schreibfehlern. Die Betrachter sind Skripte ohne Bundler im abgeschotteten Rahmen ([ADR 026](026-artefakte.md), [ADR 047](047-artefakte-alle-dateitypen.md)) und können nichts aus `src/` importieren.

## Optionen

- **Kopie von Hand** im Betrachter-Skript — verworfen: die zwei Fassungen laufen unbemerkt auseinander.
- **Import über einen Bundler** (eigener Vite-Einstieg für die Betrachter) — verworfen: ein zweiter Bauschritt mit Ausgabe, die vor `cargo` vorhanden sein muss, für eine einzige Datei.
- **Erzeugte, eingecheckte Kopie** — gewählt: der vorhandene TypeScript-Compiler übersetzt die Quelle, kein neues Paket, `cargo` braucht kein Node.

## Entscheidung

`src/lib/mermaidCore.ts` ist die einzige Quelle für Aufräumen, Ausbessern und Zeichnen mit Ausbessern; sie kommt ohne `import` aus. `scripts/gen-viewer-mermaid.mjs` (`pnpm viewers`) erzeugt daraus `src-tauri/src/artifacts/viewers/mermaid-core.js`, das die Exporte als `window.mermaidCore` ablegt; `viewers::render` setzt es vor das Mermaid- und das Markdown-Skript. `pnpm viewers:check` steht am Anfang der Prüfkette und in CI.

Die Betrachter entfernen den Codeblock-Zaun, behalten aber `%%{init}%%`: ein Artefakt darf sein eigenes Thema setzen, weil dort keine App-Farben gelten. Im Bericht fliegt `init` weiter raus. Farbumrechnung und Diff-Ansichten bleiben im Bericht.

## Konsequenzen

- Wer `mermaidCore.ts` ändert, führt `pnpm viewers` aus und committet die Kopie mit.
- Ein `import` in der Quelle bräche die Betrachter erst im Browser; die Prüfkette fängt das nicht.
- Die Prüfung beim Einreichen (`src-tauri/src/report/mermaid_check.rs`) bleibt eine zweite Fassung: das MCP-Werkzeug kann kein JavaScript ausführen. Sie wird gegen dieselbe Fallliste geprüft wie der Kern.
