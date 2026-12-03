# 084 — Mitgelieferte Standard-Skills

**Status:** angenommen · **Datum:** 2026-12-03

## Kontext

Stationen beginnen mit `/implement`, `/plan` oder `/review`, der Retro-Knopf mit `/session-review`. Wer keine eigenen Skills dieses Namens hat, bekam eine Session ohne Arbeitsanweisung. Der Verwalter soll die Abläufe mitbringen, ohne eigene Skills zu verdrängen.

## Optionen

- **Zusätzlicher Ordner per `--add-dir`** — verworfen: ein Skill von dort verdrängt einen gleichnamigen Befehl aus `~\.claude\commands`; der Ordner wäre unter Codex und Autark zusätzlich beschreibbar und stünde in der Ordnerliste des Reviews.
- **Ablage in `~\.claude`** — verworfen: die Dateien gerieten in den Abgleich der Bibliothek und veränderten die Einrichtung des Benutzers.
- **Plugin der Kommandozeile** — verworfen: der Name bekäme ein Präfix, Stationen und Retro-Knopf rufen aber den nackten Namen auf.
- **Ablage im Ordner des Vorhabens** — gewählt.

## Entscheidung

- Die fünf Texte (`implement`, `plan`, `review`, `commit`, `session-review`) liegen unter `src-tauri/src/skills/bundled/<name>/SKILL.md` und sind in die exe eingebunden.
- Beim Agenten-Start legt der Verwalter sie nach `<workspace>\.claude\skills\<name>\`, aber nur bei freiem Namen: hat der Benutzer oder ein Repository der Session einen Skill oder Befehl dieses Namens, wird der Ordner gelöscht. Auf den Vorrang der Kommandozeile ist kein Verlass.
- Sie greifen nur auf Aufruf (`disable-model-invocation: true`) und stehen in keiner Skill-Liste, die der Agent in seinen Anweisungen bekommt.
- Das `/`-Menü zeigt die freien unter „Mitgeliefert“ (`SkillOrigin::Builtin`).
- Kein Schalter in den Einstellungen: ein eigener Skill ersetzt den mitgelieferten.
- Die Texte sind deutsch, ohne Annahmen über Einrichtung oder Dateien des Benutzers; die Regeln des Projekts gehen vor. `implement` und `plan` lesen die Commit-Regeln aus dem Nachbarordner `../commit/SKILL.md`; fehlt er, gilt der eigene `commit`.

## Konsequenzen

- Der Name `session-review` ist festgelegt: der Retro-Knopf ruft ihn auf, und `retro/transcript.rs` erkennt Retro-Sessions daran.
- Ein während eines laufenden Agenten angelegter eigener Skill verdrängt den mitgelieferten erst beim nächsten Agenten-Start.
- Ändern sich die Werkzeuge `implementation_*` oder `report_*` oder die Dateinamen im Retro-Ordner, müssen die Texte nachgezogen werden.
