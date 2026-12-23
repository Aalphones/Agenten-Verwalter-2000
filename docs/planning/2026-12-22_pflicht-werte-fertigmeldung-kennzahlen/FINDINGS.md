# Findings

Erkenntnisse aus einer Phase, die eine spätere Phase betreffen. Format: `- [ ] → Phase N: <Erkenntnis>`.

- [ ] → Phase 2: `update_phase_head` (`db/implementations.rs`) und `BegunPhaseChange` tragen jetzt `vars`; `update_phase_head` hat damit 6 Parameter (Clippy lässt 7 zu). `changes::plan_change` nimmt zusätzlich die Pflicht-Werte; `implementation-probe` ruft es mit `--repo` auf.
