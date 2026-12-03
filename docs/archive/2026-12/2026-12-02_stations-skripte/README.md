# Projekteigene Stations-Skripte

Ein Repository legt unter `.verwalter/stationen.json` fest, was der Verwalter beim Start einer Station, vor ihrer Fertigmeldung (Gate) und nach ihrer Fertigmeldung ausführt: Programme aus dem Repo (Git-Lage, STATE-Auszug, Wissensbasis-Check) und Werkzeug-Aufrufe an MCP-Server (Ticket starten, Ticket und Kommentare lesen, Ticket abschließen). Der Verwalter bleibt projektunabhängig; das Projektwissen steht in der Manifest-Datei. Anlass: die Retro „MI Settings aufräumen“ zählte rund sechs gleiche Aufrufe je Station (Ticket, Kommentare, Wiki, Git-Stand, Abschluss, Kommentar). Erstnutzer ist facepass.

## Overview

| Phase | Thema | Rating | Status |
|---|---|---|---|
| 1 | Felder `vars` an Umsetzung und Phase, Feld `bericht` an der Fertigmeldung ([phase-1-vars-und-bericht.md](phase-1-vars-und-bericht.md)) | standard | complete |
| 2 | Kern: Manifest lesen, Platzhalter, Programm- und MCP-Schritte ausführen, Probe ([phase-2-kern.md](phase-2-kern.md)) | heikel | complete |
| 3 | Verdrahtung in Start, Gate und Abschluss der Station, Doku, ADR 082 ([phase-3-verdrahtung.md](phase-3-verdrahtung.md)) | standard | complete |
| 3a | Retro- und Prüf-Skills des Benutzers schlagen Stations-Skripte vor und prüfen vorhandene auf Nutzen (außerhalb des Repos; Auftrag im Brief der Station) | standard | complete |
| 4 | facepass: Manifest, Skills ohne doppelte Schritte; Plan-Abschluss mit Versions-Tag ([phase-4-facepass.md](phase-4-facepass.md)) | standard | complete |

Reihenfolge 1 → 2 → 3 → 3a → 4, jede baut auf der vorigen auf (3a braucht das fertige Format aus Phase 3). Phase 4 braucht das facepass-Repository im Vorhaben (Benutzer-Station davor).

## Entscheidungen des Benutzers (2026-12-02)

- MCP-Aufrufe macht der Verwalter selbst nach dem Manifest (Schrittart `mcp`), mit dem vorhandenen MCP-Client des autarken Agenten; Programme laufen als Schrittart `run`.
- Keine Freigabe: was im Repo liegt, läuft — wie heute `.mcp.json` und Repo-Hooks.
- Drei Hook-Punkte: `start`, `gate`, `abschluss`. Arbeitsbaum anlegen und Sichtabnahme bleiben Repo-Skripte, die der Agent selbst aufruft.
- Scheitert ein Start-Schritt, startet die Station trotzdem; die erste Nachricht nennt den Fehler.
- Ticketbezug über neue Felder `vars` an Umsetzung und Phase (`implementation_create`, `implementation_set_phases`).
- Der Stations-Kommentar kommt über ein neues optionales Feld `bericht` an `implementation_complete_station`.
- facepass wird im selben Plan umgestellt (letzte Phase).
- Skripte dürfen auch in einem Skill-Ordner liegen: das Manifest bleibt im Repo, `run`-Schritte erreichen sie über den Platzhalter `{skill:<name>}`.
- Die Retro- und Prüf-Skills sollen wiederkehrende Aufrufketten als Manifest-Schritte vorschlagen; eigene Phase 3a nach Phase 3.
- Der Prüf-Skill prüft außerdem vorhandene Schritte, Skripte und Skills, ob sie noch gebraucht werden oder optimiert werden sollten. Dafür schreibt der Verwalter je Schritt-Lauf eine Zeile Laufprotokoll.
- Der Prüf-Skill belegt den Nutzen mit den Verbrauchsauswertungen des Verwalters (`consumption_rules`, `consumption_whatif`, `consumption_compare` gegen Verbrauchsmarken). Phase 4 setzt dafür eine Marke, sobald facepass die Stations-Skripte nutzt.

## Von mir gesetzt

