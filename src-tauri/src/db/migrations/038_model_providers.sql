CREATE TABLE model_providers (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL COLLATE NOCASE,
    base_url TEXT NOT NULL,
    credential_ref TEXT UNIQUE,
    revision INTEGER NOT NULL DEFAULT 1 CHECK (revision >= 1),
    deleted_at TEXT,
    CHECK (deleted_at IS NULL OR credential_ref IS NULL)
);

CREATE UNIQUE INDEX model_providers_active_name ON model_providers(name)
WHERE deleted_at IS NULL;

-- Einträge werden vor CredWrite vorgemerkt und erst nach erfolgreichem Löschen entfernt.
CREATE TABLE model_provider_credential_cleanup (
    credential_ref TEXT PRIMARY KEY NOT NULL
);
