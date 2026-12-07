# Phase 9 — Design-Vorschläge: Ansicht in der Bibliothek

## Kontext

- README dieses Plans → Kontrakt „Design-Vorschläge“; Befehle aus Phase 8 (`src/lib/bindings` nach `pnpm bindings`)
- `docs/code-map.md` → Zeile „Bibliothek“: `src/features/vault/` (`LibraryView`, `LibraryTree`, `libraryRows.ts`, `LibraryOverview`, `LibraryPreviewFrame`, `libraryTexts.ts`), Store `src/stores/library.ts`, `useCategoryAttention` und `src/app/Sidebar.tsx` (Punkt am Knopf)
- `docs/conventions/react.md`, `typescript.md`, `tailwind.md`
- Fehlerklasse TypeScript: `fetch` wirft nicht bei Fehlerstatus — wo die Ansicht eine Vorschau-Adresse prüft, `response.ok` auswerten
- `~/.claude/skills/mode-web-frontend` → „Idiotensicherheit“

## Auftrag

1. Wrapper `src/lib/designCandidates.ts` (Befehle + Abo auf `design://candidates`), Store-Erweiterung in `src/stores/library.ts` (`candidates`, `selectedCandidate`).
2. `src/features/vault/candidates/`: `CandidateList.tsx` (Zeile = Art, Titel, Session, Alter, Status bzw. Prüfstand „passt“/„passt nicht mehr“; zwei Einsatzorte: (a) Abschnitt „Vorschläge“ oben in `LibraryOverview`, nur offene, nur sichtbar, wenn es offene gibt; (b) eigene Ansicht hinter dem Baum-Eintrag), Baum-Eintrag „Vorschläge (n offen)“ in `LibraryTree` als fester erster Eintrag direkt unter „Übersicht“ (immer sichtbar, Zahl nur bei offenen); seine Ansicht zeigt die Liste mit Umschalter „Offen“ (Vorgabe) / „Erledigt“ (übernommen, verworfen, zurückgenommen, neueste zuerst), `CandidateView.tsx` (Titel, Begründung, je Operation Pfad + Art + Text bzw. alt/neu untereinander, gerenderte Vorschau zuerst und groß: `LibraryPreviewFrame` mit der Vorschlags-Adresse der Datei aus `preview_path`, darunter je berührter Katalog-Datei ihre `html`-Blöcke lebend über `LibraryExampleFrame` mit `candidate` (Phase 8b), der Text der Operationen erst danach und eingeklappt, Knöpfe „Übernehmen“ (primär), „Verwerfen“, nach Übernahme „Zurücknehmen“), `candidateTexts.ts` (alle Texte).
3. Erklärung je Knopf als Tooltip (i-Symbol): Übernehmen = „schreibt die Dateien in die Bibliothek; Zurücknehmen geht, solange niemand sie seitdem geändert hat“; Verwerfen = „löscht den Vorschlag, die Bibliothek bleibt unverändert“.
4. Punkt am Bibliotheks-Knopf der Seitenleiste, solange offene Vorschläge existieren (über `useCategoryAttention`).
5. `docs/code-map.md` Zeile „Bibliothek“ ergänzen.

## AK

- Ein offener Vorschlag erscheint ohne Neustart (Ereignis) in der Übersicht, mit Zahl am Baum-Eintrag „Vorschläge“ und als Punkt am Knopf.
- Der Baum-Eintrag ist auch ohne Vorschläge da; „Erledigt“ zeigt übernommene, verworfene und zurückgenommene Vorschläge mit Datum und Ergebnis.
- Vorschau zeigt die Galerie mit dem vorgeschlagenen Bauteil; Übernehmen, Verwerfen und Zurücknehmen wirken und ändern die Liste sofort; ein Fehler steht als Satz in der Ansicht.
- Ein Vorschlag, der nicht mehr passt, hat den Übernehmen-Knopf gesperrt und nennt die betroffene Datei.
- `pnpm check` grün; in `pnpm tauri dev` mit einem echten Vorschlag durchgeklickt.

## Report-Back

- Umgesetzt: Wrapper, Store, Liste, Vorschlags-Ansicht, Baum-Eintrag, Übersichts-Abschnitt, Punkt am Knopf, code-map. `pnpm check` grün.
- Offen: Durchklicken in `pnpm tauri dev` mit einem echten Vorschlag ist nicht erfolgt (Agent kann die Oberfläche nicht bedienen) — Sascha prüft.
- Abweichung: der Baum-Eintrag „Vorschläge“ steht in `LibraryView` unter „Übersicht“ (dort liegt der Eintrag „Übersicht“), nicht in `LibraryTree`; der Punkt am Knopf kommt direkt in `Sidebar.tsx`, nicht über `useCategoryAttention` (das gilt den Einstellungs-Kategorien).
