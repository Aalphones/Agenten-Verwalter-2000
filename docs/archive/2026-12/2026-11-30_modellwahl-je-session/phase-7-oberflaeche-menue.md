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

- [x] `src/lib/agentChoice.ts`: Typ `AgentChoice` (Kontrakt), `choiceLabel(choice, codexModels)`, `tabOf(mode)` (`claude` | `codex` | `lokal`), `isLocalMode` (ersetzt `isLocalOperatingMode` in `labels.ts`, Aufrufer umstellen).
- [x] `src/features/sessions/useAgentAvailability.ts`: lädt beim Einhängen mit `refresh`, abonniert `availability://changed`.
- [x] `src/components/ModelPicker.tsx` + `ModelPicker.css` (BEM `model-picker__…`, Tokens wie `ModelMenu.css`; Zeilen über die vorhandenen Klassen `model-menu__item`/`__text`/`__name`/`__hint` oder deren Kopie, nicht neu erfinden). Die Liste lokaler Modelle nutzt `useLocalModels`.
- [x] `Composer.tsx`: Modell-Knopf → `ModelPicker` mit `place="session"`, `lockedMode = session.hasAgentHistory ? session.operatingMode : null` (Feld aus Phase 1); Wahl ruft je nach Änderung `setOperatingMode`, `changeModel`/`changeCodexModel`/`setLocalModel`. `hasBrowser`, `hasMcp`, `isCodex`, `isLocal` aus `session.operatingMode`; `/mcp` jetzt auch für Codex (Phase 4).
- [x] `NewSession.tsx`: Schritt „Agent“ mit `ModelPicker` `place="new"`; Startwert aus den Einstellungen; die Wahl geht mit `operatingMode`, `model`, `codexModel`, `localModel` in die Anlage (Phase 1); `skill_list_for_repositories` bekommt die gewählte Betriebsart (Phase 2); Zusammenfassung im Fuß mit `choiceLabel`.
- [x] Übrige Leser aus dem Kontext auf `session.operatingMode` umstellen (`App.tsx` nimmt die Session des Chats; `ChatTimeline`, `SessionGauge`, `CacheAwareModelMenu`, `CacheColdHint`, `useCommandMenu`, `SideWindow`, `SelectionMenu`, `openSide`).
- [x] Prüfseite unter `src/` nach dem Muster früherer Phasen (Vite-Seite mit nachgestellten Commands), Bilder bei 390/860/1366 hell und dunkel, Abgleich mit dem Entwurf; Prüfseite danach wieder entfernen.
- [x] `docs/code-map.md`: `ModelPicker` in `src/components/`, Zeilen Chat und Sessions; `docs/glossary.md`: „Modellmenü“.
- [x] `pnpm check` grün.

## Report-Back

Stand 01.12.2026.

**Belegt:** `pnpm check` grün (Exit 0 samt Build, `cargo fmt --check` und `clippy -D warnings`; einzige Meldung ist der Vite-Hinweis zur Chunk-Größe). Oberfläche auf einer Prüfseite (Vite) mit nachgestelltem Core in Chrome, inzwischen wieder entfernt: keine Konsolenmeldungen, Menüs innerhalb des Fensters (340 px, bei 390 px 308 bis 310 px), kein waagerechtes Überlaufen. Fünf Verhaltensproben bestanden: Wechsel auf Codex im Chat ruft `session_set_operating_mode` und danach `session_set_codex_model`, schließt das Menü und der Knopf zeigt „Codex · GPT-5.6-Terra Mittel“; in der gestarteten Session sind die anderen Reiter gesperrt; Pfeil rechts wechselt den Reiter samt Fokus, Esc schließt; „Neues Vorhaben“ gibt mit Codex `operatingMode: 'codex'`, `codexModel: 'gpt-6-luna'`, `localModel: null`, `model: 'sonnet'` in `project_create`, mit Autark `operatingMode: 'standalone'`, `localModel: 'google/gemma-4-12b-qat'`, `codexModel: null`. **Nicht in der laufenden App ausprobiert**, nicht gegen echtes Codex-Konto oder LM Studio.

**Bilder:** `C:\Users\sasch\.verwalter\workspaces\6d389218\.scratchpad\a57171fa-a091-4386-be45-09f57aa3b75f\shots-phase7\` (`app-*.png` gebaut, `entwurf-*.png` Vorlage; Eingabeleiste und „Neues Vorhaben“ je 390/860/1366 hell und dunkel, dazu die Zustände gestartet, Codex-Reiter, Lokal, kein Modell geladen, ohne Reiterleiste, Codex bzw. LM Studio fehlt). Gegenüberstellung als Artefakt `phase-7-modellmenue-abnahme.html`, weil die `report_*`-Werkzeuge in der Station fehlten.

**AK „kein Leser von `settings.operatingMode` außer `NewSession.tsx`“:** erfüllt bis auf `src/app/Sidebar.tsx` (Kontingent) und `SettingsView.tsx`/`settingsCatalog.ts`. Beide stehen als eigene Punkte in der Checkliste von Phase 8. `openSide.ts` und `SelectionMenu.tsx` blieben unverändert: sie bekommen die Betriebsart als Parameter, und die Aufrufer reichen jetzt die der Session durch.

**Core (zwei Änderungen):** `set_operating_mode` lehnt den Wechsel auch ab, solange der Agent arbeitet (`!is_resting()`), weil `has_agent_history` erst mit der Bereit-Meldung wahr wird. `CodexModel` trägt zusätzlich `description` für den Hinweis in der Modellliste.

**Entfernt:** `hasMcp` (blendete `/mcp` und den MCP-Hinweis unter Codex aus; seit Phase 4 überholt) und `isLocalOperatingMode` (jetzt `isLocalMode`).

**Abweichungen von Phasen-Datei und Entwurf**

- Die Sperre kommt aus `lockedModeOf` (Agenten-Verlauf oder arbeitender Agent) statt aus `session.hasAgentHistory` allein.
- `ModelPicker` hat zusätzlich `warning?` für die Cache-Warnung; neu ist außerdem `useAvailabilityPrimer` (App-Start), sonst fehlten beim ersten Öffnen die Reiter.
- `+`, `/`, Browser und Senden behalten die heutigen Maße (30 px, Radius md). Der MCP-Hinweis, den der Entwurf nicht zeigt, sitzt zwischen Modellknopf und Senden und ändert den Umbruch bei 390 px. Senden ist bei leerer Eingabe wie bisher blass.
- Die Kontextgröße steht im vorhandenen App-Format („33k“ statt „32.768“).
- Fällt LM Studio nach dem Start weg, zeigt der Entwurf die Claude-Zeilen, die App keine (die Betriebsart ist fest, ein Klick würde abgelehnt); die Warnung endet bei „Starte LM Studio.“
- „Neues Vorhaben“ bei 390 px: das Menü klappt mangels Platz nach oben, die Zusammenfassung im Fuß bekommt eine eigene Zeile. Aufgabe, Repositories und Fuß entsprechen sonst der heutigen Seite.
