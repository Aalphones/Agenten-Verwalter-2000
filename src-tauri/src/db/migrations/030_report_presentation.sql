ALTER TABLE report_entries ADD COLUMN headline TEXT;
ALTER TABLE report_entries ADD COLUMN severity TEXT;

CREATE TABLE report_summaries (
    implementation_id TEXT PRIMARY KEY REFERENCES implementations(id) ON DELETE CASCADE,
    summary_json TEXT,
    summary_at REAL,
    summary_error TEXT
);
