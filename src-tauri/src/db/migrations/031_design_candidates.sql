CREATE TABLE design_candidates (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    created_at REAL NOT NULL,
    kind TEXT NOT NULL,
    title TEXT NOT NULL,
    reason TEXT NOT NULL,
    operations_json TEXT NOT NULL,
    preview_path TEXT,
    status TEXT NOT NULL,
    before_json TEXT,
    result_text TEXT,
    decided_at REAL
);

CREATE INDEX design_candidates_status ON design_candidates(status, created_at);
