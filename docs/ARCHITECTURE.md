# LIQUORA Architecture

## 1. System Overview

LIQUORA uses a local-first desktop architecture built on **Tauri v2**:

- **Frontend (WebView2 / React + TypeScript):** Renders the UI, manages transient view state via Zustand, and invokes typed Rust IPC commands. Never touches the filesystem or SQLite directly.
- **Backend (Rust + Tokio):** Owns the SQLite database, file watchers (`notify`), HTTP clients (`reqwest`), game process monitoring, launcher execution, achievement parsers, and structured logging (`tracing`).
- **Storage (SQLite):** Single embedded database stored in the platform app-data directory (`%APPDATA%\LIQUORA\liquora.db` on Windows, `$XDG_DATA_HOME/liquora/liquora.db` on Linux, or `./data/liquora.db` in future Portable Mode).

```text
+-------------------------------------------------------------------+
|                   React + TypeScript + Motion                     |
|   Design System UI | Zustand Stores | Typed IPC Bridge (invoke)   |
+-------------------------------+-----------------------------------+
                                | Tauri v2 IPC + Event Bus
+-------------------------------v-----------------------------------+
|                        Rust Core (src-tauri)                      |
|  +-------------+  +----------------+  +------------------------+  |
|  |  Commands   |  |   Services     |  |    SQLite DB Engine    |  |
|  |  (IPC API)  |->| (Scanner,      |->|  WAL Mode + Indexed    |  |
|  |             |  |  Playtime,     |  |  Versioned Migrations  |  |
|  |             |  |  Achievements, |  |  (10,000+ games scale) |  |
|  |             |  |  Metadata)     |  +------------------------+  |
|  +-------------+  +----------------+                              |
|        |                   |                                      |
|  +-----v-----+     +-------v-----------------------------------+  |
|  | AppError  |     | OS Layer (Windows 10/11, Linux-ready)     |  |
|  | & Tracing |     | Process monitor | Notify | Shell launcher |  |
|  +-----------+     +-------------------------------------------+  |
+-------------------------------------------------------------------+
```

## 2. Database Architecture (`SQLite`)

### Performance Pragmas
Every opened connection applies:
- `PRAGMA journal_mode = WAL;` (concurrent reads without blocking UI)
- `PRAGMA synchronous = NORMAL;` (safe crash consistency with low I/O latency)
- `PRAGMA foreign_keys = ON;` (strict referential integrity)
- `PRAGMA temp_store = MEMORY;`
- `PRAGMA cache_size = -16000;` (~16 MB page cache to stay well under the <150 MB idle RAM target)

### Migration System
- Migrations live in `src-tauri/migrations/` as ordered SQL scripts (`0001_initial_schema.sql`, etc.).
- Applied inside a transaction and tracked in `schema_migrations(version, name, applied_at)`.
- Startup runs `db::migrations::run_migrations(&conn)` idempotently.

### Core Schema (`0001_initial_schema.sql`)
- `games`: Unified catalog across Steam, Epic, GOG, Ubisoft, EA, Xbox, Local, Non-Steam, and Emulator. Tracks paths, launch args, platform IDs, local vs. platform playtime, last played, status (`installed`, `missing`, `uninstalled`), favorites, hidden flags, personal notes, save directory, and version. Includes normalized duplicate detection index `(platform, platform_app_id)` and `(executable_path)`.
- `game_media`: Custom and cached covers (2:3 portrait), hero banners, logos, and screenshots.
- `collections` & `collection_games`: User-defined collections with many-to-many ordering.
- `play_sessions`: Exact start/end timestamps, duration, launch source (`liquora` vs `external`), crash flag, recovery state, and `source` (`local` vs `platform_import`).
- `achievements` & `achievement_unlocks`: Universal **INK Trophy** schema distinguishing `official_steam` from `local_plugin`. Stores rarity tier, global unlock percentage, hidden flag, XP value, unlock timestamp, progress counters, and optional `INK Memory` screenshot path. Unique constraint prevents duplicate unlocks.
- `user_profile`: Offline-first **INK Passport** profile (username, bio, avatar/banner path, XP, computed level, showcase JSON).
- `app_settings`: Key-value JSON settings store (language, sidebar state, reduced motion, notification position, sound toggle, portable mode, startup options).
- `scan_directories`: Watched local directories for automatic game discovery.
- `download_jobs`: Persistent metadata and artwork download queue with pause/resume state.
- `plugins`: Installed local achievement/metadata plugin registry.
- `save_backups`: **INK Vault** backup ledger (archive path, SHA-256 hash, byte size, timestamp).
- `emulator_profiles` (`0002_emulator_profiles.sql`): Reusable emulator definitions (`name`, `executable_path`, `default_args_template` with `{rom}` expansion, `rom_extensions_json`, `working_dir`) linked to `games.emulator_profile_id`, `games.rom_path`, and `games.launch_uri`.
- `play_sessions` (`0003_playtime_heartbeats.sql`): Adds `heartbeat_at`, `process_id`, `exit_code`, and `idx_play_sessions_single_open` (database-level anti-double-counting guard) powering the background `PlaytimeTracker` (`sysinfo`) and automatic crash recovery on boot.
- `metadata_cache` (`0004_metadata_cache.sql`): Caches normalized provider responses (`provider`, `lookup_key`, `payload_json`, `expires_at`) to eliminate redundant network calls across restarts.
- `achievement_progress` (`0005_achievements_ink_memory.sql`): Persists partial progress counters for locked achievements alongside `achievements` and `achievement_unlocks`, plus `idx_achievement_unlocks_showcased`.
- `ink_hunt_claims` (`0006_ink_hunt.sql`): Tracks claimed weekly **INK Hunt** challenges (`week_key`, `challenge_id`, `xp_awarded`, `claimed_at`) folded into `user_profile.xp` and computed level.

