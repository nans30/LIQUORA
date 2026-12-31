-- LIQUORA Schema Migration v3: Playtime Session Heartbeats & Crash Recovery

ALTER TABLE play_sessions ADD COLUMN heartbeat_at TEXT;
ALTER TABLE play_sessions ADD COLUMN process_id INTEGER;
ALTER TABLE play_sessions ADD COLUMN exit_code INTEGER;

-- Database-level anti-double-counting guard: at most one open session per game at any instant
CREATE UNIQUE INDEX IF NOT EXISTS idx_play_sessions_single_open
    ON play_sessions (game_id)
    WHERE ended_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_play_sessions_open
    ON play_sessions (ended_at)
    WHERE ended_at IS NULL;
