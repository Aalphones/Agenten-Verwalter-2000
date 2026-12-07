# Phase 10 — Regeln umstellen: Nutzer-Ebene und facepass

## Kontext

- **Zuerst** `~/.claude/knowledge/topics/regeldateien.md` (Pflicht vor jeder Regeldatei) und `knowledge/topics/skill-evolution.md` (eigene Anweisungen: Decision-Log statt Plan)
- README dieses Plans → „Rückfluss-Tabelle“, Werkzeugsatz `design_`, Prüfregeln (Bibliotheks-README → „Prüfregeln“)
- Nutzer-Ebene (Master `G:\Meine Ablage\U104_Agents\`, lokal über `~/.claude/sync/`): `skills/mode-design/SKILL.md`, `skills/mode-design/references/entwurf.md`, `skills/mode-design/references/design-dos-donts.md`, `agents/` (Muster `agents/sichtpruefer.md`), `knowledge/topics/unteragenten.md`
- facepass (`C:\Users\smick\develop\easyfitness\facepass`): `.claude/skills/project-design/SKILL.md`, `docs/_design/README.md`, `docs/_design/pruefen.md`, `docs/_design/grundsaetze.md`, `docs/_design/kiosk/beispiel-startscreen.html`, `docs/_design/kiosk/kiosk.css`, `.claude/skills/project-committing/` (Commit-Ablauf)

## Auftrag

**Nutzer-Ebene**

1. `mode-design/SKILL.md` neuer Ablauf: (1) `design_sync nur_vergleich` bei Projekten mit Kopie; (2) Pflichtlektüre nur Do/Don't (gekürzt) + Projekt-README; (3) Muster per `vault_search` „Muster“ wählen, `design_create`; (4) Bauteile einzeln per `vault_search` + `vault_get line`, nie Galerie oder `kit/*.css` ganz; (5) nach der ersten Fassung nur gezielte Edits; (6) `design_check` bis ohne Befund, dann `design_check bilder=true` und Unteragent `entwurfspruefer` mit Bildpfaden, Aufgabe und Urteilsregeln; (7) Rückfluss: genau eine Zeile „Rückmeldungen und neue Bauteile → Abschnitt ‚Rückfluss‘ in `_vault/design/README.md`“ — keine eigene Tabelle. Ohne Verwalter: Terminal-Wege (`pruefe.py`, Ordner kopieren).
1a. `_vault/design/README.md`: Abschnitt „Rückfluss“ mit der Tabelle aus dem README-Kontrakt dieses Plans und dem Ablauf eines Vorschlags (Operationen, Vorschau-Pfad, was Sascha sieht). Umsetzungs-Skills (`mode-implementing`, facepass `project-implementing`) bleiben unverändert — die Auslöser kommen über die Server-Anweisungen.
2. `design-dos-donts.md`: jede Zeile, die eine Prüfregel abdeckt, durch eine Sammelzeile „geprüft von design_check: Regeln 1–17“ ersetzen.
3. `entwurf.md`: Selbstprüfung auf `design_check` umstellen, Headless-Edge-Abschnitt durch Terminal-Weg `pruefe.py` ersetzen.
4. `agents/entwurfspruefer.md` (sonnet, nur Read): urteilt über Bildschirmfotos gegen übergebene Urteilsregeln (Aufgabe zuerst, Dekoration aus, zweite Seite, unbequeme Zustände, Austausch, Heuristik); Verdikt plus höchstens zehn Zeilen. `setup.cmd` bzw. Kopie nach `~/.claude/agents/`. Zeile in `unteragenten.md`.
5. Eintrag im Decision-Log nach `skill-evolution.md`.

**facepass** (Commit ohne Ticket-Nummer, Saschas Entscheidung 07.12.; Ablauf sonst nach `project-committing`)

6. `design_sync ziel=facepass/docs/_design` — hebt `baukasten/` auf die aktuelle Bibliotheksversion und legt `muster/` an.
7. `docs/_design/muster/kiosk-ablauf/kiosk-ablauf.html`: 540 × 864, Start → Erkennen → Willkommen → Absage mit Selbsthilfe über `ui.dummy.schritte`, Vorbild `kiosk/beispiel-startscreen.html` und `kiosk.css`; höchstens 60 Zeilen eigenes CSS, 150 Zeilen eigenes Skript. Fehlt der Mechanik etwas, als `design_propose` art `bauteil` für `kit/dummy.js` vorschlagen statt lokal nachbauen.
8. `docs/_design/pruefregeln.json` (Verwaltung: Breiten 390/860/1366/1440, hell und dunkel) und `docs/_design/kiosk/pruefregeln.json` (540 × 864, nur dunkel, Ausnahme Regel 5 für die Glas-Karte).
9. `project-design/SKILL.md`: Ablauf wie Punkt 1 mit facepass-Pfaden; Pflichtlektüre README, `regeln.md` der Oberfläche, `grundsaetze.md`; Rückfluss als eine Verweiszeile auf die Bibliothek plus die vorhandene Tabelle der facepass-Zielorte (nur Projektbezogenes). `README.md`: Aufbau (Projektkopie, `muster/`), „Neuen Entwurf anlegen“ über `design_create`, Zielorte-Tabelle nur für Projektbezogenes, Hinweis für Kolleginnen und Kollegen ohne Bibliothek (Änderungen an `baukasten/` werden beim nächsten Abgleich gemeldet). `pruefen.md`: Selbstprüfung über `design_check` bzw. `pruefe.py`. `grundsaetze.md`: von Prüfregeln abgedeckte Zeilen durch die Sammelzeile ersetzen.

## AK

- Pflichtlektüre von `mode-design` und von `project-design` je höchstens 20 KB (`wc -c` der dort genannten Dateien, Ergebnis im Report-Back).
- Kein Skill verweist mehr auf das Lesen einer Galerie oder von `kit.css`/`kit/*.css`.
- Die Rückfluss-Tabelle steht genau einmal (Grep über Nutzer-Ebene, facepass und Bibliothek nach ihrer ersten Zeile: ein Treffer, in `_vault/design/README.md`).
- `design_sync nur_vergleich` auf facepass meldet „keine Abweichung“; `design_check` auf beide facepass-Beispiele und das Kiosk-Muster ohne Befund.
- facepass-Commit ohne Ticket-Nummer auf dem Default-Branch, Decision-Log-Eintrag vorhanden.

## Report-Back
