---
name: commit
description: Offene Änderungen prüfen und committen
disable-model-invocation: true
---

# Committen

Regeln des Projekts (`AGENTS.md`, `CLAUDE.md`, Commit-Konventionen in der Doku) gehen allem vor, was hier steht.

## Ansehen

- `git status` und den Diff ansehen, auch neue Dateien. `git log` zeigt den Stil der letzten Commits.
- Eigene Änderungen sind die aus dieser Session. Fremde Änderungen bleiben liegen: nicht stagen, nicht zurücksetzen, nicht stashen. Ist bei einer Datei unklar, wem sie gehört, oder mischt sie Eigenes mit Fremdem, fragen. Ist schon Fremdes gestagt, fragen.

## Committen

- Eigene Dateien einzeln beim Namen stagen, nie `git add -A`, `git add .` oder `git commit -a`.
- Ein Commit ist eine logische Änderung; Doku, die zur Code-Änderung gehört, kommt mit hinein.
- Nachricht im Stil der letzten Commits, sonst Conventional Commits (`<typ>(<bereich>): <Betreff>`). Sie sagt, warum die Änderung nötig ist.
- Keine Zugangsdaten committen: Dateien wie `.env`, Schlüssel oder Token nicht stagen, sondern den Benutzer darauf hinweisen. Keine Werte davon in Nachricht oder Antwort.
- Auf dem aktuellen Branch committen.
- Lehnt ein Hook den Commit ab, die Ursache beheben; den Hook nicht umgehen (`--no-verify`).

## Nur auf Anweisung

Folgendes nur, wenn der Benutzer oder die Regeln des Projekts es anordnen:

- Push, Merge
- Force-Push
- `--amend` auf bereits Gepushtes
- `reset --hard`

## Bericht

Kurz nennen: Commit mit Betreff, ob gepusht wurde und was bewusst liegen blieb.
