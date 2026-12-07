# Phase 8 — Design-Vorschläge: Speicher, Werkzeug, Übernahme + ADR 091

## Kontext

- README dieses Plans → Kontrakt „Werkzeugsatz design_“ (`design_propose`) und „Design-Vorschläge“ (verbindlich)
- `docs/konzept-vault.md` §14 (Übernahme nur nach menschlicher Prüfung) und §20 Punkt 4 (Plan D: Kandidat liegt lokal im Verwalter, nicht in der Bibliothek)
- `src-tauri/src/vault/edit.rs`: `path_allowed` (Zeile 88), `write_text` (Zeile 339, atomar mit Konfliktprüfung), `read_text` (Zeile 288)
- Migrationen: `src-tauri/src/db/migrations/` (letzte 030), Muster einer Tabellen-Datei `src-tauri/src/db/report.rs`
- Artefakt-Server `src-tauri/src/artifacts/server.rs` (`answer_library` Zeile 310)
- Prozess mit Zeitlimit starten: Muster ist der Chrome-Aufruf in `src-tauri/src/design/render.rs` (Phase 6), Fenster unter Windows ohne Konsole (`CREATE_NO_WINDOW`)

## Auftrag

1. Migration 031: Tabelle `design_candidates` nach Kontrakt; `src-tauri/src/db/design_candidates.rs` mit `insert`, `list(status?)`, `get`, `set_status`.
2. `design_propose` in `DesignTools`: `vorschau` ist Pflicht bei `art` `bauteil` (die Galerie-Seite der Gruppe) und `muster` (die Muster-Seite), sonst optional; prüft Eingaben (höchstens 30 Operationen, zusammen höchstens 200 KB, Pfade nur unter `_vault/design/` und `path_allowed`), prüft jede Operation sofort gegen den Stand der Bibliothek und gibt je Operation „passt“ oder den Grund zurück; speichert auch bei Unpassendem (Sascha sieht es), Status `offen`. Ereignis `design://candidates` an die Oberfläche.
3. `src-tauri/src/design/candidates.rs`: `apply(id)` — alle Operationen prüfen, erst dann schreiben (`write_text` je Datei), vorher Inhalte in `before_json`; scheitert ein Schreiben mittendrin, wird das bereits Geschriebene aus `before_json` zurückgeschrieben und der Fehler in `result_text` gemeldet. Danach `index.py`, wenn `baukasten/kit/` oder `baukasten/galerie/` berührt ist (Python aus `PATH`, 60 s); fehlt Python, steht das in `result_text` und der Status ist trotzdem `uebernommen`. `reject(id)`. `revert(id)` — nur wenn jede berührte Datei noch den Hash nach der Übernahme hat, sonst Ablehnung mit Dateiliste.
4. Tauri-Befehle in `src-tauri/src/commands/design.rs`: `design_candidates_list`, `design_candidate_get`, `design_candidate_apply`, `design_candidate_reject`, `design_candidate_revert`; `pnpm bindings`.
5. Artefakt-Server: Weg `…/<bibliothek-token>/vorschlag/<id>/<pfad>` — Datei mit angewandten Operationen des Vorschlags, sonst Datei der Bibliothek; gleiche CSP wie `bibliothek/`.
6. Server-Anweisungen: `ToolSet::instructions()` in `src-tauri/src/mcp_access/tools.rs` (Vorgabe `None`); `src-tauri/src/mcp_access/rpc.rs` (Antwort auf `initialize`, Zeile 68–74) setzt `instructions` aus den Texten aller angebotenen Sätze, durch Leerzeile getrennt, oder lässt das Feld weg; `DesignTools::instructions()` liefert den Text aus dem README-Kontrakt wörtlich; die Beschreibung von `design_propose` nennt dieselben vier Auslöser.
7. `docs/decisions/091-design-vorschlaege.md` (Kontext Plan D, Optionen: direkt schreiben / Kandidat lokal; Entscheidung; Folgen: Rücknahme statt Papierkorb, Index per Python), `docs/konzept-vault.md` §20 Punkt 4 um „Design-Vorschläge vorgezogen (ADR 091)“, `docs/code-map.md`.

## AK

- Ein Vorschlag mit einer `neu`-, einer `ersetzen`- und einer `anhaengen`-Operation lässt sich über die Befehle übernehmen; danach stehen die Änderungen in der Bibliothek und `INDEX.md` ist neu geschrieben.
- Ein Vorschlag, dessen `alt`-Text inzwischen fehlt, wird bei der Übernahme abgelehnt und schreibt nichts.
- Rücknahme stellt die Dateien wieder her; nach einer fremden Änderung an einer berührten Datei lehnt sie ab.
- Die Vorschau-Adresse zeigt die Galerie-Seite mit dem neuen Bauteil, bevor es übernommen ist.
- Eine neu gestartete Session mit eingeschalteter Bibliothek zeigt den Auslöser-Text unter den Server-Anweisungen von `verwalter` im Systemprompt; bei abgeschalteter Bibliothek fehlt er.
- `pnpm check` grün.

## Report-Back
