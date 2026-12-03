# 086 — Mehrfach vorhandene Pfade im Review-Bericht

**Kontext:** Ein relativer Pfad in `at` ist in Haupt-Checkout und Ticket-Worktrees zugleich eine Datei; der Aufruf scheiterte, und nur eine Skill-Regel verlangte absolute Pfade.

**Optionen:** nach den Schreibzugriffen der ganzen Umsetzung · nur der aufrufenden Station · nach dem jüngsten Schreibzugriff.

**Entscheidung:** Erst die Schreibzugriffe der aufrufenden Station, dann die der ganzen Umsetzung. Je Menge gilt die geschriebene Datei; ist keine der Treffer-Dateien geschrieben, die im einzigen Ticket-Worktree unter den Treffern, in dem geschrieben wurde. Wird keine Menge eindeutig, bleibt der Fehler. Die eigene Station steht vorn, weil in einer echten Umsetzung eine frühere Phase eine Datei im Haupt-Checkout geschrieben hatte und eine spätere dieselbe im Worktree.

**Konsequenzen:** Eine Review-Station ohne eigene Edits trifft den Arbeitsbaum der Umsetzung. Änderungen nur über die Shell zählen nicht. Hat die Umsetzung eine Datei nur im Haupt-Checkout geschrieben, gewinnt dieser; der absolute Pfad übersteuert.