- Manifest-Ort `<Haupt-Checkout>/.verwalter/stationen.json`, JSON — keine neue Abhängigkeit, Editoren kennen das Format; Skripte behalten ihre echte Endung.
- Jedes Repository des Vorhabens wird geprüft, in der Reihenfolge der Repository-Liste des Vorhabens; gelesen wird aus dem Haupt-Checkout, nicht aus Ticket-Arbeitsbäumen — so wirkt ein Manifest erst nach dem Merge.
- Programme starten direkt (Programm + Argumente), nie über eine Shell — Platzhalter wie `{bericht}` können Backticks und Anführungszeichen tragen; über `bash -c` würden sie ausgeführt.
- Gate: Exit ≠ 0 oder MCP-Fehler lehnt die Fertigmeldung ab, jedes Mal (anders als die einmalige Berichtslücke). Ein unlesbares Manifest blockiert nie, es wird als Hinweis gemeldet.
- Abschluss läuft nach dem Speichern der Fertigmeldung; Fehler werden dem Agenten in der Antwort gemeldet, die Fertigmeldung bleibt gültig.
- Nur Stationen mit `by: agent` lösen Hooks aus; eine Benutzer-Station (Merge) nicht.
- Ein Schritt, dessen Platzhalter keinen Wert hat (fehlende `vars`, leerer `bericht`), wird übersprungen und als übersprungen gemeldet — so kann der Agent per leerem `bericht` die Abschluss-Schritte selbst übernehmen.
- `bericht` wird nicht gespeichert; er wird nur an die Abschluss-Schritte gereicht.
- Laufprotokoll ohne Aufräumung: eine Zeile ≈ 100 Byte, bei 10 Schritten × 50 Stationen je Woche rund 26 000 Zeilen im Jahr.
- Keine Anzeige der `vars` auf der Karte (Regel „Chat first“); sie erscheinen in `implementation_get` mit `details`.

## Kontrakt

### Manifest `.verwalter/stationen.json`

```json
{
  "version": 1,
  "start": [
    { "name": "Ticket starten", "mcp": { "server": "manager", "tool": "start_work", "arguments": { "ref": "{vars.task}" } }, "stages": ["Umsetzung"] },
    { "name": "Ticket", "mcp": { "server": "manager", "tool": "get_work_item", "arguments": { "ref": "{vars.task}" } }, "max_chars": 6000 },
    { "name": "Repo-Lage", "run": ["uv", "run", "tools/lage.py", "--fetch"], "timeout_s": 90 }
  ],
  "gate": [
    { "name": "Wissensbasis", "run": ["uv", "run", "--quiet", "tools/kb/__main__.py", "check"], "stages": ["Umsetzung"] }
  ],
  "abschluss": [
    { "name": "Ticket abschließen", "mcp": { "server": "manager", "tool": "complete_work", "arguments": { "ref": "{vars.task}", "message": "{bericht}", "duration": "auto" } } }
  ]
}
```

(Beispiel; die echten facepass-Argumente legt Phase 4 nach dem Schema des Servers fest.)

| Feld | Regel |
|---|---|
| `version` | Pflicht, genau `1` |
| `start`, `gate`, `abschluss` | optional, Liste von Schritten, je höchstens 12 |
| `name` | Pflicht, 1–60 Zeichen, eindeutig je Hook-Punkt |
| `run` | Liste: Programm, dann Argumente (1–40 Einträge); genau eins von `run` und `mcp` |
| `mcp` | `server` (Name wie in `~/.claude.json`/`.mcp.json`), `tool` (Name ohne Präfix), `arguments` (JSON-Objekt, Vorgabe `{}`) |
| `stages` | optional, Liste von Stufennamen; Schritt läuft nur bei Stationen dieser Stufe (Vergleich ohne Groß-/Kleinschreibung) |
| `timeout_s` | nur `run`, 1–600, Vorgabe 60 |
| `max_chars` | 100–20000, Vorgabe 4000; längere Ausgabe wird gekürzt mit Zeile `… gekürzt (<n> Zeichen)` |

Unbekannte Felder, unbekannte Platzhalter oder verletzte Regeln machen das ganze Manifest ungültig (Fehlersatz nennt Feld und Schritt).

### Platzhalter

In jedem String von `run` und von `mcp.arguments` (rekursiv, auch in verschachtelten Objekten und Listen): `{source}`, `{implementation}` (Name), `{phase.key}`, `{phase.title}`, `{stage}`, `{repo}` (absoluter Pfad des Haupt-Checkouts), `{workspace}` (Ordner des Vorhabens), `{vars.<schlüssel>}` (Phase vor Umsetzung), `{skill:<name>}` (absoluter Pfad des Skill-Ordners `<name>`, Name `^[a-z0-9][a-z0-9-]{0,63}$`: zuerst `<Haupt-Checkout>/.claude/skills/<name>`, dann `.claude/skills/<name>` im Benutzerordner; fehlt beides, scheitert der Schritt mit „Skill <name> nicht gefunden“), nur in `abschluss` zusätzlich `{result}` und `{bericht}`. `{{` und `}}` stehen für wörtliche Klammern. Fehlt ein Wert (Schlüssel nicht gesetzt, leerer `bericht`), wird der Schritt übersprungen.

### Umgebung der `run`-Schritte

