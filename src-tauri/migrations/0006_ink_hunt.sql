-- LIQUORA SQLite Migration v6: INK Hunt weekly challenge claims

CREATE TABLE IF NOT EXISTS ink_hunt_claims (
    week_key TEXT NOT NULL,
    challenge_id TEXT NOT NULL,
    title TEXT NOT NULL,
    xp_awarded INTEGER NOT NULL DEFAULT 0,
    claimed_at TEXT NOT NULL,
    PRIMARY KEY (week_key, challenge_id)
);

CREATE INDEX IF NOT EXISTS idx_ink_hunt_claims_week ON ink_hunt_claims (week_key, claimed_at DESC);
