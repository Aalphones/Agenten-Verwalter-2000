CREATE TABLE own_runs (
    id INTEGER PRIMARY KEY,
    at REAL NOT NULL,
    purpose TEXT NOT NULL,
    model TEXT NOT NULL,
    session_id TEXT,
    project_id TEXT,
    implementation_id TEXT,
    phase_key TEXT,
    input_tokens INTEGER NOT NULL,
    cache_write_tokens INTEGER NOT NULL,
    cache_read_tokens INTEGER NOT NULL,
    output_tokens INTEGER NOT NULL,
    usd REAL,
    duration_ms INTEGER,
    ok INTEGER NOT NULL
);
CREATE INDEX own_runs_session_id ON own_runs(session_id);
CREATE INDEX own_runs_implementation_id ON own_runs(implementation_id);

CREATE TABLE consumption_summaries (
    session_id TEXT PRIMARY KEY,
    computed_at REAL NOT NULL,
    transcript_bytes INTEGER NOT NULL,
    transcript_modified REAL NOT NULL,
    first_call_at REAL NOT NULL,
    stage TEXT NOT NULL,
    model TEXT NOT NULL,
    calls INTEGER NOT NULL,
    usd REAL NOT NULL,
    start_context INTEGER NOT NULL,
    peak_context INTEGER NOT NULL,
    base_tokens INTEGER NOT NULL,
    compactions INTEGER NOT NULL,
    rewrites INTEGER NOT NULL,
    themes TEXT NOT NULL,
    skills TEXT NOT NULL,
    base_parts TEXT NOT NULL,
    usd_buckets TEXT NOT NULL DEFAULT '{}',
    rule_files TEXT NOT NULL DEFAULT '{}'
);
CREATE INDEX consumption_summaries_first_call_at ON consumption_summaries(first_call_at);

CREATE TABLE consumption_marks (
    id INTEGER PRIMARY KEY,
    date TEXT NOT NULL,
    label TEXT NOT NULL,
    created_at REAL NOT NULL,
    created_by TEXT NOT NULL
);

CREATE TABLE quota_samples (
    id INTEGER PRIMARY KEY,
    at REAL NOT NULL,
    source TEXT NOT NULL,
    five_hour REAL,
    seven_day REAL,
    resets_at INTEGER,
    limited INTEGER NOT NULL,
    session_id TEXT
);
CREATE INDEX quota_samples_at ON quota_samples(at);
CREATE UNIQUE INDEX quota_samples_transcript_reset
    ON quota_samples(source, resets_at) WHERE source = 'transcript';

CREATE TABLE context_probes (
    id INTEGER PRIMARY KEY,
    at REAL NOT NULL,
    workspace TEXT NOT NULL,
    label TEXT,
    total INTEGER NOT NULL,
    parts TEXT NOT NULL
);
CREATE INDEX context_probes_workspace ON context_probes(workspace);
