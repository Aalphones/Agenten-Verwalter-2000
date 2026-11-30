# Phase 7 — Oberfläche: Modellmenü, Eingabeleiste, Neues Vorhaben

## Kontext

Lesen: [README.md](README.md) (Kontrakt „Oberfläche“, Entscheidungen), **Entwurf (verbindlich):** [artifacts/entwurf-modellwahl.html](artifacts/entwurf-modellwahl.html) mit [artifacts/README.md](artifacts/README.md) — Ansichten „Eingabeleiste“ und „Neues Vorhaben“, Zustände über die Leiste oben. `docs/conventions/react.md`, `docs/conventions/typescript.md`, `docs/conventions/tailwind.md`. Code: `src/components/ModelMenu.tsx` + `.css` (Zeilen, Kopf, Fuß, Warnkasten — Optik wird übernommen), `src/components/Popover.tsx`, `src/components/EffortDots.tsx`, `src/features/settings/LocalModelMenu.tsx` + `useLocalModels` (Zeilen lokaler Modelle, Hinweis „Text und Bild · Kontext …“), `src/features/codex/` (`useCodexModels`, `codexModels`), `src/features/promptcache/CacheAwareModelMenu.tsx`, `src/features/chat/Composer.tsx` (Modell-Knopf um Zeile 420), `src/features/sessions/NewSession.tsx` (Schritt „Agent“ um Zeile 325), `src/lib/labels.ts` (`MODEL_OPTIONS`, `OPERATING_MODE_OPTIONS`, `localModelLabel`), `src/lib/availability.ts` (Phase 2), `src/lib/sessions.ts` (`setOperatingMode`, `setLocalModel` aus Phase 1). Leser der globalen Betriebsart, die hier auf die Session umziehen: `src/app/App.tsx` (Zeilen ~144–148, ~603), `src/app/SessionGauge.tsx`, `src/features/chat/ChatTimeline.tsx`, `src/features/chat/Composer.tsx`, `src/features/chat/useCommandMenu.ts`, `src/features/promptcache/CacheAwareModelMenu.tsx`, `src/features/promptcache/CacheColdHint.tsx`, `src/features/side/SideWindow.tsx`, `src/features/side/openSide.ts`, `src/features/side/SelectionMenu.tsx`.

Fehlerklassen geprüft (Vault: `frameworks/react`, `sprachen/typescript`): keine einschlägig.

## Akzeptanzkriterien

Struktur nach Entwurf (prüfbar):

- `ModelPicker` ist ein `Popover` (Breite 340 px) mit: optional `leading` (über einem Trenner), Kopfzeile (12 px, gedämpft: „Modell für diese Session“ bzw. die Texte je Ort aus dem Kontrakt-Abschnitt unten), Reiterleiste (nur wenn mindestens zwei Betriebsarten verfügbar sind), Hinweiskasten bei fehlender Betriebsart, Liste, Fuß mit Notiz.
- Reiterleiste: ein Rahmen (1 px `--color-border-subtle`, Radius 8 px, Innenabstand 2 px) mit gleich breiten Knöpfen „Claude“, „Codex“, „Lokal“, je 26 px hoch, Radius 6 px; gewählt `--color-bg-selected`; der Reiter der aktuellen Wahl trägt einen 5-px-Punkt in `--color-accent` (Tooltip „Aktuelle Wahl“). `role="tablist"`/`role="tab"`, Pfeiltasten links/rechts wechseln den Reiter.
- Codex-Reiter nur bei `availability.codex`, Lokal-Reiter nur bei `availability.local`; ohne beide keine Reiterleiste — das Menü entspricht dann Zeile für Zeile dem heutigen.
- `lockedMode` gesetzt (Session mit Verlauf): andere Reiter `disabled` mit Schloss-Symbol (11 px) und Tooltip „Betriebsart seit dem Start fest — für einen Wechsel eine neue Session anlegen“; im Reiter Lokal ebenso die andere Seite des Umschalters.
- Reiter Claude: die fünf Modelle wie heute. Reiter Codex: Modelle aus `useCodexModels`, das Standardmodell mit Hinweis „Standard von Codex · <Beschreibung>“. Reiter Lokal: Umschalter „Claude Code + LM Studio | Autark“ (gleiche Form, 24 px hoch, Tooltips mit den Erklärtexten aus dem Entwurf), darunter geladene Modelle (Name = volle Kennung, Hinweis „<Text und Bild|Nur Text> · Kontext <Zahl>“), darunter ein aufklappbarer Eintrag „<n> nicht geladen — in LM Studio laden“ mit den übrigen als `disabled`; ohne geladenes Modell oben „Kein Modell geladen. Lade eins in LM Studio.“
- Fehlende Betriebsart der aktuellen Wahl (Codex nicht nutzbar bzw. LM Studio läuft nicht): Kasten mit Warnsymbol und „Codex fehlt hier.“ bzw. „LM Studio läuft nicht.“ + „Gewählt war <Wahl>. Wähle eine andere Betriebsart.“ (bei Lokal: „Starte LM Studio oder wähle eine andere Betriebsart.“).
- Fußnotizen: Session neu „Gilt für den Start dieser Session. Danach ist die Betriebsart fest.“; Session gestartet „Betriebsart seit dem Start fest. Das Modell gilt ab der nächsten Nachricht.“; Neues Vorhaben wie „Session neu“.
- Knopf in Eingabeleiste und „Neues Vorhaben“ zeigt `choiceLabel` („Claude · Sonnet 5.5“, „Codex · GPT-6-Luna“, „LM Studio · gemma-4-12b-qat“, „Autark · …“), bei Claude und Codex dahinter gedämpft der Denkaufwand. Lokale Wahl ist kein statisches Feld mehr, sondern derselbe Knopf.
- Schmale Breite (Container unter 520 px): das Menü hängt am Rand der Eingabeleiste bzw. des Formular-Abschnitts (links und rechts 8 px), nie über den Rand hinaus.
- Kein Bestandteil der Oberfläche liest mehr `settings.operatingMode` außer `NewSession.tsx` als Startwert; die Leser aus dem Kontext nehmen `session.operatingMode`. `openSide`/`supportsSide` prüfen die Betriebsart der Session.
- Die Verfügbarkeit wird beim Öffnen eines Modellmenüs mit `refresh: true` abgefragt (LM Studio höchstens alle 30 s, siehe Phase 2); das Ereignis `availability://changed` aktualisiert offene Menüs.
- `pnpm check` grün; Abgleich mit dem Entwurf bei 390, 860 und 1366 px in hell und dunkel auf einer Prüfseite (Vite) mit nachgestellten Antworten des Core; Bilder im Scratchpad, Pfade im Report-Back.

