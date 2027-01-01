-- LIQUORA SQLite Migration v5: INK Trophy partial progress tracking & showcase index

CREATE TABLE IF NOT EXISTS achievement_progress (
    achievement_id TEXT PRIMARY KEY NOT NULL,
    current_progress INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (achievement_id) REFERENCES achievements(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_achievement_unlocks_showcased
    ON achievement_unlocks (is_showcased, unlocked_at DESC);
