# Phase 7 — Werkzeugsatz `design_`: anlegen, abgleichen, prüfen

## Kontext

- README dieses Plans → Kontrakt „Werkzeugsatz design_“ (verbindlich: Namen, Eingaben, Ergebnisse, Schreibgrenze, Kopiersatz)
- `docs/decisions/046-mcp-zugang.md`, `docs/decisions/090-pruef-ansicht.md` (Phase 6)
- `src-tauri/src/mcp_access/tools.rs` (`ToolSet`, `ToolCall` mit `app`, `session_id`), `src-tauri/src/mcp_access/mod.rs` Zeile 51 (`tool_sets`)
- Vorbild Werkzeugsatz: `src-tauri/src/vault/tools.rs` (Aufbau, `offered`, Texte als Konstanten, `plain`), `src-tauri/src/vault/resolve.rs` (Pfadprüfung)
- Repositories und Artefakte-Ordner einer Session: `src-tauri/src/db/session_repositories.rs`, `src-tauri/src/artifacts/` (Ordner `.artefakte` des Vorhabens), Scratchpad der Session: `docs/code-map.md` → „Hintergrund“
- `src-tauri/src/design/render.rs` (Phase 6)

## Auftrag

1. `src-tauri/src/design/tools.rs`: `DesignTools` mit `prefix() = "design_"`, angeboten unter denselben Bedingungen wie `VaultTools` (Bibliothek eingeschaltet, Ordner gesetzt). Werkzeuge `design_create`, `design_sync`, `design_check` nach Kontrakt; `design_propose` folgt in Phase 8.
2. `src-tauri/src/design/paths.rs`: `allowed_target(app, session_id, eingabe) -> Result<PathBuf, String>` — löst `artefakte/<name>` auf den Artefakte-Ordner des Vorhabens und sonst einen Pfad relativ zu einem Repository des Vorhabens auf (erstes Segment = Ordnername des Repositories); lehnt alles außerhalb, `..` und Verknüpfungen nach außen ab.
3. `src-tauri/src/design/copy.rs`: Kopiersatz aus `<bibliothek>/_vault/design/baukasten/` (Ausschlüsse laut Kontrakt), Stempelzeile für `design_sync` unter die erste Kopfzeile von `.css`, `.js`, `.html`, `.md`; Vergleich ignoriert genau diese Zeile. Version aus der ersten Zeile von `tokens.css`.
4. `design_check`: registriert den Ordner der Datei als Entwurfs-Handle, ruft den Weg aus ADR 090 je Breite × Thema aus `regeln` (Vorgabe: 390, 860, 1366, 1440; hell, dunkel), bündelt Befunde (gleiche Regel + Selektor über Breiten → eine Zeile mit Breitenliste), Bilder nur mit `bilder: true` ins Scratchpad der Session.
5. Eintrag in `tool_sets()`, Debug-Befehl aus Phase 6 entfernen, `docs/code-map.md` (neue Zeile „Design-Werkzeuge“ mit allen Dateien), `docs/konzept-vault.md` §12 Tabelle um die Zeile `design_*` (Stand „vorhanden“).

## AK

- `design_create ziel=artefakte/probe muster=liste-detail` legt `probe/liste-detail.html` und `probe/_baukasten/` an; die Seite öffnet im Reiter „Artefakte“ mit Stil und Skript.
- `design_create` auf einen nicht leeren Ordner und auf einen Pfad außerhalb der Repositories lehnt mit einem Satz ab.
- `design_sync ziel=facepass/docs/_design nur_vergleich=true` listet die heute abweichenden Dateien (die Kopie steht auf 1.2.0) und schreibt nichts (Änderungszeiten unverändert).
- `design_check` auf `schlecht.html` liefert alle 17 Regeln in höchstens 40 Zeilen; mit `bilder: true` liegen die PNGs im Scratchpad.
- `pnpm check` grün.

## Report-Back