Arbeitsordner = Haupt-Checkout; Umgebungsvariablen `VERWALTER_HOOK` (`start|gate|abschluss`), `VERWALTER_SOURCE`, `VERWALTER_STAGE`, `VERWALTER_PHASE_KEY`, `VERWALTER_PHASE_TITLE`, `VERWALTER_WORKSPACE`, je Var `VERWALTER_VAR_<SCHLÜSSEL in Großbuchstaben>`, dazu `PYTHONUTF8=1` und `PYTHONIOENCODING=utf-8`. stdin leer. Ausgabe = stdout, bei Exit ≠ 0 zusätzlich die letzten 20 Zeilen stderr. `\r\n` wird zu `\n`.

### `vars` und `bericht`

- `implementation_create`: optional `vars` (Objekt) auf oberster Ebene und je Phase; `implementation_set_phases`: optional `vars` je Phase. Schlüssel `^[a-z][a-z0-9_]{0,31}$`, Werte Strings bis 200 Zeichen, höchstens 20 Schlüssel.
- `implementation_complete_station`: optional `bericht` (String, bis 20000 Zeichen).

### Ausgabe-Block (Text, den Start, Gate und Abschluss erzeugen)

```
Stations-Skripte (start):
## facepass · Ticket
<Ausgabe>
## facepass · Repo-Lage — gescheitert: Exit 1
<stderr-Ende>
## facepass · Ticket starten — übersprungen: {vars.task} fehlt
```

Gesamtlänge je Hook-Punkt höchstens 30000 Zeichen; Rest `… gekürzt (<n> Zeichen)`.

### Laufprotokoll

Tabelle `station_hook_runs (id INTEGER PRIMARY KEY, project_id TEXT NOT NULL, station_id TEXT NOT NULL, repo TEXT NOT NULL, hook TEXT NOT NULL /*start|gate|abschluss*/, step TEXT NOT NULL, outcome TEXT NOT NULL /*ok|failed|skipped*/, reason TEXT /*Kurzgrund bei failed/skipped, höchstens 200 Zeichen*/, duration_ms INTEGER NOT NULL, output_chars INTEGER NOT NULL, at REAL NOT NULL)`, Index auf `(repo, hook, step, at)`. Je ausgeführtem oder übersprungenem Schritt eine Zeile; Schritte, die der Stufen-Filter ausschließt, schreiben keine. Auswertung: `station-hooks-probe stats <Datenbank-Kopie> [--tage <n>]` druckt je Repo · Hook · Schritt: Läufe, gescheitert, übersprungen, Median-Dauer, letzter Lauf.

## Finale AK

- [ ] Eine Station eines Vorhabens mit Manifest bekommt in ihrer ersten Nachricht den Block „Stations-Skripte (start)“ mit den Ausgaben der Start-Schritte; ohne Manifest ist die erste Nachricht unverändert.
- [ ] Ein Gate-Schritt mit Exit ≠ 0 lehnt `implementation_complete_station` mit dem Ausgabe-Block als Grund ab; nichts wird gespeichert.
- [ ] Nach einer Fertigmeldung mit `bericht` laufen die Abschluss-Schritte; ihr Ergebnis steht in der Antwort an den Agenten.
- [ ] Die erste Nachricht nennt die Abschluss-Schritte, die `{bericht}` verwenden, damit der Agent sie nicht selbst ausführt.
- [ ] `station-hooks-probe` zeigt für ein Repo und einen Hook-Punkt die aufgelösten Schritte (`--dry`) bzw. führt sie aus; `stats` druckt das Laufprotokoll je Schritt.
- [ ] Der Prüf-Skill bewertet vorhandene Manifest-Schritte, Skill-Skripte und Skills nach Nutzung (Laufprotokoll, Retro-Daten, Verbrauchsauswertungen) und schlägt Löschen oder Optimieren mit geschätzter Einsparung vor.
- [ ] facepass hat ein Manifest; die facepass-Skills verlangen die vom Manifest erledigten Aufrufe nicht mehr doppelt.

## Konfidenz-Ausweis

- 🟡 Gate und Abschluss laufen im MCP-Thread der Fertigmeldung; dauern sie lange, wartet der Agent. Check in Phase 3: Fertigmeldung mit einem Gate-Schritt `["powershell","-NoProfile","-Command","Start-Sleep 70"]` über `implementation-probe complete` messen — Agent-seitiges Zeitlimit der Claude-Kommandozeile für MCP-Aufrufe nicht überschreiten (Vorgabe in Phase 3 notieren).
- 🟡 Manager: lange `complete_work`-Nachrichten brechen die Verbindung (Vault-Fehlerklasse). Der Abschluss meldet den Fehler an den Agenten, der dann kürzer selbst abschließt; Check in Phase 4: Länge typischer facepass-Stationskommentare gegen einen echten Abschluss im ersten Live-Lauf.
- 🟡 Parameternamen der Manager-Werkzeuge (`ref`, `message`, …) sind im Beispiel geraten; falsche Namen führt der Manager klaglos falsch aus. Check in Phase 4: Schemas per `mcp-probe … list` bzw. ToolSearch lesen, bevor das Manifest geschrieben wird.

