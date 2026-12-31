-- LIQUORA Schema Migration v4: Metadata Provider Response Cache

CREATE TABLE IF NOT EXISTS metadata_cache (
    cache_key TEXT PRIMARY KEY NOT NULL,
    provider TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    fetched_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_metadata_cache_provider ON metadata_cache (provider, expires_at);
