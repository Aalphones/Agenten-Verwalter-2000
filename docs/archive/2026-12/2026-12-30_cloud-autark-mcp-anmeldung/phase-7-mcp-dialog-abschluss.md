# Phase 7 — MCP-Dialog, Archiv, Release

Komplexität: standard

## Kontext

Verbindlich ist `artifacts/entwurf.html?schirm=mcp` (dazu `&ansicht=form`, `&login=oauth|token`). Der Dialog behält Aufbau, Orts-Karten, Art-Auswahl, Header-Zeilen, „Verbindung testen“ und den dreistufigen Schalter.

Lesen: `src/features/mcp/` (`McpDialog`, `McpServerRow`, `McpServerDetails`, `McpServerForm`, `McpToolInspect`, `mcpFormState`, `mcpFormTexts`, `mcpTexts`, `useSessionMcp`, CSS), `docs/conventions/{react,tailwind}.md`, `docs/design/2026-10-01_mcp-dialog/`, `docs/conventions/releases.md`.

## Abnahmekriterien

1. Formular bei Art HTTP(S): Auswahl „Anmeldung: Keine nötig · Token · OAuth-Login“. Token: ein Passwortfeld, gespeichert als `Authorization: Bearer <Wert>` (`${VARIABLE}` erlaubt; leer gelassen bleibt der bisherige Wert). OAuth: „Im Browser anmelden“ (speichert zuerst, dann `mcp_login`), Satz „Das Token landet im Windows-Anmeldespeicher.“, „Erweitert – nur wenn der Server das verlangt“ mit Client-ID, Scopes, Rückruf-Port samt angezeigter Rückruf-Adresse, Hinweis, dass Claude seine eigene Anmeldung führt.
2. Zeile: „Anmelden“, wenn der Status `needsAuth` ist oder ein OAuth-Server nicht angemeldet ist. Bei Claude-Sessions führt er `mcp_claude_login` aus, bei Autark, Codex und Gemini `mcp_login`. „Neu verbinden“ ist bei jedem eingeschalteten Server aktiv: mit laufendem Agenten wie heute, sonst Verbindungsprobe des Verwalters mit Ergebnis in der Zeile.
3. Aufgeklappt: „Gespeichert in“, „Anmeldung“ (OAuth, Token, keine) mit „angemeldet für Autark, Codex und Gemini“ und „Abmelden“ bzw. „Nicht angemeldet“ und „Im Browser anmelden“; „Claude führt eine eigene Anmeldung“ mit „Für Claude anmelden“; während der Anmeldung „Warte auf den Browser …“ mit „Abbrechen“; „N Werkzeuge · Stand hh:mm · Werkzeuge aktualisieren“ mit Werkzeug-Chips. „Werkzeuge aktualisieren“ fragt den Server selbst ab (`mcp_inspect`) und verbindet bei laufendem Agenten zusätzlich neu.
4. Meldet die Probe `needs_login`, bietet der Dialog „Anmelden“ an statt nur des Fehlertexts. Nach „Abmelden“ mit `localOnly` steht dort „Nur lokal abgemeldet – der Server kennt keinen Widerruf.“.
5. Fußzeile: „Eine Liste für Claude, Autark, Codex und Gemini. Änderungen wirken ab der nächsten Nachricht.“; der Satz „Anmeldung per OAuth erkennt der Agent selbst.“ entfällt.
6. Tastatur und zugängliche Namen: jede Aktion nennt den Server; die Anmelde-Auswahl ist eine Radio-Gruppe; der Wartezustand ist als Status ausgezeichnet.
7. Plan archiviert, v1.11.0 getaggt und gepusht.

## Checkliste

- [x] `mcpFormState.ts` / `McpServerForm.tsx`: `authKind` aus `entry.auth`, AK 1; die Warnung `putsSecretIntoRepository` gilt auch für das Token-Feld.
- [x] `useSessionMcp.ts`: `login`, `cancelLogin`, `logout`, `claudeLogin`, `refreshTools` (Ergebnis und Zeitpunkt je Server nur im Speicher des Dialogs).
- [x] `McpServerRow.tsx`, `McpServerDetails.tsx`, `McpToolInspect.tsx`, `McpDialog.tsx`: AK 2–5. Neue Teile als eigene Komponente (`McpAuthBlock.tsx` + CSS) statt die vorhandenen Dateien weiter wachsen zu lassen.
- [x] `scripts/check.ps1` grün, Code-Map, Glossar („Anmeldung“), Commit, `scripts/phase-done.ps1 … -Phase 7`.
- [x] Finale Abnahmekriterien der README einzeln am Code abgleichen; Abschnitte Summary, Files touched, Commits, Deviations, Follow-ups füllen; offene FINDINGS klären.
- [x] Plan nach `docs/archive/2026-12/` verschieben, `STATE.md` nachziehen, committen.
- [x] Release: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version 1.11.0`.

## Report-Back

- **Umsetzung:** Das HTTP-Formular erfasst Token und OAuth-Einstellungen. Nach dem Speichern startet die Browser-Anmeldung in der aufgeklappten Zeile. Dort stehen Abbruch, Abmeldung und die separate Claude-Anmeldung. Eine direkte Probe meldet Verbindungsstand und Werkzeugliste auch bei ruhendem Agenten.
- **Abgleich:** Die Oberfläche wurde am verbindlichen Entwurf im Code abgeglichen. Der Abschlussabgleich aller sieben Kriterien steht in der Plan-README. Ein Authentifizierungsfehler mit einem expliziten Header liefert einen Header-Fehler, damit der Dialog für abgelehnte statische Token keinen OAuth-Ersatz anbietet.
- **Prüfung:** `scripts/check.ps1` meldete `exit 0` nach Formatierung, Lint, Typecheck, Build, rustfmt und Clippy. Der Probelauf von `scripts/release.ps1 -Version 1.11.0 -DryRun` lief mit Exit-Code 0.
- **Commit:** `fb68fe79` enthält den MCP-Dialog, Core-Anpassungen, Code-Map und Glossar.
- **Offen im Betrieb:** 🟡 Sichtprüfung in der laufenden App und OAuth mit einem echten Konto stehen aus. Statische Klartext-Token folgen der Vorgabe für Konfigurations-Header. Der Dialog maskiert gespeicherte Werte und warnt bei einer geteilten Repository-Datei.
