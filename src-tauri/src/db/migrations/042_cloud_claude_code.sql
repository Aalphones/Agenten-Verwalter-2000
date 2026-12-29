-- Eine Cloud-Wahl gilt jetzt auch für Claude Code (ADR 107). SQLite ändert keinen CHECK: die Spalte
-- entsteht neu, ihre Werte liegen so lange in einer Zwischentabelle. Der Trigger verbietet den
-- Wechsel des Anbieters nach dem Start und muss dafür weichen.
DROP TRIGGER sessions_lock_model_destination;

CREATE TEMP TABLE kept_cloud_choices AS
SELECT 'session' AS owner, id, cloud_provider_id, cloud_model_id FROM sessions
WHERE cloud_provider_id IS NOT NULL
UNION ALL
SELECT 'station', id, cloud_provider_id, cloud_model_id FROM implementation_stations
WHERE cloud_provider_id IS NOT NULL;

UPDATE sessions SET cloud_provider_id = NULL, cloud_model_id = NULL
WHERE cloud_provider_id IS NOT NULL;
ALTER TABLE sessions DROP COLUMN cloud_model_id;
ALTER TABLE sessions ADD COLUMN cloud_model_id TEXT CHECK (
    (cloud_provider_id IS NULL AND cloud_model_id IS NULL)
    OR (cloud_provider_id IS NOT NULL AND cloud_model_id IS NOT NULL
        AND operating_mode IS NOT NULL AND operating_mode IN ('standalone', 'claudeCodeLocal'))
);
UPDATE sessions SET (cloud_provider_id, cloud_model_id) = (
    SELECT cloud_provider_id, cloud_model_id FROM kept_cloud_choices
    WHERE owner = 'session' AND kept_cloud_choices.id = sessions.id
)
WHERE id IN (SELECT id FROM kept_cloud_choices WHERE owner = 'session');

UPDATE implementation_stations SET cloud_provider_id = NULL, cloud_model_id = NULL
WHERE cloud_provider_id IS NOT NULL;
ALTER TABLE implementation_stations DROP COLUMN cloud_model_id;
ALTER TABLE implementation_stations ADD COLUMN cloud_model_id TEXT CHECK (
    (cloud_provider_id IS NULL AND cloud_model_id IS NULL)
    OR (cloud_provider_id IS NOT NULL AND cloud_model_id IS NOT NULL
        AND operating_mode IS NOT NULL AND operating_mode IN ('standalone', 'claudeCodeLocal'))
);
UPDATE implementation_stations SET (cloud_provider_id, cloud_model_id) = (
    SELECT cloud_provider_id, cloud_model_id FROM kept_cloud_choices
    WHERE owner = 'station' AND kept_cloud_choices.id = implementation_stations.id
)
WHERE id IN (SELECT id FROM kept_cloud_choices WHERE owner = 'station');

DROP TABLE kept_cloud_choices;

CREATE TRIGGER sessions_lock_model_destination
BEFORE UPDATE OF operating_mode, cloud_provider_id ON sessions
WHEN OLD.target_locked = 1 AND (
    NEW.cloud_provider_id IS NOT OLD.cloud_provider_id
    OR CASE OLD.operating_mode
        WHEN 'codex' THEN 'codex'
        WHEN 'gemini' THEN 'gemini'
        WHEN 'claudeCodeLocal' THEN 'claudeCodeLocal'
        WHEN 'standalone' THEN 'standalone'
        ELSE 'claude'
    END IS NOT NEW.operating_mode
)
BEGIN
    SELECT RAISE(ABORT, 'session model destination is fixed');
END;
