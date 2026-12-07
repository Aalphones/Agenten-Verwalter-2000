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

6. **GymID-Ebene herauslösen, dann abgleichen.** `docs/_design/baukasten/` ist heute eine selbst gepflegte GymID-Fassung von 1.2.0 (Kopfzeile „GymID-Fassung … hier pflegen“, Zusätze aus dem Commit „UI-Baukasten 1.2.0 in der GymID-Fassung“: Einstellungszeile, Kartenraster, Karten-Warnung, Seitenblatt, Entwurfsleiste, Bereichsfarben). Vorher `docs/_design/` als Zip ins Scratchpad und von `verwaltung/beispiel-einstellungen.html`, `verwaltung/galerie.html`, `kiosk/beispiel-startscreen.html`, `kiosk/galerie.html` Bilder (`bilder.py`, 390 und 1366 bzw. 540, hell und dunkel). Dann je Bauteil der GymID-Fassung (Kopfzeilen `/* --- Name` in `kit.css`, Helfer in `kit.js`, Tokens in `tokens.css`) gegen die aktuelle Bibliothek entscheiden und in einer Tabelle im Report-Back festhalten: (a) gleichwertig in der Bibliothek vorhanden → entfällt; (b) allgemein brauchbar, fehlt → `design_propose` art `bauteil`, bis zur Übernahme in `gymid/`; (c) nur GymID → `docs/_design/gymid/gymid.css` (+ `gymid.js`, nur wenn nötig), Abschnitt in `gymid/bauteile.md` nach dem Katalog-Muster der Bibliothek, Beispiel auf `gymid/galerie.html`. Danach `design_sync ziel=facepass/docs/_design` (hebt `baukasten/` auf die Bibliotheksversion, legt `muster/` an) und in jede Seite unter `docs/_design/` nach `kit.css` den Link auf `../gymid/gymid.css` setzen. `kiosk/bauteile.md` und `verwaltung/bauteile.md` bleiben die Bauteile ihrer Oberfläche.
7. `docs/_design/muster/kiosk-ablauf/kiosk-ablauf.html`: 540 × 864, Start → Erkennen → Willkommen → Absage mit Selbsthilfe über `ui.dummy.schritte`, Vorbild `kiosk/beispiel-startscreen.html` und `kiosk.css`; höchstens 60 Zeilen eigenes CSS, 150 Zeilen eigenes Skript. Fehlt der Mechanik etwas, als `design_propose` art `bauteil` für `kit/dummy.js` vorschlagen statt lokal nachbauen.
8. `docs/_design/pruefregeln.json` (Verwaltung: Breiten 390/860/1366/1440, hell und dunkel) und `docs/_design/kiosk/pruefregeln.json` (540 × 864, nur dunkel, Ausnahme Regel 5 für die Glas-Karte).
9. `project-design/SKILL.md`: Ablauf wie Punkt 1 mit facepass-Pfaden und `design_create … projekt=docs/_design/gymid`; Bauteile in dieser Reihenfolge suchen: `bauteile.md` der Oberfläche (`kiosk/` bzw. `verwaltung/`), `gymid/bauteile.md` (je Grep auf `^## `, dann nur den Abschnitt lesen), erst dann die Bibliothek per `vault_search`; ein fehlendes Bauteil, das nur GymID braucht, kommt nach `gymid/` (normaler Commit, kein Vorschlag); Pflichtlektüre README, `regeln.md` der Oberfläche, `grundsaetze.md`; Rückfluss als eine Verweiszeile auf die Bibliothek plus die vorhandene Tabelle der facepass-Zielorte (nur Projektbezogenes). `README.md`: Aufbau (Projektkopie, `muster/`), „Neuen Entwurf anlegen“ über `design_create`, Zielorte-Tabelle nur für Projektbezogenes, Hinweis für Kolleginnen und Kollegen ohne Bibliothek (Änderungen an `baukasten/` werden beim nächsten Abgleich gemeldet). `pruefen.md`: Selbstprüfung über `design_check` bzw. `pruefe.py`. `grundsaetze.md`: von Prüfregeln abgedeckte Zeilen durch die Sammelzeile ersetzen.

