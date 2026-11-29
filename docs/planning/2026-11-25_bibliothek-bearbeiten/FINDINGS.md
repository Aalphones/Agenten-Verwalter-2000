# Findings

Format: `- [ ] → Phase N: <Erkenntnis>` — offene Punkte für eine spätere Phase; abgehakt, wenn erledigt.

- [ ] → Phase 2: `edit::path_allowed(root, layout, rel)` ist `pub` und prüft keine Endung (Bearbeitbarkeit ist `edit::is_editable`). Sie lehnt auch `\` und Punkt oder Leerzeichen am Namensende ab und prüft Verknüpfungen auch für fehlende Pfade.
- [ ] → Phase 4: Laut Mapping meldet ein Skill, in dem eine **andere** Datei lokal neuer ist, `Pending` „In ~\.claude liegt eine neuere Fassung.“, obwohl die gespeicherte Datei kopiert wurde. Die Meta-Zeile darf das nicht als „diese Datei fehlt“ lesen.
- [ ] → Phase 4: `Changed.modifiedMs` ist `0`, wenn die Datei fehlt (kein Datum anzeigen). Gemischte Zeilenenden speichert der Kern als CRLF. Zahlenfelder sind in TS `number`.
- [ ] → Phase 5: `expectedHash: null` ergibt auch mit `force` `Exists`. `Restored` kann den Ordner wieder zur Bibliothek machen; `vault_delete_file` spiegelt nicht, sondern meldet nur `mirrorCopy`.
