---
name: plan
description: Einen Plan in Phasen erstellen
disable-model-invocation: true
---

# Einen Plan erstellen

Regeln des Projekts (`AGENTS.md`, `CLAUDE.md`) gehen allem vor, was hier steht. Bis zur Freigabe wird außer dem Plan nichts geändert.

## Verstehen

- Erst den Code und die Doku lesen, dann fragen. Was sich dort nachsehen lässt, wird nicht gefragt.
- Nur Entscheidungen fragen, die das Ergebnis ändern, mit der empfohlenen Antwort zuerst. Alles andere selbst festlegen und im Plan als eigene Festlegung kennzeichnen.

## Aufschreiben

Ablage: `docs/planning/JJJJ-MM-TT_<slug>.md`. Ab drei Phasen ein Ordner `docs/planning/JJJJ-MM-TT_<slug>/` mit `README.md` und je Phase einer Datei `phase-N-<thema>.md`.

Der Plan enthält:

- Ziel in wenigen Sätzen.
- Phasentabelle: Nummer, Inhalt, Stufe (`mechanisch`, `standard`, `heikel`), Status.
- Entscheidungen, getrennt nach denen des Benutzers und den eigenen.
- Finale Akzeptanzkriterien, jedes mit Ja oder Nein prüfbar.
- Je Phase: zu lesende und zu ändernde Dateien, Akzeptanzkriterien, Checkliste.
- Schnittstellen, die mehrere Phasen betreffen (Typen, Schemas, Namen).
- Risiken und Wackelstellen.
- Leere Abschnitte am Ende: Zusammenfassung, geänderte Dateien, Commits, Abweichungen, offene Punkte.

Jede Phase muss in einer frischen Session ohne Rückfrage umsetzbar sein: sie nennt alles, was man dafür wissen muss, und verlässt sich auf nichts, das nur im Gespräch steht.

## Freigabe und Übergabe

1. Plan vorlegen: was gebaut wird, welche Phasen, welche Risiken. Freigabe abwarten; Änderungswünsche einarbeiten.
2. Nach der Freigabe den Plan committen nach `../commit/SKILL.md`: die Datei relativ zum Ordner dieses Skills lesen und befolgen. Gibt es sie nicht, gibt es einen eigenen Skill oder Befehl `commit`; dann gilt der.
3. Gibt es das Werkzeug `implementation_create` (ist das Schema noch nicht geladen, zuerst laden), die Umsetzung anlegen:
   - `source`: Pfad des Plans.
   - Je Phase des Plans eine Phase mit einer Station `Umsetzung`, `skill: "implement"` und einem `brief`, der sagt, was zu tun ist.
   - Kennt das Schema `tier`, je Station die Stufe der Phase setzen.
   - Eine Station `Review` mit `skill: "review"` nur, wenn der Benutzer sie wünscht.
   - Was der Benutzer selbst erledigen muss, als eigene Station mit `by: "you"`.
4. Ohne das Werkzeug sagen, wie es weitergeht: neue Session, `/implement`.

Nicht selbst mit der Umsetzung beginnen, außer der Benutzer verlangt es.
