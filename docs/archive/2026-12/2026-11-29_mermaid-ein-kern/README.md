# Mermaid: ein Kern für Review-Bericht und Artefakt-Betrachter

Mermaid wird heute an vier Stellen verarbeitet: im Review-Bericht (React, `src/features/report/`), in den Artefakt-Betrachtern für Mermaid-Dateien (`src-tauri/src/artifacts/viewers/mermaid.js`) und für Markdown (`markdown.js`), und in der Prüfung beim Einreichen (`src-tauri/src/report/mermaid_check.rs`). Aufräumen und Ausbessern gibt es nur im Bericht; die Betrachter scheitern an denselben Schreibfehlern. Ziel: eine Quelle für die Verarbeitung, aus der die Betrachter eine erzeugte Kopie bekommen. Entscheidung und Gründe: ADR 077 (entsteht in Phase 2).

## Phasen

| # | Phase | Datei | Rating | Status |
|---|---|---|---|---|
| 1 | Gemeinsamer Kern, Bericht zieht um | [phase-1-kern.md](phase-1-kern.md) | standard | complete |
| 2 | Erzeugte Kopie für die Betrachter | [phase-2-betrachter.md](phase-2-betrachter.md) | standard | complete |
| 3 | Gemeinsame Fallliste und Proben | [phase-3-faelle.md](phase-3-faelle.md) | mechanisch | complete |

## Kontrakt

Quelle `src/lib/mermaidCore.ts`, ohne einen einzigen `import` (wird in Phase 2 einzeln übersetzt), ohne React, ohne Zugriff auf `document` außer über übergebene Funktionen. Exporte, genau diese Namen:

```ts
export const MERMAID_REPAIRS = ['fence', 'init', 'nodeLabel', 'edgeLabel', 'endNode', 'semicolon'] as const;
export type MermaidRepair = (typeof MERMAID_REPAIRS)[number];
export interface RepairedMermaid { code: string; repairs: readonly MermaidRepair[] }
export const REPAIRED_TITLE = 'Automatisch ausgebessert:';
export function stripFence(code: string): RepairedMermaid;        // Codeblock-Zaun weg
export function stripInit(code: string): RepairedMermaid;         // %%{init …}%% weg
export function repairSyntax(code: string): RepairedMermaid;      // wie heute in mermaidRepair.ts
export function repairsText(repairs: readonly MermaidRepair[]): string; // Satz ohne Wiederholungen
export interface MermaidRenderer { render(id: string, code: string): Promise<{ svg: string }> }
export interface DrawnMermaid { svg: string; repairs: readonly MermaidRepair[] }
/** Zeichnet das Original; scheitert es, die ausgebesserte Fassung; scheitert auch die, wirft es den Fehler des Originals. */
export function renderWithRepair(
  renderer: MermaidRenderer, code: string, nextId: () => string, removeStrays: (id: string) => void,
): Promise<DrawnMermaid>;
```

Erzeugte Kopie: `src-tauri/src/artifacts/viewers/mermaid-core.js`, legt dieselben Exporte als `window.mermaidCore` ab, eingecheckt, erste Zeile `// Erzeugt aus src/lib/mermaidCore.ts mit „pnpm viewers“ — nicht von Hand ändern.`

## Finale Abnahmekriterien

- Es gibt genau eine TypeScript-Quelle für Aufräumen, Ausbessern und Zeichnen mit Ausbessern: `src/lib/mermaidCore.ts`. `src/features/report/mermaidRepair.ts` gibt es nicht mehr.
- Review-Bericht, Mermaid-Betrachter und Markdown-Betrachter zeichnen über `renderWithRepair`; ein ausgebessertes Schaubild zeigt in allen dreien den Satz aus `repairsText` hinter `REPAIRED_TITLE`.
- `pnpm check` scheitert, wenn `mermaid-core.js` nicht zur Quelle passt, und nennt `pnpm viewers` als Abhilfe.
- Eine Fallliste `src-tauri/src/report/mermaid_cases.txt` ist die einzige Liste der Mermaid-Fälle; die Rust-Probe und die Oberflächen-Probe lesen beide aus ihr und melden je Fall Soll und Ist.
- ADR 077, Code-Map und die Befehlstabelle in `AGENTS.md` sind nachgezogen.

## Von mir gesetzt

- **Erzeugen statt teilen über Imports:** die Betrachter sind Skripte ohne Bundler im abgeschotteten Rahmen (ADR 026, 047); ein Import aus `src/` ist dort nicht möglich. Erzeugt wird mit dem TypeScript-Compiler, der schon im Projekt liegt (`typescript.transpileModule`), kein neues Paket.
- **Die Farbumrechnung (`cssColors.ts`) und die Diff-Ansichten (`mermaidDiff.ts`) bleiben im Bericht:** nur er nutzt die Farben der App; die Betrachter laufen ohne App-Tokens mit Mermaids Thema `dark`/`default`.
- **Betrachter entfernen den Zaun, behalten aber `%%{init}%%`:** ein Artefakt darf sein eigenes Thema setzen, weil dort keine App-Farben gelten; im Bericht fliegt `init` weiter immer raus.
- **Rust-Prüfung bleibt eine zweite Fassung:** der Kern kann im MCP-Werkzeug kein JavaScript ausführen. Sie wird gegen dieselbe Fallliste geprüft wie der Kern.
- **Keine automatisierten Tests** (Profil des Projekts); die Fallliste wird über zwei Proben von Hand gefahren, wie die übrigen `*-probe`.

## Summary

Abgeschlossen am 2026-12-23, Release `v1.5.0`. Aufräumen, Ausbessern und Zeichnen liegen in `src/lib/mermaidCore.ts`; die Mermaid- und Markdown-Betrachter nutzen eine daraus erzeugte Kopie und zeigen wie der Bericht, was ausgebessert wurde. Finale Abnahmekriterien am Code geprüft, Prüfkette grün, beide Proben ohne Abweichung. Nicht in der laufenden App angesehen.

## Files touched

`src/lib/mermaidCore.ts`, `src/features/report/`, `src-tauri/src/artifacts/viewers/`, `src-tauri/src/report/` (Fallliste, Kommentare der Prüfung), `src-tauri/examples/mermaid-probe.rs`, `scripts/gen-viewer-mermaid.mjs`, `scripts/mermaid-probe.mjs`, `package.json`, `eslint.config.js`, `.github/workflows/check.yml`, ADR 077, Code-Map, Konventionen, `AGENTS.md`, `docs/probes.md`.

## Commits

- `5f8c127e` refactor(report): Mermaid-Verarbeitung in einen gemeinsamen Kern ziehen
- `378da731` feat(artifacts): Mermaid-Betrachter bessern kaputte Schaubilder aus
- `8e0c9ba9` test(report): gemeinsame Mermaid-Fallliste mit zwei Proben

## Deviations from plan

- Auch das Gesamtbild des Fazits (`ReportSummaryPicture.tsx`) zeigt den Ausbesserungs-Hinweis.
- Der Fall „Schaubild aus dem Screenshot“ ist nachgebaut; das Original lag nicht vor.

## Follow-ups

- Ein `;` in einer Blockbeschriftung eines Sequenzdiagramms (`alt x; y`) macht das Schaubild unlesbar; Einreich-Prüfung und Ausbesserung fangen das nicht. Ein Fix muss `alt x; A->>B: y` (gültig) stehen lassen.
- Betrachter und Hinweis in der laufenden App ansehen (bisher nur headless).
