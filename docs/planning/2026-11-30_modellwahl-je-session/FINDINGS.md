# Findings

Format je Eintrag: `- [ ] → Phase N: <Erkenntnis>` — offen, bis die Zielphase ihn erledigt oder ausdrücklich verwirft.

- [ ] → Phase 7: `has_agent_history` wird erst mit der Bereit-Meldung des Agenten wahr (`apply_event`, `AgentEvent::Ready`). Zwischen erstem Senden und dieser Meldung nimmt `session_set_operating_mode` den Wechsel noch an, das nächste Senden startet dann den anderen Agenten ohne Verlauf. Das Modellmenü muss die übrigen Reiter auch bei laufender Session sperren, oder der Core lehnt den Wechsel dann zusätzlich ab.
- [ ] → Vault: Windows — Symptom: `scripts/db-copy.ps1` bricht mit der Meldung des Microsoft Store ab, obwohl es Python vorher prüft · Ursache: `Get-Command python` findet auch den Platzhalter der App-Ausführungsaliase · Fix: den Aufruf selbst prüfen (`python --version`, Exit-Code); ohne Python geht die Kopie mit `backup` aus `node:sqlite`.