Fehlerklassen geprüft (Vault): werkzeuge/manager.md, werkzeuge/bash-shell.md, sprachen/python.md, systeme/sqlite.md — einschlägige stehen als Prüfpunkte in den Phasen.

## Summary

Projekteigene Stations-Skripte: ein Repository legt unter `.verwalter/stationen.json` Schritte für Start, Gate und Abschluss einer Station fest (Programme und MCP-Aufrufe), Felder `vars` und `bericht` an Umsetzung und Fertigmeldung, Laufprotokoll, Prüf- und Retro-Skills des Benutzers, facepass als Erstnutzer. Alle Phasen complete; belegt per Prüfkette und `station-hooks-probe --dry`, nichts davon in einer echten Station gelaufen.

## Files touched

Verwalter: `src-tauri/src/station_hooks/`, Anbindung in Start, Gate und Abschluss der Fertigmeldung, Migrationen 027 und 028, `docs/stations-skripte.md`, ADR 082. facepass: `.verwalter/stationen.json`, `.claude/skills/project-implementing/{SKILL.md,references/session-start.md}`, `.claude/skills/project-planning/references/verwalter.md`. Außerhalb von Repos: User-Skills `session-review` und `audit` (Phase 3a).

## Commits

Verwalter: 29300b3, 954a7e8, 7af443f, 7f06179 sowie Abschluss- und Release-Commit. facepass: 0955558 (direkt auf `master`, ohne Ticket und Arbeitsbaum auf ausdrückliche Anweisung des Benutzers).

## Deviations from plan

- facepass: Commit direkt auf `master` im Hauptbaum, ohne Ticket, Branch und Arbeitsbaum (Benutzer: „mach einfach im Maschinenraum auf master“); gepusht. Folge: das Manifest wirkt ab dem nächsten Stationsstart eines Vorhabens mit facepass.
- Probe der lesenden Schritte ohne `--dry` entfiel: der Benutzer wählte „nur trocken prüfen“, kein Ticket genannt. Trocken geprüft: `start`, `gate`, `abschluss` laden fehlerfrei, Platzhalter lösen auf.
- Stufenzuordnung nach facepass-Skills: `start_work` bei Test, Umsetzung, Fix-Runde, Abschluss, Merge (nicht bei Review und Merge-Review, deren Ticket schon abgeschlossen ist bzw. die am Goal kommentieren); `complete_work` bei Umsetzung, Fix-Runde, Abschluss, Merge; `add_comment` am Phasen-Task bei Review, am Goal bei Merge-Review; Test schließt per `pause_work` selbst ab (kein Manifest-Schritt). Wissensbasis-Check als Gate bei Umsetzung, Fix-Runde, Abschluss, Merge.
- Server-Schema: `list_comments` und `get_wiki_page` haben kein `max_chars`; die Kürzung läuft über das Manifest-Feld `max_chars` am Schritt.
- Verbrauchsmarke „Stations-Skripte facepass aktiv“ am 2026-12-03 gesetzt.

## Follow-ups

- Nicht live erprobt: Start-Block, Gate-Ablehnung, Abschluss mit `bericht`, 70-s-Messung, MCP-Pfad gegen den echten Manager, lesende Probe gegen ein echtes Ticket; ein echter `complete_work` mit langem `bericht` (Verbindungsabbruch bei langen Nachrichten bleibt 🟡).
- `consumption_compare` gegen die Marke erst nach einigen Stationen mit Manifest aussagekräftig.
- facepass: `regelabgleich verweise` meldet 7 Befunde, alle schon vor dieser Änderung vorhanden (u. a. `../tools/testlauf.py`, `references/ui.md`); `kb check` erzeugt beim Lauf Änderungen an `docs/INDEX.md` (Abschnitt „Registrierte Quellen“), die nicht mitcommittet wurden.

- Mitgelieferte Standard-Skills (vom Benutzer am 2026-12-02 als eigener Plan nach diesem bestellt): der Verwalter liefert einen allgemeinen Kern der Ablauf-Skills mit (Umsetzen, Planen, Committen, Retro, Prüfen), damit Stationen auch ohne eigene Skills des Benutzers funktionieren; Benutzer- und Projekt-Skills gleichen Namens haben Vorrang. Planen, sobald die Stations-Skripte in Betrieb sind.
