# ADR 102 — Fertigmeldung vormerken, Notizen anpassen statt ablehnen

**Status:** angenommen · **Datum:** 2026-12-23 · ersetzt in [ADR 094](094-gate-im-hintergrund.md) die Ablehnung bei laufendem Gate und in [ADR 092](092-notizen-in-fertigmeldung.md) die Ablehnung wegen eines Formfehlers in einer Notiz

## Kontext

In einer Woche wurden 164 von 389 Fertigmeldungen abgewiesen: 100-mal, weil die Gate-Schritte noch liefen, 41-mal wegen eines Formfehlers in einer Notiz. Jede Abweisung kostet den Agenten eine weitere Runde bei vollem Kontext. Der Aufruf selbst kann nicht länger als rund 40 s warten, weil Claude Code ihn nach 60 s abbricht (ADR 094).

## Optionen

- **(a) Weiter abweisen, „in einer Minute erneut melden“** — verworfen: das ist der Preis von oben.
- **(b) Länger im Aufruf warten** — verworfen: der Client bricht ab, der Agent erfährt das Ergebnis nicht.
- **(c) Vormerken und am Ende des Gates abschließen** — gewählt.

## Entscheidung

**Vormerken.** Läuft das Gate nach der Wartezeit noch, speichert der Verwalter die geprüfte Meldung in `pending_station_completions` und antwortet mit „Vorgemerkt …“. Der Gate-Thread wertet das Ende selbst aus:

- **Grün:** Die Station wird über denselben Weg abgeschlossen wie bei einem direkten Aufruf (`completion::finish_station`). Die Vormerkung wird in derselben Transaktion gelöscht, die die Station fertig meldet. Der Agent hat seine Antwort schon beendet; das Ergebnis samt Ausgabe der Abschluss-Schritte steht als Zeile im Chat, ohne ihn zu wecken.
- **Rot oder ohne Ergebnis:** Die Vormerkung wird gelöscht, die Station bleibt offen, die Session bekommt die Ausgabe als Nachricht. Nimmt sie keine an (abgebrochen, im Fehler), steht das im Diagnose-Protokoll.

**Ein Überholen ist ausgeschlossen:** Der letzte Blick auf den Lauf, das Speichern der Vormerkung und das Kennzeichen `parked` stehen unter einer einzigen Sperre (`HookRuns::collect_or_park`), und der Thread legt sein Ende unter derselben Sperre ab. Entweder sieht die Meldung das fertige Ergebnis, oder der Thread sieht die Vormerkung. Die Nachricht an die Session geht erst hinaus, wenn der Lauf ausgetragen ist; eine sofortige neue Meldung startet deshalb ein neues Gate.

**Neustart:** Beim Start der App läuft das Gate für jede Vormerkung neu. Ist die Station nicht mehr offen, verfällt sie; ist das Vorhaben archiviert, bleibt sie liegen, weil ohne geladene Session kein Schritt liefe und die Station ungeprüft als grün gälte.

**Anzeige:** Eine vorgemerkte Station, deren Agent fertig geantwortet hat, steht auf „wartet auf Skript“ statt „wartet auf dich“; `implementation_get` nennt „Fertigmeldung vorgemerkt, Gate läuft“.

**Notizen.** In `notes` lehnen nur noch ein leerer oder zu langer Text, ein nicht lesbarer Eintrag und zu viele Einträge ab. Sonst wird angepasst, und die Antwort nennt jede Anpassung: Die Schlagzeile kommt aus dem ersten Satz des Textes; ein Ort, der sich nicht zuordnen lässt, steht am Ende des Textes; ein unbekanntes `resolves` entfällt; eine unbekannte Art wird `why`; ein Befund ohne gültige Schwere wird ohne Schwere gespeichert. `report_note` bleibt streng.

**Zählen.** `station_completion_calls` hält jeden Aufruf mit Ausgang und Grund fest, dazu jedes Ende einer Vormerkung.

## Konsequenzen

- Der Hintergrund-Thread schließt jetzt Stationen ab; die Zusage aus ADR 094, dass er nie speichert, gilt nur noch ohne Vormerkung.
- Nach einem Neustart kann ein grünes Gate eine Station abschließen und damit die nächste starten (Countdown und Speicherbremse gelten).
- Die Nachricht bei rotem Gate startet einen ruhenden Agenten auch über der Schwelle der Speicherbremse: sie setzt eine laufende Station fort.
- Hat die Session eine offene Rückfrage, beantwortet die Nachricht diese; so wirkt jede Nachricht an eine wartende Session.
- Eine vorgemerkte Station belegt einen Platz der Obergrenze laufender Stationen, und ihre Umsetzung lässt sich bis zum Ende des Gates nicht abbrechen.
- 🟡 Ein Befund ohne Schwere erscheint im Bericht ohne Schild. Der Agent liest das in der Antwort, muss es aber nicht nachtragen.
