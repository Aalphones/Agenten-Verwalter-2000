# 092 — Notizen direkt in der Fertigmeldung einer Station

**Status:** angenommen · Formfehler in `notes` werden seit [ADR 102](102-fertigmeldung-vormerken.md) angepasst statt abgelehnt; für `report_note` gilt diese Entscheidung unverändert.

**Kontext:** Die Retro des Vorhabens „Token-Einsparung bei Design-Sessions“ zählte 3 bis 7 Aufrufe `report_note` je Station vor der Fertigmeldung; 22 von 49 scheiterten (Schema nicht geladen, falsches Format in `at`, Datei in keinem Repository der Session, Zeile hinter dem Dateiende), 4 Fertigmeldungen gingen mit „nichts im Review-Bericht erklärt“ zurück.

**Optionen:** Notizen in der Fertigmeldung · nur die Fehlersätze verbessern · `report_note` ersetzen.

**Entscheidung:** `implementation_complete_station` nimmt optional `notes` an (1 bis 10 Einträge, je dieselben Felder und Grenzen wie `report_note`). Ein ungültiger Eintrag lässt den ganzen Aufruf scheitern (`notes[<i>]: <Satz>`), dann ist nichts gespeichert und die Station nicht fertig. Gespeichert wird nach dem Gate und vor der Ordnung am Phasenende. `report_note` bleibt für Notizen unterwegs. Der Ort ist nachsichtig, für `notes` und `report_note`: liegt die Datei in keinem Repository, ist nicht lesbar oder beginnt hinter dem Dateiende, wird die Notiz ohne Code-Ort gespeichert und ihr Text beginnt mit `<at> — `; ein zu weites Bereichsende wird gekürzt; ohne `at` und ohne bestimmbaren letzten Edit entsteht eine Notiz ohne Ort. Formatfehler in `at` und „Stelle nicht eindeutig“ bleiben Fehler.

**Konsequenzen:** Bei fremden Dateien steht der Ort nur im Text, es gibt keinen Code-Block und kein Sprungziel; das ersetzt die Ablehnung aus ADR 088. Mit `notes` entfällt die Abweisung der ersten Fertigmeldung ohne Erklärung. Ist der Review-Bericht ausgeschaltet, meldet der Aufruf die Station fertig und verwirft `notes` mit einem Satz in der Antwort. Scheitert das Speichern nach der Fertigmeldung (Datenbankfehler), bleibt die Station fertig und die Antwort nennt den Fehler. 🟡 Ob Agenten `notes` ohne erneutes Laden des verzögert geladenen Schemas nutzen, zeigt erst der Betrieb.
