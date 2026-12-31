-- LIQUORA Initial SQLite Schema (v1)
-- Engineered for offline-first desktop operation and 10,000+ game libraries.

CREATE TABLE IF NOT EXISTS games (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    sort_title TEXT NOT NULL,
    platform TEXT NOT NULL CHECK (
        platform IN (
            'steam', 'epic', 'gog', 'ubisoft', 'ea',
            'xbox', 'local', 'non_steam', 'emulator'
        )
    ),
    platform_app_id TEXT,
    executable_path TEXT,
    install_dir TEXT,
    launch_args TEXT,
    working_dir TEXT,
    status TEXT NOT NULL DEFAULT 'installed' CHECK (
        status IN ('installed', 'missing', 'uninstalled')
    ),
    description TEXT,
    developer TEXT,
    publisher TEXT,
    release_date TEXT,
    release_year INTEGER,
    genres_json TEXT NOT NULL DEFAULT '[]',
    system_requirements_json TEXT,
    game_size_bytes INTEGER NOT NULL DEFAULT 0,
    game_version TEXT,
    save_game_dir TEXT,
    personal_notes TEXT NOT NULL DEFAULT '',
    local_playtime_seconds INTEGER NOT NULL DEFAULT 0,
    platform_playtime_seconds INTEGER NOT NULL DEFAULT 0,
    last_played_at TEXT,
    is_favorite INTEGER NOT NULL DEFAULT 0 CHECK (is_favorite IN (0, 1)),
    is_hidden INTEGER NOT NULL DEFAULT 0 CHECK (is_hidden IN (0, 1)),
    added_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_games_title ON games (sort_title COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS idx_games_platform ON games (platform, status);
CREATE INDEX IF NOT EXISTS idx_games_last_played ON games (last_played_at DESC);
CREATE INDEX IF NOT EXISTS idx_games_playtime ON games ((local_playtime_seconds + platform_playtime_seconds) DESC);
CREATE INDEX IF NOT EXISTS idx_games_favorite_hidden ON games (is_hidden, is_favorite, sort_title COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS idx_games_release_year ON games (release_year);

-- Prevent duplicate entries for the same platform app or exact executable path
CREATE UNIQUE INDEX IF NOT EXISTS idx_games_platform_app_unique
    ON games (platform, platform_app_id)
    WHERE platform_app_id IS NOT NULL AND platform_app_id != '';

CREATE UNIQUE INDEX IF NOT EXISTS idx_games_executable_unique
    ON games (executable_path)
    WHERE executable_path IS NOT NULL AND executable_path != '';

CREATE TABLE IF NOT EXISTS game_media (
    id TEXT PRIMARY KEY NOT NULL,
    game_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (
        kind IN ('cover', 'banner', 'logo', 'screenshot', 'trailer', 'icon')
    ),
    source TEXT NOT NULL DEFAULT 'local' CHECK (
        source IN ('local', 'custom', 'steam', 'steamgriddb', 'igdb', 'rawg')
    ),
    file_path TEXT,
    remote_url TEXT,
    width INTEGER,
    height INTEGER,
    is_primary INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0, 1)),
    created_at TEXT NOT NULL,
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_game_media_game_kind ON game_media (game_id, kind, is_primary DESC);

CREATE TABLE IF NOT EXISTS collections (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    description TEXT NOT NULL DEFAULT '',
    accent_color TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS collection_games (
    collection_id TEXT NOT NULL,
    game_id TEXT NOT NULL,
    position INTEGER NOT NULL DEFAULT 0,
    added_at TEXT NOT NULL,
    PRIMARY KEY (collection_id, game_id),
    FOREIGN KEY (collection_id) REFERENCES collections(id) ON DELETE CASCADE,
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_collection_games_game ON collection_games (game_id);

CREATE TABLE IF NOT EXISTS play_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    game_id TEXT NOT NULL,
    started_at TEXT NOT NULL,
    ended_at TEXT,
    duration_seconds INTEGER NOT NULL DEFAULT 0,
    launch_origin TEXT NOT NULL DEFAULT 'liquora' CHECK (
        launch_origin IN ('liquora', 'external', 'platform_import')
    ),
    source TEXT NOT NULL DEFAULT 'local' CHECK (
        source IN ('local', 'platform_official')
    ),
    process_name TEXT,
    crashed INTEGER NOT NULL DEFAULT 0 CHECK (crashed IN (0, 1)),
    recovered INTEGER NOT NULL DEFAULT 0 CHECK (recovered IN (0, 1)),
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_play_sessions_game_time ON play_sessions (game_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_play_sessions_started ON play_sessions (started_at DESC);

-- INK Trophy universal achievement metadata (official Steam vs local plugin clearly separated)
CREATE TABLE IF NOT EXISTS achievements (
    id TEXT PRIMARY KEY NOT NULL,
    game_id TEXT NOT NULL,
    external_key TEXT NOT NULL,
    source TEXT NOT NULL CHECK (source IN ('official_steam', 'local_plugin', 'custom')),
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    icon_unlocked_path TEXT,
    icon_locked_path TEXT,
    global_unlock_percent REAL,
    rarity_tier TEXT NOT NULL DEFAULT 'unknown' CHECK (
        rarity_tier IN ('bronze', 'silver', 'gold', 'diamond', 'legendary', 'inko', 'unknown')
    ),
    xp_value INTEGER NOT NULL DEFAULT 0,
    is_hidden INTEGER NOT NULL DEFAULT 0 CHECK (is_hidden IN (0, 1)),
    max_progress INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE,
    UNIQUE (game_id, source, external_key)
);

CREATE INDEX IF NOT EXISTS idx_achievements_game_source ON achievements (game_id, source);
CREATE INDEX IF NOT EXISTS idx_achievements_rarity ON achievements (rarity_tier);

-- Prevents duplicate achievement unlocks via UNIQUE (achievement_id)
CREATE TABLE IF NOT EXISTS achievement_unlocks (
    id TEXT PRIMARY KEY NOT NULL,
    achievement_id TEXT NOT NULL UNIQUE,
    game_id TEXT NOT NULL,
    current_progress INTEGER NOT NULL DEFAULT 1,
    unlocked_at TEXT NOT NULL,
    screenshot_path TEXT,
    is_showcased INTEGER NOT NULL DEFAULT 0 CHECK (is_showcased IN (0, 1)),
    FOREIGN KEY (achievement_id) REFERENCES achievements(id) ON DELETE CASCADE,
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_achievement_unlocks_game ON achievement_unlocks (game_id, unlocked_at DESC);
CREATE INDEX IF NOT EXISTS idx_achievement_unlocks_recent ON achievement_unlocks (unlocked_at DESC);

-- INK Passport offline-first profile (single local row id = 'local')
CREATE TABLE IF NOT EXISTS user_profile (
    id TEXT PRIMARY KEY NOT NULL DEFAULT 'local',
    username TEXT NOT NULL,
    bio TEXT NOT NULL DEFAULT '',
    avatar_path TEXT,
    banner_path TEXT,
    xp INTEGER NOT NULL DEFAULT 0,
    level INTEGER NOT NULL DEFAULT 1,
    showcase_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY NOT NULL,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS scan_directories (
    id TEXT PRIMARY KEY NOT NULL,
    path TEXT NOT NULL UNIQUE,
    platform_hint TEXT NOT NULL DEFAULT 'local',
    recursive INTEGER NOT NULL DEFAULT 1 CHECK (recursive IN (0, 1)),
    enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    last_scanned_at TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS download_jobs (
    id TEXT PRIMARY KEY NOT NULL,
    game_id TEXT,
    job_type TEXT NOT NULL CHECK (job_type IN ('metadata', 'cover', 'banner', 'logo', 'achievement_schema')),
    provider TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'queued' CHECK (
        status IN ('queued', 'running', 'paused', 'completed', 'failed', 'cancelled')
    ),
    progress REAL NOT NULL DEFAULT 0.0,
    error_message TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_download_jobs_status ON download_jobs (status, created_at DESC);

CREATE TABLE IF NOT EXISTS plugins (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    author TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL CHECK (kind IN ('achievement', 'metadata', 'theme', 'launcher')),
    entry_path TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    config_json TEXT NOT NULL DEFAULT '{}',
    installed_at TEXT NOT NULL
);

-- INK Vault save game backup records
CREATE TABLE IF NOT EXISTS save_backups (
    id TEXT PRIMARY KEY NOT NULL,
    game_id TEXT NOT NULL,
    label TEXT NOT NULL DEFAULT '',
    archive_path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    size_bytes INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_save_backups_game ON save_backups (game_id, created_at DESC);