## 3. Rust Module Boundaries

- `error.rs`: Single `AppError` enum (`Database`, `Io`, `NotFound`, `Validation`, `Serialization`, `Internal`) implementing `serde::Serialize` so frontend receives structured `{ code, message }` errors.
- `logging.rs`: Initializes `tracing_subscriber` writing concise logs to stderr (dev) and daily rolling files under app log dir.
- `state.rs`: Thread-safe `AppState` holding `DbPool` (Mutex-guarded `rusqlite::Connection` behind helper methods ready to scale to `r2d2` when background workers grow in Phase 3/4), resolved `AppPaths`, and `Instant` boot timer.
- `db/queries/*`: Pure SQL repository functions taking `&Connection` so every repository is directly unit-testable with in-memory SQLite (`Connection::open_in_memory()`).
- `commands/*`: Thin Tauri command wrappers validating inputs, delegating to `db::queries` or services, and returning `Result<T, AppError>`.
- `services/platforms/*`: Offline-first local launcher manifest/registry detectors (`steam`, `epic`, `gog`, `ubisoft`, `ea`, `xbox`) plus optional Steam Web API official playtime importer (`steam_api`). All platform integrations preserve official launcher URIs and authentication.
- `services/metadata/*`: Modular metadata & artwork providers (`steam_store`, `pcgamingwiki`, `external_providers` for SteamGridDB/RAWG/IGDB), fallback chain merger, and `<cache_dir>/artwork/` local disk cache (`artwork_cache`).
- `services/download_manager.rs`: Event-driven (`tokio::sync::Notify`) background download queue worker supporting pause/resume/cancel/retry, persisted in SQLite `download_jobs`, emitting `liquora://downloads-updated`.
- `services/achievements/*`: Universal **INK Trophy** & **INK Memory** engine (`rarity`, `steam` official read-only Web API sync + cache, `local_plugins` JSON/INI/log save parser, `ink_memory` automatic screenshot capture, and `portability` deduplicated JSON import/export) emitting `liquora://achievement-unlocked`.
- `db/queries/statistics.rs` & `db/queries/rewind_passport.rs`: Full **INK Pulse** analytics (364-day heatmap, daily streaks, genre weights, monthly reports), **INK Rewind** annual recap generator, and **INK Passport** offline player profile aggregator.
- `services/vault/*` & `db/queries/vault.rs`: **INK Vault** save game backup engine (local + PCGamingWiki path resolver, Deflate `.zip` archiver with streaming SHA-256 verification, zip-slip-safe restore with automatic pre-restore safety snapshot, and full library JSON export/import).
- `services/workshop.rs`, `services/ink_hunt.rs`, & `services/desktop.rs`: **INK Workshop** sandboxed theme/plugin registry with `#RRGGBB` validation, **INK Hunt** SQLite weekly challenge evaluator & XP claimer, Windows/Linux auto-start registration, Portable Mode (`portable.flag` -> `./data`) path resolution, native Tauri System Tray integration (`liquora://toggle-big-picture`), and opt-in pure-Rust Discord local IPC Rich Presence.
- `services/cloud_sync/*` & `services/overlay.rs`: Zero-knowledge `AES-256-GCM + PBKDF2-HMAC-SHA256` encryption engine, optional Supabase GoTrue Auth / PostgREST **INK Sync** / Storage encrypted **Cloud Save Sync** (plus offline `.liquora.enc` bundles), and lightweight always-on-top **INK Overlay** window (`?view=overlay`, `Ctrl+Shift+O`).
- `tests/scale_and_e2e.rs` & `.github/workflows/ci.yml`: Automated 10,500-game SQLite stress testing, `EXPLAIN QUERY PLAN` index audit, end-to-end lifecycle verification, and Windows + Linux CI verification.

## 4. IPC Contract (Phase 1)

| Command | Input | Output | Purpose |
| --- | --- | --- | --- |
| `get_app_bootstrap` | none | `AppBootstrap` | Single startup round-trip returning app version, startup ms, DB health, settings, offline profile, and library summary |
| `get_system_health` | none | `SystemHealth` | Live DB path, file size, schema version, table counts, uptime ms |
| `get_settings` | none | `AppSettings` | Typed application settings hydrated from SQLite |
| `update_setting` | `key`, `value` | `AppSettings` | Validates and persists one setting atomically |
| `get_profile` | none | `UserProfile` | Reads local offline INK Passport profile |
| `update_profile` | `UpdateProfileInput` | `UserProfile` | Updates username, bio, avatar/banner path |
| `get_library_summary` | none | `LibrarySummary` | Real counts from SQLite (total games, installed, favorites, playtime, unlocked trophies) |

## 5. Cross-Platform Readiness

- Platform-specific code (Windows registry, launcher paths, process inspection) will live under `src-tauri/src/platform/windows.rs` and `src-tauri/src/platform/linux.rs` behind unified traits starting in Phase 3.
- All file paths use `std::path::PathBuf` and `directories::ProjectDirs` without hardcoding `C:\`.
