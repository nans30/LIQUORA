-- LIQUORA Schema Migration v2: Emulator Profiles & Extended Launch Metadata

CREATE TABLE IF NOT EXISTS emulator_profiles (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    executable_path TEXT NOT NULL,
    default_args_template TEXT NOT NULL DEFAULT '"{rom}"',
    rom_extensions_json TEXT NOT NULL DEFAULT '[]',
    working_dir TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

ALTER TABLE games ADD COLUMN emulator_profile_id TEXT REFERENCES emulator_profiles(id) ON DELETE SET NULL;
ALTER TABLE games ADD COLUMN rom_path TEXT;
ALTER TABLE games ADD COLUMN launch_uri TEXT;

CREATE INDEX IF NOT EXISTS idx_games_emulator_profile ON games (emulator_profile_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_games_rom_path_unique
    ON games (emulator_profile_id, rom_path)
    WHERE emulator_profile_id IS NOT NULL AND rom_path IS NOT NULL AND rom_path != '';
