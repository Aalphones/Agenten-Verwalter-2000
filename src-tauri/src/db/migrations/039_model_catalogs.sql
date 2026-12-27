CREATE TABLE model_catalogs (
    provider_id TEXT NOT NULL REFERENCES model_providers(id),
    revision INTEGER NOT NULL,
    fetched_at TEXT NOT NULL,
    refresh_failed INTEGER NOT NULL DEFAULT 0 CHECK (refresh_failed IN (0, 1)),
    PRIMARY KEY (provider_id, revision)
);

CREATE TABLE model_catalog_entries (
    provider_id TEXT NOT NULL,
    revision INTEGER NOT NULL,
    model_id TEXT NOT NULL,
    details TEXT NOT NULL,
    PRIMARY KEY (provider_id, revision, model_id),
    FOREIGN KEY (provider_id, revision) REFERENCES model_catalogs(provider_id, revision)
        ON DELETE CASCADE
);
