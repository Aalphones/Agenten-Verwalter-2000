# Phase 1 — Gemeinsamer Kern, Bericht zieht um

## Kontext

- Plan-README, Abschnitt „Kontrakt“ (Exporte und Namen sind verbindlich).
- `src/features/report/mermaidRepair.ts` (Quelle des Umzugs: `stripWrappers`, `repairSyntax`, Zeilen-Scanner).
- `src/features/report/useMermaid.ts` (Funktion `draw` = Vorbild für `renderWithRepair`; `removeStrays`, `nextId`).
- `src/features/report/ReportDiagram.tsx` (ruft `stripWrappers`, zeigt den Hinweis).
- `src/features/report/reportTexts.ts` (`DIAGRAM_REPAIRED_TITLE`, `DIAGRAM_REPAIR_LABEL`, `diagramRepairsText` ziehen in den Kern).
- `docs/conventions/typescript.md`, `docs/conventions/react.md`.
- Vault `werkzeuge/mermaid.md`, Abschnitt „Fehlerklassen“: Fehler nur an der abgewiesenen Promise von `mermaid.render` erkennen, nie an Klassennamen im SVG.
- `tsconfig.json`: `lib` kennt weder `replaceAll` noch `findLastIndex` — im Kern nicht benutzen.

## Abnahmekriterien

- `src/lib/mermaidCore.ts` enthält genau die Exporte aus dem Kontrakt, hat keinen `import` und keine Verweise auf `window`, `document` oder React.
- `stripFence` entfernt einen Zaun ```` ```mermaid ```` bzw. ```` ``` ```` als erste und ```` ``` ```` als letzte nicht leere Zeile und meldet `fence`; `stripInit` entfernt jeden `%%{…}%%`-Block samt Zeilenende und meldet `init`. Ohne Zaun bzw. Kopf liefern beide den Text unverändert und `repairs: []`.
- `repairSyntax` verhält sich genau wie heute (`mermaidRepair.ts`): Logik 1:1 übernommen, nur verschoben.
- `renderWithRepair` ruft `renderer.render(nextId(), code)`; wirft das, dann `removeStrays(id)`, `repairSyntax(code)`; ohne Ausbesserung wird der Originalfehler geworfen, sonst `render(nextId(), repaired.code)`; wirft auch das, dann `removeStrays` und der **Originalfehler**.
- `useMermaid.ts` hat keine eigene `draw`-Funktion mehr, sondern ruft `renderWithRepair(mermaid, code, nextId, removeStrays)`.
- `ReportDiagram.tsx` ruft nacheinander `stripFence` und `stripInit` (Reihenfolge: erst Zaun, dann Kopf) statt `stripWrappers`, sammelt beide `repairs` und zeigt `REPAIRED_TITLE` + `repairsText(…)` aus dem Kern.
- `mermaidRepair.ts` ist gelöscht; `reportTexts.ts` enthält keine Mermaid-Ausbesserungs-Texte mehr.
- `pnpm lint`, `pnpm typecheck`, `pnpm format:check` sind grün (Fehler in Dateien einer parallelen Session unter `src/features/vault/` ausgenommen und im Report-Back genannt).

## Checkliste

- [x] `src/lib/mermaidCore.ts` anlegen: Inhalt aus `mermaidRepair.ts` übernehmen; `stripWrappers` in `stripFence` und `stripInit` teilen; `REPAIRED_TITLE` und `repairsText` (heute `DIAGRAM_REPAIRED_TITLE`, `diagramRepairsText` samt Label-Tabelle) aus `reportTexts.ts` herziehen; `MermaidRenderer`, `DrawnMermaid`, `renderWithRepair` nach dem Muster von `draw` in `useMermaid.ts`.
- [x] `useMermaid.ts`: `draw` entfernen, `renderWithRepair` nutzen; `MermaidDrawing` importiert `MermaidRepair` aus dem Kern.
- [x] `ReportDiagram.tsx` umstellen (siehe AK).
- [x] `reportTexts.ts`: die umgezogenen Texte und den Import von `MermaidRepair` entfernen.
- [x] `mermaidRepair.ts` löschen; alle Importe zeigen auf `@/lib/mermaidCore`.
- [x] `src-tauri/src/report/mermaid_check.rs`: Modul-Kommentar verweist auf `src/lib/mermaidCore.ts` statt `mermaidRepair.ts`; `check_flow_line`-Kommentar nennt `repairFlowLine` im Kern.
- [x] Doc: `docs/code-map.md` — Bericht-Zeile nennt `mermaidCore.ts` (in `src/lib/`) statt `mermaidRepair.ts`; Zeile zu `src/lib/` ergänzen.

## Report-Back

Umgesetzt, Prüfkette grün. Abweichung: `ReportSummaryPicture.tsx` nutzte ebenfalls `stripWrappers` und ruft jetzt `stripFence` und `stripInit`; das Gesamtbild des Fazits zeigt damit neu auch den Hinweis „Automatisch ausgebessert“. Nicht in der laufenden App angesehen.
