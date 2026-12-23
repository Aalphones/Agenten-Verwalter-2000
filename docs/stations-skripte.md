# Stations-Skripte

Ein Repository legt unter `.verwalter/stationen.json` fest, was der Verwalter beim Start einer Station (`start`), vor ihrer Fertigmeldung (`gate`) und danach (`abschluss`) ausführt: Programme aus dem Repo und Werkzeug-Aufrufe an MCP-Server. Entscheidung: [ADR 082](decisions/082-stations-skripte.md).

## Wo und wann

- Gelesen wird aus dem Haupt-Checkout jedes Repositories des Vorhabens, in der Reihenfolge der Repository-Liste — nicht aus Ticket-Arbeitsbäumen; ein Manifest wirkt erst nach dem Merge.
- Nur Stationen des Agenten lösen Hooks aus, nicht Stationen des Benutzers (Merge).
- Keine Freigabe: was im Repo liegt, läuft mit den Rechten des Benutzers.

## Manifest

| Feld | Regel |
|---|---|
| `version` | Pflicht, genau `1` |
| `start`, `gate`, `abschluss` | optional, Liste von Schritten, je höchstens 12 |
| `required_vars` | optional, Liste von Schlüsseln nach dem Muster der `vars`; siehe „Pflicht-Werte“ |
| `name` | Pflicht, 1–60 Zeichen, eindeutig je Hook-Punkt |
| `run` | Liste: Programm, dann Argumente (1–40 Einträge); genau eins von `run` und `mcp` |
| `mcp` | `server` (Name wie in `~/.claude.json`/`.mcp.json`), `tool` (Name ohne Präfix), `arguments` (JSON-Objekt, Vorgabe `{}`) |
| `stages` | optional, Stufennamen; der Schritt läuft nur bei Stationen dieser Stufe (ohne Groß-/Kleinschreibung) |
| `timeout_s` | nur `run`, 1–600, Vorgabe 60 |
| `max_chars` | 100–20000, Vorgabe 4000; längere Ausgabe wird gekürzt (`… gekürzt (<n> Zeichen)`) |

Unbekannte Felder, unbekannte Platzhalter oder verletzte Regeln machen das ganze Manifest ungültig; der Fehlersatz nennt Feld und Schritt, gemeldet wird er als Hinweis im Ausgabe-Block.

Programme starten direkt (Programm + Argumente), nie über eine Shell: Platzhalter wie `{bericht}` können Backticks und Anführungszeichen tragen.

## Platzhalter

In jedem String von `run` und `mcp.arguments` (rekursiv):

- `{source}`, `{implementation}`, `{phase.key}`, `{phase.title}`, `{stage}`
- `{repo}` (absoluter Pfad des Haupt-Checkouts), `{workspace}` (Ordner des Vorhabens)
- `{vars.<schlüssel>}` — Phase vor Umsetzung
- `{skill:<name>}` — absoluter Pfad des Skill-Ordners (zuerst `<Haupt-Checkout>/.claude/skills/<name>`, dann im Benutzerordner); so erreicht ein `run`-Schritt Skripte in einem Skill-Ordner. Fehlt der Skill, scheitert der Schritt.
- nur in `abschluss`: `{result}` und `{bericht}`
- `{{` und `}}` stehen für wörtliche Klammern.

Fehlt ein Wert (Var nicht gesetzt, leerer `bericht`), wird der Schritt übersprungen und als übersprungen gemeldet. So kann der Agent per leerem `bericht` die Abschluss-Schritte selbst übernehmen. Damit eine fehlende Var nicht erst beim Lauf auffällt, hängen `implementation_create` und `implementation_set_phases` eine Warnung an ihre Antwort, sobald eine genannte Phase für eine ihrer Stufen eine `{vars.…}` nicht setzt, die ein passender Schritt braucht (Umsetzung, darüber bisherige und genannte Vars der Phase).

## Pflicht-Werte

`"required_vars": ["goal", "task", "repo"]` auf oberster Ebene verlangt diese Werte für jede Phase ([ADR 101](decisions/101-pflicht-werte-im-manifest.md)). Ohne das Feld gilt nur die Warnung oben.

