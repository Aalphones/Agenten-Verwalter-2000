CREATE TABLE station_hook_runs (
    id INTEGER PRIMARY KEY,
    project_id TEXT NOT NULL,
    station_id TEXT NOT NULL,
    repo TEXT NOT NULL,
    hook TEXT NOT NULL,
    step TEXT NOT NULL,
    outcome TEXT NOT NULL,
    reason TEXT,
    duration_ms INTEGER NOT NULL,
    output_chars INTEGER NOT NULL,
    at REAL NOT NULL
);

CREATE INDEX station_hook_runs_by_step ON station_hook_runs (repo, hook, step, at);
