# Phase 2 — Oberfläche: Karte und Modellmenü

Status: complete

## Kontext

Lesen: README dieses Plans, `docs/conventions/{react,typescript,tailwind}.md`, `src/features/implementation/{StationCard.tsx,StationCard.css,StationModelChip.tsx,stationState.ts,implementationTexts.ts}`, `src/components/{ModelPicker,ModelMenuRow}.tsx`, `src/components/ModelMenu.css`, `src/features/sessions/{LiveModelPicker,SessionModelPicker}.tsx`, `src/features/codex/codexModels.ts`, `src/lib/labels.ts`.

## Akzeptanzkriterien

- Karte einer Station mit Stufe (nicht `byUser`): eine Zeile „<stufe> · empfohlen: <Claude-Name> · <Codex-Name>“; ohne nutzbares Codex entfällt der Codex-Teil. Tooltip: „Der Planer hat diese Station als <stufe> eingestuft. Ohne eigene Modellwahl startet sie mit dem empfohlenen Modell der Betriebsart.“
- Der Modell-Chip einer ungestarteten Station zeigt das Modell, mit dem sie wirklich starten würde.
- Modellmenü der Station: Marke „Empfohlen“ in je einer Zeile der Reiter Claude und Codex. Andere Modellmenüs unverändert.
- Station ohne Stufe: keine Zeile, keine Marke.
- `pnpm check` grün.

## Checkliste

- [x] `codexModels.ts`: `recommendedCodexModel(models, tier)` über `recommendedFor`
- [x] `stationState.ts`: für ungestartete Stationen Rangfolge geplant → Empfehlung → geerbt (Claude: `station.recommendedModel`, Codex: aus der Liste). `deviatesFromPlan` und der Aufruf mit der eigenen Session als Basis bleiben ohne Empfehlung
- [x] `implementationTexts.ts`: Text und Tooltip der Empfehlungszeile
- [x] `StationCard.tsx`/`.css`: Zeile unter dem Phasentitel; `useCodexModels` auch laden, wenn die Station eine Stufe hat und Codex nutzbar ist
- [x] `ModelMenuRow.tsx` + `ModelMenu.css`: optionale Marke neben dem Namen
- [x] `ModelPicker.tsx`: optionales Prop `tier` bzw. Empfehlung, durchgereicht von `StationModelChip` über `LiveModelPicker`/`SessionModelPicker`
- [x] `docs/code-map.md` abgeglichen. Die Phase arbeitet in vorhandenen Dateien.

## Report-Back

`pnpm check` ist grün. Die Anzeige und der Wechsel zwischen den Modellreitern wurden am Code geprüft. Die praktische Prüfung in der laufenden App steht aus. Die Codex-Empfehlung erscheint nach dem Laden der Modellliste.
