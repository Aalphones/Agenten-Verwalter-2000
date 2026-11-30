# Phase 10 — Master-Ordner: Codex-Kopien entfernen, Planungs-Skill

## Kontext

Diese Phase ändert Dateien **außerhalb** des Repositorys: den Master-Ordner `H:\Meine Ablage\U104_Agents` (Verknüpfung `%USERPROFILE%\.claude\sync`) und `%USERPROFILE%\.codex`. Sie läuft erst, wenn die Phasen 3 und 4 im Release sind (sonst verlieren Codex-Sessions im Verwalter ihre Skills).

Lesen vor jedem Schreiben: `%USERPROFILE%\.claude\knowledge\topics\regeldateien.md` (Regeldateien ändern) und `%USERPROFILE%\.claude\knowledge\topics\skill-evolution.md` (Decision-Log statt Plan-Datei für die eigene Konfiguration), `%USERPROFILE%\.claude\knowledge\topics\windows-details.md` Abschnitt „Batch: Zugangsdaten & Zeilenenden“. Dateien: `setup.cmd` (Schritte 8–10 ab Zeile ~255: Verknüpfungen `~/.codex/sync` und `~/.codex/knowledge`, Kopie `codex\AGENTS.md`, Kopie aller Skills; Variable `CODEX_HOME` Zeilen ~49, ~65, ~88; Zusammenfassung Zeilen ~440–447; Schrittzähler `[n/14]`), `SETUP.md` (Tabelle Zeilen ~145–149), `memory/reference_claude_config_sync.md` (Zeile ~20), `codex/AGENTS.md`, `skills/mode-planning/SKILL.md` (Abschnitt „Im Agenten-Verwalter“), `skills/mode-planning/WORK.md` (Stationen-Tabelle, falls sie ein Modell nennt), `skill-evolution-log.md`.

**Bewusst unverändert:** `MIGRATION.md` (Verlauf), `hooks/guard-vault-scope.sh` (die Muster für `.codex/knowledge` schützen danach einen Pfad, den es nicht mehr gibt — harmlos; eine Sicherheitsdatei wird ohne Nutzen nicht angefasst), `%USERPROFILE%\.codex\auth.json`, `config.toml`, `skills\.system`, Sitzungs- und Protokolldateien.

Fehlerklassen geprüft (`topics/windows.md`): **Verknüpfungen löschen** — `Remove-Item -Recurse` auf eine Junction löscht in PowerShell 5.1 den Inhalt des Ziels; Verknüpfungen nur mit `cmd /c rmdir "<Pfad>"` entfernen und vorher mit `(Get-Item <Pfad>).LinkType` belegen, dass es eine Junction ist. **`.cmd` mit CRLF** speichern (Zeilenenden prüfen).

## Akzeptanzkriterien

- `setup.cmd` enthält keinen Schritt für Codex mehr; Zähler `[n/11]` lückenlos; `CODEX_HOME` entfernt, wenn ohne weiteren Nutzer; Zusammenfassung ohne Codex-Zeilen; Datei mit CRLF.
- Master: Ordner `codex\` gelöscht; `SETUP.md` ohne die drei Codex-Zeilen, Satz zu „Codex runtime state“ entfernt; `memory/reference_claude_config_sync.md` sagt „Codex: Anweisungen und Skills baut der Agenten-Verwalter je Session (ADR 079), keine Kopie“.
- `%USERPROFILE%\.codex`: `AGENTS.md` und `AGENTS.md.bak-*` gelöscht; alle Ordner in `skills\` außer `.system` gelöscht; Junctions `sync` und `knowledge` per `rmdir` entfernt; Ziel-Ordner (`H:\Meine Ablage\U104_Agents`, Wissens-Vault) nachweislich unberührt (Dateianzahl vorher/nachher eines Unterordners im Report-Back).
- `mode-planning/SKILL.md`, Abschnitt „Im Agenten-Verwalter“: Stationen dürfen `operating_mode` und `model` tragen; Regel: `operating_mode` nur setzen, wenn der Benutzer die Betriebsart für die Phase in der Planung genannt hat, sonst weglassen (Station erbt); `model` gilt für die gesetzte Betriebsart. `WORK.md` entsprechend, falls dort Stationen mit Modell stehen. Eintrag im `skill-evolution-log.md` nach `skill-evolution.md`.
- Report-Back nennt: andere Rechner mit Codex-Kopien (z. B. Arbeitslaptop) behalten ihre alten Kopien, bis dort jemand dieselben Löschschritte ausführt.

## Checkliste

- [ ] Regeldateien-Topics lesen (Kontext).
- [ ] `setup.cmd` nach AK; danach `setup.cmd` einmal laufen lassen und die Ausgabe auf `[1/11]`…`[11/11]` ohne Fehler prüfen.
- [ ] Master-Ordner `codex\` löschen, `SETUP.md`, `memory/reference_claude_config_sync.md` nach AK.
- [ ] `%USERPROFILE%\.codex` nach AK (Junctions per `cmd /c rmdir`).
- [ ] `mode-planning` nach AK, Decision-Log-Eintrag.
- [ ] Im Repository: `docs/planning/…/README.md` Overview und Report-Back; nichts sonst.

## Report-Back
