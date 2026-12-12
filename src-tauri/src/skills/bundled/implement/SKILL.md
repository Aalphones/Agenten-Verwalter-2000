---
name: implement
description: Eine Phase eines Plans umsetzen
disable-model-invocation: true
---

# Eine Phase umsetzen

Regeln des Projekts (`AGENTS.md`, `CLAUDE.md`) gehen allem vor, was hier steht.

## Auftrag finden

- Beginnt die Nachricht mit `Station:`, stehen Phase, Quelle des Plans und Auftrag darin. Nicht nachfragen, was dort steht.
- Sonst den offenen Plan unter `docs/planning/` nehmen. Liegen dort mehrere, den Benutzer fragen, welcher gemeint ist; ist keiner da, das sagen und aufhören.
- Welche Phase dran ist, sagt die Nachricht, sonst die erste offene Phase des Plans.

## Lesen

- Nur den Plan und die eigene Phase lesen: bei einem Plan-Ordner `README.md` und die Datei dieser Phase, dazu die Dateien, die die Phase nennt. Andere Phasen-Dateien nicht.
- Vor dem ersten Schreiben `git status` ansehen. Änderungen, die nicht aus dieser Session stammen, bleiben unangetastet; stehen sie der Arbeit im Weg, fragen.

## Umsetzen

- Genau diese Phase, nicht die nächste und nichts nebenbei. Fällt etwas auf, das nicht dazugehört, melden statt mitbauen.
- Widerspricht der Code dem Plan so, dass sich das Ergebnis ändert, fragen statt raten.
- Jedes Akzeptanzkriterium der Phase am Code belegen.
- Die Prüfbefehle des Projekts laufen lassen und Fehler beheben. Nie abschwächen, um grün zu werden: keinen Test löschen oder überspringen, keine Prüfregel abschalten, keine Schwelle senken.

## Abschließen

1. Phase im Plan abhaken: erledigte Punkte und Status. Abweichungen vom Plan und Hinweise für spätere Phasen dort festhalten.
2. Letzte Phase: zusätzlich die finalen Akzeptanzkriterien am Code prüfen, die Abschnitte am Ende des Plans kurz füllen und den Plan nach `docs/archive/JJJJ-MM/` verschieben (`git mv`).
3. Committen nach `../commit/SKILL.md`: die Datei relativ zum Ordner dieses Skills lesen und befolgen. Gibt es sie nicht, gibt es einen eigenen Skill oder Befehl `commit`; dann gilt der.
4. Kurz berichten: was geändert ist, was geprüft wurde und was nicht, die unsicherste Stelle.

## Station

- Zum Schluss `implementation_complete_station` aufrufen (ist das Schema noch nicht geladen, zuerst laden), mit `result` als einer Zeile von höchstens 200 Zeichen. Verlangt die erste Nachricht Erklärungen für den Review-Bericht, sie als `notes` im selben Aufruf mitgeben (je Eintrag `headline`, `text`, `at`), sonst `notes` weglassen.
- Nennt die erste Nachricht Abschluss-Skripte, den vollen Stationskommentar als `bericht` mitgeben und deren Schritte nicht selbst ausführen.
- Bei offener Frage, roten Prüfbefehlen oder unerfüllten Kriterien nicht melden, sondern fragen. Die Umsetzung wartet dann auf den Benutzer.
