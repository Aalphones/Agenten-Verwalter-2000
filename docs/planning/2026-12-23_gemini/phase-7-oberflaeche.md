# Phase 7 — Oberfläche

Kein neuer Bildschirm: Gemini bekommt überall den Platz, den Codex schon hat, im selben Aufbau.

## Kontext

- Entwurf des Modellmenüs, verbindlich: [entwurf-modellwahl.html](../../archive/2026-12/2026-11-30_modellwahl-je-session/artifacts/entwurf-modellwahl.html).
- `src/components/ModelPicker.tsx`, `ModelPickerTabs`, `modelMenuVersions.ts`, `src/lib/agentChoice.ts`.
- `src/features/cliupdate/CodexVersionRow.tsx`, `useVersionStatus.ts`; `src/features/codexaccount/`; `src/features/account/AccountRowView.tsx`.
- `src/features/settings/{settingsCatalog.ts,SettingsView.tsx}`; `src/features/usage/`.
- [docs/conventions/react.md](../../conventions/react.md), [tailwind.md](../../conventions/tailwind.md).

## Abnahmekriterien

1. **Modellmenü:** Reiter in der Reihenfolge Claude, Codex, Gemini, Lokal; „Gemini“ nur bei `availability.gemini`. Vier Reiter passen bei 340 px Breite ohne Umbruch und ohne abgeschnittenes Wort. Darunter die Modelle ohne Denkaufwand im Namen; die Punkte des Denkaufwands zeigen nur die Stufen des gewählten Modells.
2. **Fehlt Gemini**, nennt der Hinweiskasten „Gemini fehlt hier.“ und rät wie bei Codex.
3. **Einstellungen → Allgemein → Konto:** Zeile „Gemini-Konto“ unter „Codex-Konto“. Ohne `agy` steht dort „Antigravity CLI (agy) nicht gefunden“, der Knopf ist gesperrt. ⓘ: „Meldet Gemini über die Antigravity CLI (agy) mit deinem Google-Konto an, in einem eigenen Fenster und im Browser. ‚Konto wechseln‘ meldet das bisherige Konto zuerst ab, auch für agy im Terminal. Erst nach der Anmeldung bietet der Verwalter Gemini in der Modellwahl an.“
4. **Einstellungen → Agent → Abschnitt „Gemini“:** Zeile „Gemini-Version“ mit installierter Version, „aktuell“ oder „Version X verfügbar“, Knopf „Nach Updates suchen“ und bei neuer Version „Aktualisieren“; während des Laufs „Aktualisiert …“, danach Ergebnis und Ausgabe. Sichtbar, sobald `agy` installiert ist, auch ohne Anmeldung. ⓘ: „Die Version der Antigravity CLI (agy), mit der der Verwalter Gemini startet. ‚Aktualisieren‘ führt agy update aus; neue Modelle erscheinen danach in der Modellwahl. Laufende Sessions behalten ihre Version bis zu ihrem nächsten Start. Von selbst aktualisiert sich agy im Verwalter nicht.“ Suchwörter: Antigravity, agy, Google, Update.
5. **Kontingent-Fenster:** Abschnitt „Gemini“ unter „Codex“, wenn Gemini nutzbar ist, mit eigenem „Aktualisieren“; das Wochenfenster heißt wie bei Codex nach seiner Dauer.
6. **`/mcp` in Gemini-Sessions:** Ein Server auf `pending` zeigt „Stand unbekannt“ statt „verbindet …“; Tooltip „agy meldet den Stand erst beim ersten Aufruf.“
7. Übersicht, Stationskarte, Chip, „Neues Vorhaben“ und Standardmodell nennen „Gemini · <Modell>“.
8. Alle Knöpfe sind mit der Tastatur erreichbar; Zustände werden wie bei Codex über `role="status"` gemeldet.
9. Die Stationskarte nennt bei nutzbarem Gemini zur Komplexität auch das empfohlene Gemini-Modell, neben Claude und Codex; die empfohlenen Modelle erscheinen im Modellmenü der Station wie bei Codex.

## Checkliste

- [x] `AgentTab`, `ENGINE_LABELS`, `TAB_LABELS`, `ALL_TABS`, `tabOf`, `isTabAvailable`, `missingModeLead` um Gemini ergänzen; `modelMenuVersions.ts`: Gemini-Namen tragen keine verlässliche Versionsnummer, alle Modelle bleiben sichtbar.
- [x] Die gemeinsame Darstellung aus `CodexVersionRow.tsx` nach `VersionRowView.tsx` ziehen; `CodexVersionRow` und `GeminiVersionRow` reichen Quelle, Katalog-Id und Hinweistext hinein.
- [x] `src/lib/{geminiAccount,geminiUpdate}.ts`, `src/features/geminiaccount/`, `src/features/cliupdate/{GeminiVersionRow.tsx,useGeminiVersion.ts}`.
- [x] `ShownContext.hasGemini` aus `availability.geminiInstalled`; Kategorie-Text „Modelle · Modus · Claude Code · Codex · Gemini“; Suchwörter des Standardmodells um Gemini ergänzen.
- [x] `UsagePopover`, `useUsage`, `SidebarTiles` (Titel „Klick zeigt Claude, Codex und Gemini“).
- [x] `/`-Menü und Eingabeleiste: dieselben Einträge ausblenden wie bei Codex (`/chrome`, Browser-Schalter, `/codex-review`).
- [x] ⓘ-Texte, die Codex nennen (`autoCompactStations`, `cliVersion`), auf Gemini prüfen.
- [x] `scripts/check.ps1`; Code-Map-Zeilen für Konto, Version und Kontingent.

## Report-Back

Alle neun Abnahmekriterien sind im Code umgesetzt und durch Lesen abgeglichen; `scripts/check.ps1` endet mit `exit 0`. Rust ist unverändert, `cargo test` lief nicht.

**Schon vorhanden, ohne Änderung:** Reiterfolge, Modellzeilen und Denkaufwand-Punkte im Modellmenü, „Gemini fehlt hier.“, die Anzeige „Gemini · <Modell>“, das Ausblenden von `/chrome`, Browser-Schalter und `/codex-review`, das Benennen des Wochenfensters nach seiner Dauer. Im Menü fehlte nur die Freigabe in `isTabAvailable`.

**Entscheidungen:**
- Der Gemini-Abschnitt hat ein eigenes „Aktualisieren“; der Knopf im Fuß lädt weiterhin alle gezeigten Anbieter, jetzt auch Gemini.
- Die Zusammenfassung unter `/mcp` zählt bei Gemini zusätzlich „n Stand unbekannt“, und ein offener Stand allein löst kein Nachfragen alle 2 s mehr aus.
- Die Stationskarte lädt für die Empfehlung beide Modelllisten (aus den Findings für Phase 8 vorgezogen, wegen Kriterium 9).

**Laufzeit ungeprüft** (App nicht gestartet, keine Nachricht an Google):
- Breite der vier Reiter bei 340 px (nur gerechnet, mit Schloss-Symbolen rund 290 px).
- Einstellungszeilen „Gemini-Konto“ und „Gemini-Version“: Anmelden, Kontowechsel, `agy update`, gesperrter Zustand ohne `agy`.
- Kontingent-Abschnitt mit echten Werten, `/mcp` in einer Gemini-Session, Empfehlung und Modellmenü auf der Stationskarte.

**Offen für Phase 8:** Die Vorschau auf Stationskarte und Chip rechnet den Denkaufwand der Stufe bei Gemini noch nicht mit.