- `implementation_create` und `implementation_set_phases` speichern nichts, wenn einer Phase ein Pflicht-Wert fehlt (Umsetzung, darüber Phase; leer zählt als fehlend); die Abweisung nennt Phase und Werte.
- Eine angehängte Phase `3b` übernimmt fehlende Pflicht-Werte von der vorhandenen Phase `3`.
- Eine begonnene Phase bekommt Werte über `implementation_set_phases` nachgetragen, zusammen mit ihren noch offenen Stationen.
- Bei mehreren Repositories gilt die Vereinigung aller Listen. Ein ungültiges Manifest zählt nicht.
- 🔴 Erst den Verwalter aktualisieren, dann das Feld eintragen: Das Manifest wird mit `deny_unknown_fields` gelesen, ein älterer Verwalter lehnt die ganze Datei ab.

## Umgebung der `run`-Schritte

Arbeitsordner = Haupt-Checkout. Umgebungsvariablen `VERWALTER_HOOK`, `VERWALTER_SOURCE`, `VERWALTER_STAGE`, `VERWALTER_PHASE_KEY`, `VERWALTER_PHASE_TITLE`, `VERWALTER_WORKSPACE`, je Var `VERWALTER_VAR_<SCHLÜSSEL>`, dazu `PYTHONUTF8=1` und `PYTHONIOENCODING=utf-8`. stdin leer. Ausgabe = stdout; bei Exit ≠ 0 zusätzlich die letzten 20 Zeilen stderr.

## Verhalten

- **start:** Die Ausgabe steht als Block „Stations-Skripte (start):“ in der ersten Nachricht. Ein gescheiterter Schritt verhindert den Start nicht. Verwenden Abschluss-Schritte `{bericht}`, nennt die erste Nachricht sie und bittet den Agenten, sie nicht selbst auszuführen.
- **gate:** Läuft vor dem Speichern der Fertigmeldung, im Hintergrund ([ADR 094](decisions/094-gate-im-hintergrund.md)). Exit ≠ 0 oder ein MCP-Fehler lehnt sie ab, jedes Mal; der Ausgabe-Block ist der Grund, gespeichert wird nichts. Ist das Gate 40 s nach Beginn der Meldung nicht fertig, ist die Meldung vorgemerkt ([ADR 102](decisions/102-fertigmeldung-vormerken.md)): bei grünem Gate schließt der Verwalter die Station ohne weiteren Aufruf ab, bei rotem bekommt die Session den Ausgabe-Block als Nachricht. Nach einem Neustart der App läuft das Gate einer vorgemerkten Station neu; seine Schritte müssen das vertragen.
- **abschluss:** Läuft nach dem Speichern, im Hintergrund. Der Ausgabe-Block hängt an der Antwort der Fertigmeldung; Fehler lassen die Station trotzdem fertig. Läuft er bei der Antwort noch, liefert ein weiterer Aufruf von `implementation_complete_station` sein Ergebnis. War die Meldung vorgemerkt, steht der Block als Zeile im Chat der Station.
- Gate und Abschluss laufen in einem eigenen Thread je Station; der Agent wartet auf beide zusammen höchstens 40 s. Die Gesamtlänge des Blocks ist je Hook-Punkt auf 30000 Zeichen begrenzt.

## `vars` und `bericht`

- `implementation_create`: optional `vars` (Objekt) oben und je Phase; `implementation_set_phases`: optional `vars` je Phase. Schlüssel `^[a-z][a-z0-9_]{0,31}$`, Werte Strings bis 200 Zeichen, höchstens 20.
- `implementation_complete_station`: optional `bericht` (bis 20000 Zeichen); wird nicht gespeichert, nur an die Abschluss-Schritte gereicht. Optional `notes` (1 bis 10 Einträge, je wie `report_note`); sie landen im Review-Bericht der Phase.

## Laufprotokoll

Je ausgeführtem oder übersprungenem Schritt eine Zeile in `station_hook_runs` (Läufe, Ergebnis, Dauer, Ausgabelänge); Schritte, die der Stufenfilter ausschließt, schreiben keine. Auswertung an einer Datenbank-Kopie: `station-hooks-probe stats <Kopie> [--tage <n>]`.

## Beispiel

```json
{
  "version": 1,
  "start": [
    { "name": "Ticket starten", "mcp": { "server": "manager", "tool": "start_work", "arguments": { "ref": "{vars.task}" } }, "stages": ["Umsetzung"] },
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

Prüfen ohne Ausführen: `station-hooks-probe <Repo-Ordner> <start|gate|abschluss> --dry`.
