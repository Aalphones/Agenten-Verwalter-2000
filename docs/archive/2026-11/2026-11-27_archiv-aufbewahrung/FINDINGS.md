# Findings

Format: `- [ ] → Phase N: <Erkenntnis>`

- [x] → Phase 3: `archive_gate` samt `lock_archive_gate` steht schon (Phase 2); `restore_project` hält sie bereits. `purge_due` nimmt nur noch die Sperre je Vorhaben — nicht verschachtelt mit `trim_project`, der Mutex ist nicht wiedereintrittsfähig. `run_once` ruft heute nur `trim_untrimmed` und kehrt bei `archive_trim` = aus darin zurück: das Löschen als eigenen Schritt daneben hängen.
- [x] → Phase 4: Die Vorschau holt `loadRetentionPreview(days)` aus `src/lib/retention.ts` (`RetentionPreview { projects, sessions }`). Sie zählt unabhängig vom Schalter und zieht Vorhaben nicht ab, die der Lauf wegen einer Schutzprüfung überspringt.
