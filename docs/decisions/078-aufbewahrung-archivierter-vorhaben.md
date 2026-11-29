# 078 — Aufbewahrung archivierter Vorhaben

**Status:** angenommen · **Datum:** 2026-11-27

## Kontext

Archivierte Vorhaben bleiben für immer liegen: Archivieren setzt nur eine Markierung, kein Ordner und keine Zeile wird gelöscht. Stand 27.11.2026: 22,4 GB Scratchpads (99 % archiviert), Datenbank 696 MB (93 % archiviert), Laufwerk C mit rund 15 GB frei.

## Optionen

- **(a) Nur eine Frist, nach der das ganze Vorhaben gelöscht wird** — verworfen: Der Platz der Scratchpads würde erst nach Ablauf der Frist frei.
- **(b) Zwei Stufen mit je eigenem Schalter: Ausdünnen beim Archivieren, vollständiges Löschen nach der Frist** — gewählt.
- **(c) Beim Löschen die Artefakte behalten** — verworfen: Nach Ablauf der Frist soll das Vorhaben vollständig verschwinden.

## Entscheidung

Vorgaben des Benutzers:

- Nach Ablauf der Frist wird das archivierte Vorhaben vollständig gelöscht: Scratchpad, Chat, Werkzeug-Ausgaben, Artefakte, Anhänge, Archiv-Eintrag.
- Das Löschen nach Frist ist über einen Schalter an- und abschaltbar; die Frist ist ein Regler von 7 bis 365 Tagen.
- Die Sofort-Stufe (Bau-Ordner und schwere Binärdateien beim Archivieren löschen) hat einen eigenen Schalter, unabhängig von der Frist.
- Mit einem gelöschten Vorhaben werden auch seine Transkripte der Claude-Kommandozeile und seine Temp-Scratchpads gelöscht.

Weitere Festlegungen:

- Beide Schalter stehen im Auslieferungszustand auf aus, die Frist auf 30 Tagen (Einstellungen `archive_trim`, `archive_purge`, `archive_purge_days`). Löschen ist unumkehrbar; niemand soll durch ein Update Daten verlieren.
- Die Frist zählt ab dem Archivieren (`projects.archived_at`). Aktive Vorhaben werden nie angefasst; Wiederherstellen und erneutes Archivieren startet die Frist neu.
- Der Lauf startet 10 Minuten nach App-Start und danach alle 24 Stunden, nie sofort beim Umlegen des Schalters. Wer den Regler versehentlich zu niedrig stellt, hat Zeit zum Korrigieren; die Oberfläche zeigt vorher, wie viele Vorhaben der nächste Lauf trifft.
- Die Sofort-Stufe holt den Altbestand nach: Der tägliche Lauf dünnt jedes archivierte Vorhaben aus, das noch nicht ausgedünnt ist (Spalte `projects.trimmed_at`, Migration 24; Wiederherstellen leert sie).
- Dateien zuerst, Datenbank danach. Lässt sich der Workspace-Ordner nicht löschen (Datei gesperrt), bleiben die Zeilen stehen und der nächste Lauf versucht es erneut. Umgekehrt bliebe ein Ordner zurück, den niemand mehr findet.
- Ein Workspace, der noch einen alten App-Worktree mit offenen Änderungen enthält (Unterordner ohne führenden Punkt mit `.git` darin), wird übersprungen: Dort läge nicht gesicherter Code. Gemessen 27.11.2026: 0 solche Ordner.
- Die Datenbankdatei wird beim App-Start verdichtet (`VACUUM`), wenn der Schalter „Löschen nach Frist“ an ist und mindestens 20 % der Datei und mindestens 50 MB frei sind. Nie zu verdichten ist verworfen: Die Datei bliebe für immer so groß wie ihr Höchststand.
- Zusätzlich übersprungen wird ein Vorhaben, dessen Workspace nicht selbst ein gewöhnlicher Ordner direkt in `<Datenordner>\workspaces` ist oder den auch ein anderes Vorhaben nennt. Gemessen 29.11.2026 an einer Kopie: kein geteilter Workspace.
- Wer die letzte Session eines Vorhabens von Hand löscht, löscht damit auch dessen Dateien — mit denselben Prüfungen und unabhängig von beiden Schaltern. Ohne die Zeilen fände sie niemand mehr. Wird eine andere Session gelöscht, bleiben ihre Dateien liegen.
- Kein Papierkorb, kein Rückgängig. Die Frist ist die Sicherung.
- Der Feature-Name ist in allen Schichten `retention`.

## Konsequenzen

- Gelöschtes ist unwiederbringlich weg.
- Die Archiv-Suche findet gelöschte Vorhaben nicht mehr.
- `VACUUM` verzögert den betroffenen App-Start um rund 10 s (gemessen an einer Kopie mit 696 MB: 10,5 s).
