# Findings

Erkenntnisse aus einer Phase, die eine spätere Phase betreffen. Format: `- [ ] → Phase N: <Erkenntnis>`.

- [x] → Phase 2: `update_phase_head` (`db/implementations.rs`) und `BegunPhaseChange` tragen jetzt `vars`; `update_phase_head` hat damit 6 Parameter (Clippy lässt 7 zu). `changes::plan_change` nimmt zusätzlich die Pflicht-Werte; `implementation-probe` ruft es mit `--repo` auf.
- [x] → Phase 4: `station_completion_calls` (Typen in `db/station_completions.rs`): ein Aufruf bei laufendem Gate zählt als `queued`/`gate_running`, auch jeder weitere während der Vormerkung. `ok` mit `already_done` ist kein Abschluss, sondern das Abholen der Abschluss-Schritte. `queued_ok` und `queued_failed` sind Enden von Vormerkungen, keine Aufrufe. `at` ist in ms.
