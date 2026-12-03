# Phase 3 — Planer-Skills und Doku

Status: complete

## Kontext

Lesen: README dieses Plans; im Master-Ordner der Agenten-Regeln `knowledge/topics/regeldateien.md` und `knowledge/topics/skill-evolution.md` (vor jeder Änderung); `~/.claude/skills/mode-planning/{SKILL,WORK}.md` → „Im Agenten-Verwalter“ bzw. „Nach dem Plan-Vorlegen“; `~/.claude/skills/mode-implementing/SKILL.md` → „Modellwahl pro Phase (private)“; `docs/glossary.md`.

## Akzeptanzkriterien

- Die Planer-Skills setzen je Station `tier` aus dem Phasen-Rating und lassen `model` weg — nur wenn das Schema von `implementation_create` `tier` kennt, sonst wie bisher. Ein Modell, das der Benutzer nennt, wird weiter als `model` gesetzt.
- Glossar kennt „Stufe“.

## Checkliste

- [x] `mode-planning/SKILL.md` und `WORK.md` aktualisiert und lokal gespiegelt. Feste Claude-Rollenmodelle bleiben erhalten.
- [x] Eintrag im Decision-Log nach `skill-evolution.md` angehängt.
- [x] `docs/glossary.md`, README des Plans und `STATE.md` nachgezogen.

## Report-Back

Die Planer prüfen das Schema des jeweils aufgerufenen Werkzeugs. Unterstützte Schemata erhalten `tier`, ältere Schemata behalten die bisherige Modellwahl. Das Schema in der laufenden Station bietet noch die ältere Variante.
