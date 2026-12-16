-- Zeitfenster beendeter Git-Befehle, deren Commit-Suche noch aussteht (ADR 097).
CREATE TABLE pending_commit_scans (
  id         INTEGER PRIMARY KEY,
  session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  started_at REAL NOT NULL,
  ended_at   REAL NOT NULL,
  created_at REAL NOT NULL
);
CREATE INDEX pending_commit_scans_session ON pending_commit_scans (session_id);
