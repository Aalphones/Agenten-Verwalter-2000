ALTER TABLE sessions ADD COLUMN cloud_provider_id TEXT;
ALTER TABLE sessions ADD COLUMN cloud_model_id TEXT CHECK (
    (cloud_provider_id IS NULL AND cloud_model_id IS NULL)
    OR (cloud_provider_id IS NOT NULL AND cloud_model_id IS NOT NULL AND operating_mode IS 'standalone')
);
ALTER TABLE sessions ADD COLUMN target_locked INTEGER NOT NULL DEFAULT 0;
ALTER TABLE sessions ADD COLUMN cloud_active_model_id TEXT;
UPDATE sessions SET target_locked = 1 WHERE has_agent_history = 1;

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

ALTER TABLE implementation_stations ADD COLUMN cloud_provider_id TEXT;
ALTER TABLE implementation_stations ADD COLUMN cloud_model_id TEXT CHECK (
    (cloud_provider_id IS NULL AND cloud_model_id IS NULL)
    OR (cloud_provider_id IS NOT NULL AND cloud_model_id IS NOT NULL AND operating_mode IS 'standalone')
);
