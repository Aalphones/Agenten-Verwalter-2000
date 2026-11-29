# Findings

Format: `- [ ] → Phase N: <Erkenntnis>`

- [ ] → Phase 3: `archive_gate` samt `lock_archive_gate` steht schon (Phase 2); `restore_project` hält sie bereits. `purge_due` nimmt nur noch die Sperre je Vorhaben — nicht verschachtelt mit `trim_project`, der Mutex ist nicht wiedereintrittsfähig. `run_once` ruft heute nur `trim_untrimmed` und kehrt bei `archive_trim` = aus darin zurück: das Löschen als eigenen Schritt daneben hängen.
