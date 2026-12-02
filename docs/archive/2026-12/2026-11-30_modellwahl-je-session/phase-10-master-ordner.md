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

- [x] Regeldateien-Topics lesen (Kontext).
- [x] `setup.cmd` nach AK; danach `setup.cmd` einmal laufen lassen und die Ausgabe auf `[1/11]`…`[11/11]` ohne Fehler prüfen.
- [x] Master-Ordner `codex\` löschen, `SETUP.md`, `memory/reference_claude_config_sync.md` nach AK.
- [x] `%USERPROFILE%\.codex` nach AK (Junctions per `cmd /c rmdir`).
- [x] `mode-planning` nach AK, Decision-Log-Eintrag.
- [x] Im Repository: `docs/planning/…/README.md` Overview und Report-Back; nichts sonst (dazu `FINDINGS.md`, `STATE.md` und die Archivierung des Plans, weil Phase 10 die letzte ist).

## Report-Back

Status: complete am 02.12.2026. Alle Änderungen liegen außerhalb des Repositorys; im Repository nur diese Dokumente.

**Master-Ordner (`H:\Meine Ablage\U104_Agents`)**

- `setup.cmd`: keine Codex-Schritte mehr (Schritte 8 bis 10 samt `CODEX_HOME` gelöscht), die Continue-Schritte sind jetzt 8 bis 11, alle Zähler `[n/11]`, Zusammenfassung ohne Codex-Zeilen. 428 Zeilen mit CRLF, keine mit LF. Ein Testlauf lief mit Exit-Code 0 und `[1/11]` bis `[11/11]`.
- `codex\` gelöscht (enthielt nur `AGENTS.md`). `SETUP.md`: der Abschnitt „Codex adapter“ ist durch einen Hinweis „Codex“ ersetzt, Continue-Nummern angepasst. `memory/reference_claude_config_sync.md` trägt den Satz aus dem AK (Codex: Anweisungen und Skills baut der Agenten-Verwalter je Session, ADR 079, keine Kopie) und einen Historie-Eintrag.
- `skills/mode-planning/SKILL.md` (Abschnitt „Im Agenten-Verwalter“) und `WORK.md`: `operating_mode` und `model` je Station; `operating_mode` nur, wenn der Benutzer die Betriebsart für die Phase in der Planung genannt hat, sonst weglassen (Station erbt); `model` gilt für die gesetzte Betriebsart. Die Regel gilt nur, wenn das Schema von `implementation_create` das Feld kennt, weil die installierte App (v0.79.0) es noch nicht hat. Eintrag im `skill-evolution-log.md` (Ziel Wartbarkeit).

**`%USERPROFILE%\.codex`**

- Gelöscht: `AGENTS.md`, `AGENTS.md.bak-20260908-160646`, 27 Ordner in `skills\` (alles außer `.system`), die 12 Junctions unter `knowledge\` und danach der leere Ordner `knowledge`, die Junction `sync`. Junctions nur per `cmd /c rmdir`, vorher je `LinkType = Junction` belegt; in den Skill-Ordnern lag kein Reparse-Punkt.
- Ziele unberührt (Dateianzahl vorher/nachher): Wissens-Vault `topics` 19/19, alle zwölf Bereiche gleich (`systeme` 12, `organisationen` 6, `denkmodelle` 10, `fachbegriffe` 2, `frameworks` 19, `ki-modelle` 6, `protokolle` 2, `sprachen` 4, `werkzeuge` 17, `referenz` 12, `projekte` 8); Master gesamt 6135/6135, davon `skills` 321/321; `skills\.system` 49/49. `auth.json`, `config.toml`, Sitzungen und Datenbanken von Codex liegen weiter da.

**Abweichungen vom Plan**

- `~/.codex/knowledge` war keine Junction, sondern ein echter Ordner mit zwölf Junctions (eine je Vault-Bereich); `~/.codex/sync` zeigte auf einen nicht mehr vorhandenen Ordner (`H:\Meine Ablage\U104_Prompts\Claude`). Beides wurde so entfernt, die Ziele sind nicht betroffen.
- Zwei Skill-Ordner in `~/.codex/skills` (`illustrious-prompt-builder`, `jira-manager-bridge`) lagen nicht im Master; sie sind per SHA256 identisch mit den Kopien unter `~/.claude/skills`, das Löschen verliert nichts.
- Die Vorbedingung „Phasen 3 und 4 im Release“ war nicht erfüllt (installiert ist v0.79.0 ohne diese Phasen). Der Benutzer hat „Jetzt löschen“ gewählt.
- Der Testlauf von `setup.cmd` hat die Hooks in `%USERPROFILE%\.claude\settings.json` neu gemerged (Sicherung `settings.json.bak` neben der Datei).
- Der Master hat ein Auto-Commit; die Änderungen stehen dort als `config: …`-Commits.

**Offen / Risiko**

- 🟡 Bis zum Release mit den Phasen 3 und 4 läuft Codex in der installierten App v0.79.0 ohne Anweisungen und Skills (die App liest die gelöschten Kopien). Die Löschung war eine bewusste Entscheidung des Benutzers.
- 🟡 Andere Rechner (z. B. Arbeitslaptop) behalten ihre alten Codex-Kopien, bis dort jemand dieselben Löschschritte ausführt; `setup.cmd` räumt sie nicht auf.
- 🟡 `hooks/guard-vault-scope.sh` bleibt bewusst unverändert; die Muster für `.codex/knowledge` schützen jetzt einen Pfad, den es nicht mehr gibt.
