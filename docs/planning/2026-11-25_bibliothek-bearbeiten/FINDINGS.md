# Findings

Format: `- [ ] → Phase N: <Erkenntnis>` — offene Punkte für eine spätere Phase; abgehakt, wenn erledigt.

- [x] → Phase 2: `edit::path_allowed(root, layout, rel)` ist `pub` und prüft keine Endung (Bearbeitbarkeit ist `edit::is_editable`). Sie lehnt auch `\` und Punkt oder Leerzeichen am Namensende ab und prüft Verknüpfungen auch für fehlende Pfade.
- [ ] → Phase 4: Laut Mapping meldet ein Skill, in dem eine **andere** Datei lokal neuer ist, `Pending` „In ~\.claude liegt eine neuere Fassung.“, obwohl die gespeicherte Datei kopiert wurde. Die Meta-Zeile darf das nicht als „diese Datei fehlt“ lesen.
- [ ] → Phase 4: `Changed.modifiedMs` ist `0`, wenn die Datei fehlt (kein Datum anzeigen). Gemischte Zeilenenden speichert der Kern als CRLF. Zahlenfelder sind in TS `number`.
- [ ] → Phase 5: `expectedHash: null` ergibt auch mit `force` `Exists`. `Restored` kann den Ordner wieder zur Bibliothek machen; `vault_delete_file` spiegelt nicht, sondern meldet nur `mirrorCopy`.
- [x] → Phase 3: `vaultPreviewUrl(path)` liefert die Adresse der Datei selbst; für die Betrachter-Seite `?view=1` anhängen. Einen Betrachter gibt es nur für Typen aus `viewers::page`, sonst 404 — HTML ohne `?view=1` zeigen, den Rest als „Extern öffnen“. Die Adresse prüft nicht, ob es die Datei gibt.
- [x] → Phase 3: Die Vorschau-Adresse ist noch nie ausgeführt worden (nur Prüfkette; der Server braucht die App). Die AK 1 bis 3 aus Phase 2 in der laufenden App belegen, soweit möglich, sonst als ungeprüft vermerken. — nicht möglich, bleibt ungeprüft (Report-Back Phase 3).
- [ ] → Phase 4: `LibraryView` reicht `NO_UNSAVED` an Übersicht und Leiste; die Zeile „Übersicht“ zeigt noch kein „n ungespeichert“. Beides aus den Entwürfen füllen. Die Zeile der Fundstelle liegt als `openLine` in `stores/library.ts`.
- [ ] → Phase 4: `LibraryFileView` zeigt jede Datei über `LibraryPreviewFrame`; der Editor ersetzt ihn für `file.editable`. Die Leiste „Nur Ansicht“ hängt schon an `!file.editable`.
- [ ] → Phase 4: Schmal blendet `data-pane` den Baum per `display: none` aus; ein virtualisierter Bereich muss Nullmessungen verwerfen (`measureElement` in `LibraryTree.tsx`).
- [ ] → Phase 6: `focusFilter()` in `stores/library.ts` ist für Ctrl K vorbereitet (Fokus ins Suchfeld, schmal zurück zum Baum); noch ruft es niemand.
- [ ] → Vault: TanStack Virtual — Symptom: Liste nach `display: none` und Wiederanzeigen leer · Ursache: ausgeblendete Zeilen werden mit Höhe 0 gemessen und so gemerkt, Gesamthöhe 0 · Fix: eigenes `measureElement`, das bei 0 die Schätzhöhe liefert.
