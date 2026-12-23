-- Vorgemerkte Fertigmeldungen: das Gate lief bei der Antwort noch (ADR 102). `payload` ist die
-- geprüfte Meldung als JSON.
CREATE TABLE pending_station_completions (
    station_id TEXT PRIMARY KEY REFERENCES implementation_stations(id) ON DELETE CASCADE,
    payload TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

-- Eine Zeile je Aufruf der Fertigmeldung und je Ende einer Vormerkung; bleibt für die Kennzahlen
-- stehen, wenn die Station gelöscht wird.
CREATE TABLE station_completion_calls (
    id INTEGER PRIMARY KEY,
    station_id TEXT NOT NULL,
    at INTEGER NOT NULL,
    outcome TEXT NOT NULL,
    reason TEXT
);

CREATE INDEX station_completion_calls_by_at ON station_completion_calls (at);
