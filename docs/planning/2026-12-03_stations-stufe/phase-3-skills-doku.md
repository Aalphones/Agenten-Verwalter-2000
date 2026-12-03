# Phase 3 — Planer-Skills und Doku

## Kontext

Lesen: README dieses Plans; im Master-Ordner der Agenten-Regeln `knowledge/topics/regeldateien.md` und `knowledge/topics/skill-evolution.md` (vor jeder Änderung); `~/.claude/skills/mode-planning/{SKILL,WORK}.md` → „Im Agenten-Verwalter“ bzw. „Nach dem Plan-Vorlegen“; `~/.claude/skills/mode-implementing/SKILL.md` → „Modellwahl pro Phase (private)“; `docs/glossary.md`.

## Akzeptanzkriterien

- Die Planer-Skills setzen je Station `tier` aus dem Phasen-Rating und lassen `model` weg — nur wenn das Schema von `implementation_create` `tier` kennt, sonst wie bisher. Ein Modell, das der Benutzer nennt, wird weiter als `model` gesetzt.
- Glossar kennt „Stufe“.

## Checkliste

- [ ] `mode-planning/SKILL.md` (und `WORK.md`, Stationen-Tabelle: Rolle → Stufe oder festes Modell wie bisher, wo die Rolle Opus verlangt)
- [ ] Eintrag im Decision-Log nach `skill-evolution.md`
- [ ] `docs/glossary.md`, README des Plans, `STATE.md`

## Report-Back