### Texte je Ort (Kopfzeile)

| Ort | Kopfzeile |
|---|---|
| Eingabeleiste, Neues Vorhaben | Modell für diese Session |
| Station vor dem Start (Phase 8) | Modell der Station (Plan) |
| Station gestartet (Phase 8) | Modell dieser Session |
| Einstellungen (Phase 8) | Standardmodell für neue Vorhaben |

## Checkliste

- [ ] `src/lib/agentChoice.ts`: Typ `AgentChoice` (Kontrakt), `choiceLabel(choice, codexModels)`, `tabOf(mode)` (`claude` | `codex` | `lokal`), `isLocalMode` (ersetzt `isLocalOperatingMode` in `labels.ts`, Aufrufer umstellen).
- [ ] `src/features/sessions/useAgentAvailability.ts`: lädt beim Einhängen mit `refresh`, abonniert `availability://changed`.
- [ ] `src/components/ModelPicker.tsx` + `ModelPicker.css` (BEM `model-picker__…`, Tokens wie `ModelMenu.css`; Zeilen über die vorhandenen Klassen `model-menu__item`/`__text`/`__name`/`__hint` oder deren Kopie, nicht neu erfinden). Die Liste lokaler Modelle nutzt `useLocalModels`.
- [ ] `Composer.tsx`: Modell-Knopf → `ModelPicker` mit `place="session"`, `lockedMode = session.hasAgentHistory ? session.operatingMode : null` (Feld aus Phase 1); Wahl ruft je nach Änderung `setOperatingMode`, `changeModel`/`changeCodexModel`/`setLocalModel`. `hasBrowser`, `hasMcp`, `isCodex`, `isLocal` aus `session.operatingMode`; `/mcp` jetzt auch für Codex (Phase 4).
- [ ] `NewSession.tsx`: Schritt „Agent“ mit `ModelPicker` `place="new"`; Startwert aus den Einstellungen; die Wahl geht mit `operatingMode`, `model`, `codexModel`, `localModel` in die Anlage (Phase 1); `skill_list_for_repositories` bekommt die gewählte Betriebsart (Phase 2); Zusammenfassung im Fuß mit `choiceLabel`.
- [ ] Übrige Leser aus dem Kontext auf `session.operatingMode` umstellen (`App.tsx` nimmt die Session des Chats; `ChatTimeline`, `SessionGauge`, `CacheAwareModelMenu`, `CacheColdHint`, `useCommandMenu`, `SideWindow`, `SelectionMenu`, `openSide`).
- [ ] Prüfseite unter `src/` nach dem Muster früherer Phasen (Vite-Seite mit nachgestellten Commands), Bilder bei 390/860/1366 hell und dunkel, Abgleich mit dem Entwurf; Prüfseite danach wieder entfernen.
- [ ] `docs/code-map.md`: `ModelPicker` in `src/components/`, Zeilen Chat und Sessions; `docs/glossary.md`: „Modellmenü“.
- [ ] `pnpm check` grün.

## Report-Back
