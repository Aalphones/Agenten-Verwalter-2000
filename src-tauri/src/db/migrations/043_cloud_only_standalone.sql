-- Cloud-Modelle laufen nur noch über Autark (ADR 108). Umgestellt wird, was noch nicht begonnen hat;
-- Sessions mit Verlauf behalten ihren Wert, ihr Verlauf gehört Claude Code.
UPDATE implementation_stations SET operating_mode = 'standalone'
WHERE operating_mode = 'claudeCodeLocal' AND cloud_provider_id IS NOT NULL AND session_id IS NULL;

UPDATE sessions SET operating_mode = 'standalone'
WHERE operating_mode = 'claudeCodeLocal' AND cloud_provider_id IS NOT NULL
    AND has_agent_history = 0 AND target_locked = 0;
