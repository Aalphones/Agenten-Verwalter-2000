CREATE TABLE cloud_limits (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    timezone TEXT NOT NULL,
    day_limit INTEGER CHECK (day_limit >= 0),
    month_limit INTEGER CHECK (month_limit >= 0)
);

-- Historische Belege behalten ihre Zuordnung auch nach dem Löschen von Anbieter und Session.
CREATE TABLE cloud_requests (
    id TEXT PRIMARY KEY NOT NULL,
    started_at TEXT NOT NULL,
    day_key TEXT NOT NULL,
    month_key TEXT NOT NULL,
    sent_at TEXT,
    session_id TEXT NOT NULL,
    station_id TEXT,
    provider_id TEXT NOT NULL,
    provider_name TEXT NOT NULL,
    provider_revision INTEGER NOT NULL,
    model_id TEXT NOT NULL,
    quote TEXT NOT NULL,
    price_key TEXT,
    reserved_usd INTEGER CHECK (reserved_usd >= 0),
    actual_usd INTEGER CHECK (actual_usd >= 0),
    actual_usd_overflow INTEGER NOT NULL DEFAULT 0 CHECK (actual_usd_overflow IN (0, 1)),
    actual_usd_text TEXT,
    actual_diem TEXT,
    estimated_usd TEXT,
    input_tokens INTEGER CHECK (input_tokens >= 0),
    output_tokens INTEGER CHECK (output_tokens >= 0),
    cache_read_tokens INTEGER CHECK (cache_read_tokens >= 0),
    cache_write_tokens INTEGER CHECK (cache_write_tokens >= 0),
    status TEXT NOT NULL CHECK (status IN ('reserved', 'open', 'settled', 'released')),
    overrun INTEGER NOT NULL DEFAULT 0 CHECK (overrun IN (0, 1)),
    conflict INTEGER NOT NULL DEFAULT 0 CHECK (conflict IN (0, 1)),
    CHECK ((status = 'settled') = (actual_usd IS NOT NULL AND actual_usd_text IS NOT NULL)),
    CHECK (status != 'reserved' OR sent_at IS NULL),
    CHECK (status NOT IN ('open', 'settled') OR sent_at IS NOT NULL)
);

CREATE INDEX cloud_requests_started_status ON cloud_requests(started_at, status);
CREATE INDEX cloud_requests_day ON cloud_requests(day_key);
CREATE INDEX cloud_requests_month ON cloud_requests(month_key);
CREATE INDEX cloud_requests_status ON cloud_requests(status);
CREATE INDEX cloud_requests_price_issues ON cloud_requests(provider_id, model_id, price_key)
WHERE overrun = 1 OR conflict = 1;
