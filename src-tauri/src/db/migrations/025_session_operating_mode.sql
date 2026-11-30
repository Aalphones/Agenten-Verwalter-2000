ALTER TABLE sessions ADD COLUMN operating_mode TEXT NOT NULL DEFAULT 'claude';
ALTER TABLE sessions ADD COLUMN local_model TEXT;
UPDATE sessions SET operating_mode = COALESCE((SELECT value FROM settings WHERE key = 'operating_mode'), 'claude');
UPDATE sessions SET local_model = (SELECT value FROM settings WHERE key = 'local_model');
ALTER TABLE implementation_stations ADD COLUMN operating_mode TEXT;
ALTER TABLE implementation_stations ADD COLUMN codex_model TEXT;
ALTER TABLE implementation_stations ADD COLUMN local_model TEXT;
