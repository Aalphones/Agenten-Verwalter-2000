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

- [ ] `mcpFormState.ts` / `McpServerForm.tsx`: `authKind` aus `entry.auth`, AK 1; die Warnung `putsSecretIntoRepository` gilt auch für das Token-Feld.
- [ ] `useSessionMcp.ts`: `login`, `cancelLogin`, `logout`, `claudeLogin`, `refreshTools` (Ergebnis und Zeitpunkt je Server nur im Speicher des Dialogs).
- [ ] `McpServerRow.tsx`, `McpServerDetails.tsx`, `McpToolInspect.tsx`, `McpDialog.tsx`: AK 2–5. Neue Teile als eigene Komponente (`McpAuthBlock.tsx` + CSS) statt die vorhandenen Dateien weiter wachsen zu lassen.
- [ ] `scripts/check.ps1` grün, Code-Map, Glossar („Anmeldung“), Commit, `scripts/phase-done.ps1 … -Phase 7`.
- [ ] Finale Abnahmekriterien der README einzeln am Code abgleichen; Abschnitte Summary, Files touched, Commits, Deviations, Follow-ups füllen; offene FINDINGS klären.
- [ ] Plan nach `docs/archive/2026-12/` verschieben, `STATE.md` nachziehen, committen.
- [ ] Release: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version 1.11.0`.

## Report-Back
