# Stufe je Station: empfohlenes Claude- und Codex-Modell

Jede Station bekommt eine Stufe (`mechanisch`, `standard`, `heikel`). Daraus empfiehlt der Verwalter je ein Claude- und ein Codex-Modell, zeigt beide auf der Stationskarte und im Modellmenü der Station und startet die Station damit, wenn kein Modell ausdrücklich geplant ist.

| Phase | Inhalt | Stufe | Status |
|---|---|---|---|
| 1 | [Core: Feld, Empfehlung, Start](phase-1-core.md) | standard | complete |
| 2 | [Oberfläche: Karte und Modellmenü](phase-2-oberflaeche.md) | standard | complete |
| 3 | [Planer-Skills und Doku](phase-3-skills-doku.md) | mechanisch | complete |

## Entscheidungen (vom Benutzer)

- Eigenes Stufen-Feld statt Ableitung aus dem Claude-Modell.
- Anzeige auf der Stationskarte und im Modellmenü der Station.
- Ohne geplantes Modell startet die Station mit dem empfohlenen.

| Stufe | Claude | Codex |
|---|---|---|
| mechanisch | Sonnet | neuestes Luna |
| standard | Sonnet | neuestes Sol |
| heikel | Opus Plan | neuestes Astra |

## Von mir gesetzt

- Ein ausdrücklich geplantes Modell schlägt die Empfehlung, die Empfehlung schlägt das geerbte Modell.
- „Neuestes“ = höchste Versionsnummer unter den Kennungen `gpt-<Version>-<Familie>` aus `model/list` (Stand 2026-12-03: `gpt-6-luna`, `gpt-6.2-sol`, `gpt-6.2-astra`). Terra wird nie empfohlen. Fehlt eine Familie, gibt es keine Codex-Empfehlung, und die Station erbt wie bisher.
- Die Stufe bestimmt nur das Modell, weder Betriebsart noch Denkaufwand. Lokale Betriebsarten haben keine Empfehlung.
- Stationen ohne Stufe (alle bestehenden, selbst angelegte Sessions) verhalten sich wie heute und zeigen nichts.
- Die Stufe setzt nur der Planer; auf der Karte ist sie nicht änderbar.
- Eine Empfehlung zählt nicht als Plan-Abweichung (kein Gelb, wenn die Session danach das Modell wechselt).
- Kein Entwurf für die Oberfläche: eine Textzeile auf der Karte, eine Marke „Empfohlen“ in der Menüzeile, freihändig.

## Kontrakt

- Typ `StationTier` (Rust, ts-rs): `mechanisch` | `standard` | `heikel`.
- `StationInput.tier: Option<String>` in `implementation_create` und `implementation_set_phases`; unbekanntes Wort → Validierungsfehler mit Feldname.
- `StationView.tier: Option<StationTier>`, `StationView.recommended_model: Option<ModelId>` (Claude, im Core aus der Stufe berechnet).
- `CodexModel.recommended_for: Vec<StationTier>` (im Core beim Lesen von `model/list` gesetzt). Die Oberfläche kennt keine eigene Zuordnungstabelle.
- `tier` gehört nicht zu `StationPlan`: eine Wahl im Modellmenü darf die Stufe nicht löschen.
- Migration `029_station_tier.sql`, ADR 083.

## Finale Akzeptanzkriterien

1. `implementation_create` mit `tier: "mechanisch"` ohne `model` legt eine Station an, die in Claude mit Sonnet und in Codex mit dem neuesten Luna startet.
2. Dieselbe Station mit ausdrücklichem `model` startet mit diesem Modell.
3. Die Karte einer Station mit Stufe zeigt eine Zeile mit Stufe, Claude- und Codex-Empfehlung; die Zeile erklärt sich per Tooltip.
4. Im Modellmenü dieser Station trägt in den Reitern Claude und Codex je genau eine Zeile „Empfohlen“.
5. Eine Umsetzung aus der Zeit vor der Migration sieht aus und startet wie vorher.

## Risiken und Wackelstellen

- 🟡 Die Codex-Zuordnung hängt am Namensmuster der Kennungen. Benennt OpenAI um, verschwindet die Empfehlung still. Check: Probe gegen `model/list` in Phase 1.
- 🟡 Beim Start fragt der Core die Codex-Modellliste ab (bis 20 s bei hängendem `codex app-server`). Check in Phase 1: läuft `apply_plan` abseits des UI-Threads?
- 🟡 Projekt-eigene Planungs-Skills (z. B. facepass) setzen keine Stufe, bis sie nachgezogen sind.
- Alternative ohne Migration (Stufe aus dem Claude-Modell ableiten) wurde verworfen: sie kann mechanisch und standard nicht unterscheiden.
- Fehlerklassen geprüft (TypeScript, React; für Rust, Tauri, SQLite gibt es keine Entity): keine einschlägig.

## Summary

Die Stationsstufe steuert die Empfehlungen auf der Karte, im Modellmenü und beim Start. Die Planer-Skills übernehmen das Phasen-Rating, sobald das Werkzeugschema die Stufe unterstützt.

## Files touched

Stationsplanung, Startlogik, Codex-Modellliste, Migration 029 und Anzeige in Karte und Modellmenü. Die Planer-Skills `mode-planning/SKILL.md` und `WORK.md` wurden im Regel-Master aktualisiert und lokal gespiegelt. Glossar und Code-Map beschreiben die Stationsstufe.

## Commits

- `de09c1c` — Stationsstufe speichern und Modelle empfehlen.
- `9a22994` — Empfehlungen in Karte und Modellmenü anzeigen.
- Planabschluss und Archivierung im Commit, der diese Archivfassung einführt.

## Deviations from plan

Für Abschluss und Auslieferung im Arbeitsprofil gilt die Stufe `standard`. Der Gesamt-Review erhält `heikel` und behält sein festes Claude-Modell.

## Follow-ups

- In der laufenden App stehen die Laufzeitbelege für die finale Abnahme aus. Dazu gehören Modellwahl beim Start, Anzeige in Karte und Menü sowie das Verhalten älterer Stationen ohne Stufe.
- Projekt-eigene Planer wie facepass können die Stufe übernehmen, sobald ihre Stationsplanung nachgezogen wird.