## AK

- Pflichtlektüre von `mode-design` und von `project-design` je höchstens 20 KB (`wc -c` der dort genannten Dateien, Ergebnis im Report-Back).
- Kein Skill verweist mehr auf das Lesen einer Galerie oder von `kit.css`/`kit/*.css`.
- Die Rückfluss-Tabelle steht genau einmal (Grep über Nutzer-Ebene, facepass und Bibliothek nach ihrer ersten Zeile: ein Treffer, in `_vault/design/README.md`).
- Jeder Zusatz der GymID-Fassung steht in der Tabelle im Report-Back mit (a), (b) oder (c); die vier facepass-Seiten sehen in den Bildern nach dem Abgleich aus wie davor (Abweichungen im Report-Back benannt und von Sascha abgenommen).
- `docs/_design/baukasten/` trägt keine Zeile „GymID-Fassung“ mehr; `design_sync nur_vergleich` auf facepass meldet „keine Abweichung“; `design_check` auf beide facepass-Beispiele und das Kiosk-Muster ohne Befund.
- facepass-Commit ohne Ticket-Nummer auf dem Default-Branch, Decision-Log-Eintrag vorhanden.

## Report-Back

- Umgesetzt (Nutzer-Ebene): `mode-design` auf den neuen Ablauf (7 Schritte), Do/Don't geteilt in Kern (6345 B) und Themen, `entwurf.md` auf `design_check`/`pruefe.py`, Agent `entwurfspruefer` (sonnet, nur Read), Zeile in `unteragenten.md`, „Rückfluss“ einmal in `_vault/design/README.md`, Decision-Log-Eintrag.
- Umgesetzt (facepass, Commit e068eb2 auf master, ohne Ticket-Nummer): Baukasten auf Bibliothek 1.9.0 (`design_sync nur_vergleich`: „keine Abweichung“), Ebene `gymid/`, Kiosk-Muster `muster/kiosk-ablauf/`, zwei `pruefregeln.json`, `project-design`, README, `pruefen.md`, `grundsaetze.md` (Kern, 26 Zeilen) plus `grundsaetze-themen.md`.
- Pflichtlektüre: `mode-design` 5941 + 6345 + 5249 = 17 535 B; `project-design` 7219 + 4927 (`grundsaetze.md`) + 7434 (`kiosk/regeln.md`, größere der beiden `regeln.md`) = 19 580 B.
- Zusätze der GymID-Fassung: Einstellungszeile, Kartenraster, Karten-Warnung, Seitenblatt, Entwurfsleiste → (a) in Bibliothek 1.9.0 vorhanden; Bereichsfarben → (c) nur GymID, jetzt `gymid/gymid.css`; (b) keiner, daher kein `design_propose`.
- Prüfung: `pruefe.py` (Chrome) auf beide Beispiele und das Kiosk-Muster: 0 Befunde. Ausnahmen in `kiosk/pruefregeln.json` (Regel 4 und 12 für Lichtpunkte, Wellen, Glühen) mit Begründung; Verwaltung ohne Ausnahmen, Grenze 400 Zeilen CSS.
- Abweichung in den Bildern: Kiosk-Beispiele und `verwaltung/galerie.html` gleich; `beispiel-einstellungen.html` zeigt die Sprungleiste mit Trennlinie und mehr Abstand (Bibliotheks-Fassung) und hat zwei Zeilen eigenes CSS für die einzeilige Geräteliste — Saschas Abnahme steht aus.
- Offen: `design_*`-Werkzeuge waren in dieser Session nicht angeboten; Abgleich per Nachbau von `copy.rs` (`dsync.py`), Prüfung per `pruefe.py`. `design_check` selbst lief nicht. Kiosk-Muster nicht in der Prüf-Ansicht des Verwalters angesehen.
