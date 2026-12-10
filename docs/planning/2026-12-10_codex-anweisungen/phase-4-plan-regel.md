# Phase 4 — Plan-Regel für Codex-Stationen

Rating: mechanisch.

## Kontext

- Regeldatei außerhalb des Repositories: der Planer-Skill (`mode-planning/SKILL.md`) im Master des Benutzers. Vor dem ersten Edit die Regeldatei-Anleitung des Benutzers lesen (`knowledge/topics/regeldateien.md`): nur Anweisungen, keine Vorfall-Erzählung; die Ausnahme steht im Satz der Regel; Master über den Laufwerkspfad editieren, nie über `~/.claude/skills/` (`Get-Item "$env:USERPROFILE\.claude\sync" | Select-Object Target` zeigt den Master-Ordner; Skills liegen darunter in `skills\mode-planning\`). Das Edit-Werkzeug wirkt auf dem Master sofort, der Nachlauf-Hook spiegelt.
- Zu ändern ist der Spiegelstrich „**Betriebsart je Station.**“ im Abschnitt „Im Agenten-Verwalter (beide Profile)“. `WORK.md` bleibt unverändert (die Stationen-Tabelle gilt für Claude-Modelle).
- Schema von `implementation_create`/`implementation_set_phases` (Stand 2026-12-10): je Station `operating_mode` (`claude|codex|claudeCodeLocal|standalone`), `model` (bei `codex`: Kennung aus der Modellliste von Codex), `effort` (`low|medium|high|xhigh|max`), `tier`. Ein Feld `codex_model` gibt es dort nicht; `implementation_set_station_plan` ist ein Befehl der Oberfläche und kein Planer-Werkzeug.
- Repository-Seite: ADR 079, Abschnitt „Stationen“ (`docs/decisions/079-betriebsart-je-session.md`, Zeilen 93–99).

## Wortlaut der Regel (an den bestehenden Spiegelstrich anhängen, keine Zeilenumbrüche im Fließtext)

„Setzt eine Station `operating_mode: codex`, setzt der Planer in derselben Station ausdrücklich `model` (Codex-Kennung) und `effort`, nie nur die Betriebsart: `model` ist die vom Benutzer genannte Kennung, sonst die der letzten Codex-Station des Vorhabens, sonst eine Rückfrage per AskUserQuestion; `effort` ist der vom Benutzer genannte, sonst aus dem Rating `mechanisch` → `low`, `standard` → `medium`, `heikel` → `high`. Ohne beides läuft die Station mit dem Standardmodell von Codex, und Retro und Verbrauch können sie nicht benennen.“

## Checkliste

- [x] Regeldatei-Anleitung gelesen; Master-Pfad aufgelöst.
- [x] Regel am Spiegelstrich „Betriebsart je Station“ im Master-`SKILL.md` ergänzt (ein Absatz, eine Zeile).
- [x] Prüfstein erfüllt: die Regel ändert, was der Planer tut (Felder setzen) — kein Erzähltext, kein Datum, keine Retro-Nummer.
- [x] ADR 079, Abschnitt „Stationen“: Nachtrag 2026-12-10: der Planer setzt für Codex-Stationen `model` und `effort` ausdrücklich (Ort der Regel: Planer-Skill des Benutzers, ohne Pfad zu `~/.claude`).
- [x] Commit im Repository (nur die ADR-Änderung) nach `docs/conventions/commits.md`; die Master-Änderung hat keinen Git-Commit in diesem Repository.

## AK

- Der Spiegelstrich im Master-`SKILL.md` enthält die Regel mit den Feldnamen `model` und `effort` und der Abbildung Rating → Aufwand.
- Die Kopie unter `~/.claude/skills/mode-planning/SKILL.md` enthält denselben Satz (Spiegel gelaufen).
- ADR 079 trägt den Nachtrag.

## Report-Back

Regel steht im Master-`SKILL.md` von `mode-planning` am Spiegelstrich „Betriebsart je Station“ (Zeile 195, ein Absatz); die lokale Kopie unter `~/.claude/skills/` trägt denselben Satz (Spiegel gelaufen). ADR 079, Abschnitt „Stationen“, hat den Nachtrag 2026-12-10. Abweichung: der Nachtrag nennt zusätzlich, dass `implementation_create` nur `model` kennt und `codex_model` die Spalte dahinter ist.
