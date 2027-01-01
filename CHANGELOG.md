# Changelog

All notable changes to **LIQUORA** are documented in this file.
This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Conventional Commits](https://www.conventionalcommits.org/).

## [1.0.0] - 2027-01-01

### Phase 12: Optimization, Testing, Installer & Release (2027-01-01)

#### Added
- **10,500-Game SQLite Stress Test & Query Plan Audit** (`src-tauri/tests/scale_and_e2e.rs`): bulk inserts 10,500 games, verifies indexed scans via `EXPLAIN QUERY PLAN`, and benchmarks filtered Library, Home Feed, Filters, and Statistics queries (<1s end-to-end).
- **Full End-to-End Lifecycle Integration Test**: verifies SQLite migrations v1-v6, Game + Collection CRUD, Playtime session tracking, local INK Trophy + automatic INKO 100% Perfect Game award, INK Vault backup + SHA-256 verification + safety-snapshot restore, INK Hunt weekly challenge XP claim, and zero-knowledge AES-256-GCM INK Sync export/import.
- **Live Performance Telemetry**: `SystemHealth` now reports real backend process RSS memory (`processMemoryBytes` via `sysinfo`) and `startupMs` directly in Settings > Storage & Performance.
- **Release & Cross-Platform Readiness**: bumped LIQUORA to **`v1.0.0`**, enabled `createUpdaterArtifacts: true` in `src-tauri/tauri.conf.json`, documented signed Ed25519 Tauri auto-updater setup in `docs/RELEASE_CHECKLIST.md`, and added Windows + Linux (`ubuntu-latest`) CI matrix in `.github/workflows/ci.yml`.

### Phase 11: Cloud Sync & Optional Online Features — INK Sync & INK Overlay (2027-01-01)

#### Added
- **Zero-Knowledge Encryption Engine** (`services::cloud_sync::crypto`): pure-Rust `AES-256-GCM` authenticated encryption with `PBKDF2-HMAC-SHA256` (100,000 iterations), random 16-byte salt & 12-byte nonce, and SHA-256 integrity checks. Passphrase is never written to disk.
- **Optional Supabase INK Sync & Cloud Save Sync** (`services::cloud_sync`, `CloudSyncPanel`, `docs/SUPABASE_SCHEMA.sql`): opt-in Supabase GoTrue Auth (Sign In / Sign Up / Sign Out), client-side encrypted library/notes/trophies snapshot push & pull via PostgREST, encrypted offline `.liquora.enc` file export/import, and encrypted INK Vault `.zip.enc` cloud save upload/list/download via Supabase Storage.
- **INK Overlay Prototype** (`services::overlay`, `InkOverlayApp`): lightweight frameless always-on-top secondary window (`?view=overlay`, `Ctrl+Shift+O`, or System Tray menu) displaying live tracked game session timer, clock, and recent INK Trophy unlocks.

### Phase 10: Plugin System, Customization & Desktop Power Features — INK Workshop & INK Hunt (2027-01-01)

#### Added
- SQLite migration `0006_ink_hunt.sql` adding `ink_hunt_claims` and integrating claimed weekly **INK Hunt** XP directly into `recompute_profile_xp` (live **INK Passport** XP & level progression).
- **INK Workshop** (`services::workshop`, `WorkshopView`, `workshopStore`): built-in LIQUORA theme presets (*Obsidian Ink*, *Neon Drift*, *Blood Amber*) plus custom JSON theme import with strict hex color sandbox validation (`#RRGGBB`), live runtime CSS variable switching (`--bg-main`, `--bg-secondary`, `--bg-card`, `--text-primary`, `--text-secondary`, `--accent-cyan`, `--accent-purple`), and unified sandboxed plugin registry combining declarative achievement readers and custom theme bundles under `<data_dir>/plugins/`.
- **INK Hunt** (`services::ink_hunt`): weekly local gaming & achievement challenges (weekly playtime target, distinct worlds explored, trophies unlocked, vault save backup, and active streak days) computed directly from local SQLite tables with one-click XP claims.
- **Native Desktop Power Features** (`services::desktop`, `lib.rs`):
  - Native **Tauri v2 System Tray** (`Show LIQUORA`, `Big Picture Mode`, `Quit LIQUORA`) and `minimizeToTray` close-button interception.
  - Real **Windows Auto-Start** via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` registry (`winreg`) and Linux XDG autostart `.desktop` support.
  - **Portable Mode** detection and `portable.flag` management resolving data, cache, and log directories into `./data` beside the executable.
  - Opt-in pure-Rust **Discord Rich Presence** client communicating over Windows named pipe `\\.\pipe\discord-ipc-0..9` (zero external crates, graceful offline fallback) synced automatically with INK Pulse game sessions.
- **Controller Navigation & Big Picture Mode** (`useGamepadNavigation`, `BigPictureOverlay`): zero-idle-CPU Gamepad API hook (only polls while a controller is connected), fullscreen 10-foot **Big Picture Mode** game carousel (`Ctrl+Shift+B`, TitleBar gamepad button, System Tray menu, or controller Start/Options), and bilingual EN/ID UI strings.

### Phase 9: Save Backup & Restore — INK Vault & Full Library Portability (2027-01-01)

#### Added
- Pure-Rust archive compression and integrity dependencies (`zip` Deflate + `sha2`).
- **Save Game Path Resolver** (`services::vault::resolver`): local filesystem heuristics (`Saved Games`, `Documents/My Games`, `AppData/Roaming`, `AppData/Local`, `LocalLow`, install subfolders, Steam `userdata/<uid>/<appid>/remote`) plus zero-key **PCGamingWiki** MediaWiki save-path template expansion (`{{Game data/saves|Windows|...}}`).
- **INK Vault Archiver** (`services::vault::archiver`, `db::queries::vault`): compressed versioned `.zip` archives under `<data_dir>/ink-vault/<game_id>/`, streaming **SHA-256** integrity checksums stored in `save_backups`, on-demand integrity verification, zip-slip traversal protection, and one-click restore that verifies SHA-256 and automatically creates a **pre-restore safety snapshot** before extracting.
- **Full Library Backup & Restore** (`services::vault::library_backup`): exports and imports the entire LIQUORA library (games, metadata, notes, playtime, collections, emulator profiles, scan directories, offline profile, and INK Trophy records) as a deduplicated JSON bundle.
- Dedicated **INK Vault** page (`VaultView`, lazy-loaded), `VaultIcon` in Sidebar, `autoBackupSaves` setting in Settings (auto-backing up configured game saves when tracked play sessions end), and quick **Backup Save** action in Game Details.

### Phase 8: Statistics (INK Pulse & INK Rewind) and Profile (INK Passport) (2027-01-01)

#### Added
- **Statistics SQLite Aggregation Engine** (`db::queries::statistics`): Total Games, Total Playtime (local vs platform split), Total Achievements & Completion Rate, Longest Gaming Session (with game & date), Current & Best Daily Gaming Streaks, 52-week / 364-day Gaming Activity Heatmap, Top 10 Most Played Games, Favorite Genres distribution, and Monthly Gaming Report (with previous-month delta, top game, and busiest day).
- **INK Rewind Annual Recap** (`db::queries::rewind_passport::get_annual_rewind`, `InkRewindView`): offline-first Spotify Wrapped-style yearly story deck with year selector, 4 interactive slides (Year in Flow & Gamer Archetype, Top Worlds, 12-Month Rhythm & Genres, Trophy Crown & Rarest Trophy), and keyboard navigation.
- **INK Passport Offline Profile** (`db::queries::rewind_passport::get_passport_overview`, upgraded `ProfileView`, Sidebar avatar preview): custom local Avatar & Banner picker, live XP progress bar to next level, Gaming Statistics summary, pinned Achievement Showcase (synced with INK Trophy), Rare Trophies cabinet (Diamond/Legendary/INKO), and Favorite Games portrait shelf.
- **Route Code-Splitting (`React.lazy` + `Suspense`)** in `App.tsx` reducing main startup JS bundle from 510 kB to 382 kB.

### Phase 7: Universal Achievement System — INK Trophy & INK Memory (2027-01-01)

#### Added
- SQLite migration `0005_achievements_ink_memory.sql` adding `achievement_progress` (partial progress tracking for locked achievements) and `idx_achievement_unlocks_showcased`.
- **Rarity & XP Engine** (`services::achievements::rarity`): Bronze (>=50%, 10 XP), Silver (25-<50%, 25 XP), Gold (10-<25%, 50 XP), Diamond (1-<10%, 100 XP), Legendary (<1%, 200 XP), **INKO** (100% Perfect Mastery, 500 XP), and Unknown (0 XP), with live `user_profile.xp` and `level` synchronization.
- **INK Trophy SQLite Repository** (`db::queries::achievements`): deduplicated definitions and unlocks, strict read-only protection on `official_steam` trophies, automatic **Perfect Game / INKO** trophy award at 100% completion, and Showcase pinning (up to 12 trophies).
- **Steam Web API Achievement Sync** (`services::achievements::steam`): fetches `GetGlobalAchievementPercentagesForApp/v2` (zero-key), `GetSchemaForGame/v2` (cached 24h), and read-only `GetPlayerAchievements/v1`.
- **Local/Offline Achievement Plugin Architecture** (`services::achievements::local_plugins`): declarative JSON manifests under `<data_dir>/plugins/achievements/` supporting `json_value`, `ini_key`, `log_contains`, and `file_exists` rules for standalone and non-Steam games, with automatic evaluation when play sessions end.
- **INK Memory** (`services::achievements::ink_memory`): automatic Windows primary-display PNG capture on local trophy unlock (toggleable via `inkMemoryEnabled` in Settings) with lightbox preview in History.
- **Import & Export Portability** (`services::achievements::portability`): JSON export/import with deduplication and integrity guard (prevents forging `official_steam` trophies via file import).
- Dedicated **INK Trophy** page (`AchievementsView`), **PluginManifestModal**, per-game **GameAchievementsPanel** in Game Details, real-time `liquora://achievement-unlocked` toast & chime pipeline, and Settings controls.

### Phase 6: Metadata & Artwork Manager and Downloads Queue (2026-12-31)

#### Added
- SQLite migration `0004_metadata_cache.sql` adding `metadata_cache` for provider response caching with TTL expiration.
- Persistent `download_jobs` queue and `metadata_cache` SQLite repositories (`db::queries::downloads`) with automatic interrupted-job recovery on boot.
- Zero-key offline-ready metadata providers (`services::metadata::steam_store`, `services::metadata::pcgamingwiki`) plus optional API-key providers (`services::metadata::external_providers`: SteamGridDB, RAWG, and IGDB via Twitch OAuth). HowLongToBeat is intentionally omitted unless permitted API access is available.
- Local artwork disk cache (`services::metadata::artwork_cache`) saving covers, banners, logos, and screenshots under `<cache_dir>/artwork/<game_id>/` and a fallback orchestrator (`Steam Store -> SteamGridDB -> IGDB -> RAWG -> PCGamingWiki`) that merges missing fields without overwriting custom user edits.
- Event-driven pausable `DownloadManager` background worker (`services::download_manager`) driven by `tokio::sync::Notify` (0% idle CPU) with queue-wide and per-job pause/resume/cancel/retry controls and live `liquora://downloads-updated` events.
- Frontend **Downloads** page (`DownloadsView`), **Manual Metadata Match** modal (`ManualMatchModal`), **Metadata Providers & Artwork Cache** panel (`MetadataProvidersPanel`) in Settings, Sidebar active-queue badge, and quick match/fetch actions in Library context menu and Game Details.

### Phase 5: Steam, Epic Games, and Multi-Platform Launcher Integrations (2026-12-31)

#### Added
- Multi-drive **Steam** manifest parser (`services::platforms::steam`) reading `libraryfolders.vdf` and `appmanifest_*.acf`, filtering redistributables/Proton runtimes, and wiring `steam://rungameid/<appid>` launch URIs.
- **Epic Games** manifest parser (`services::platforms::epic`) reading `.item` manifests and `LauncherInstalled.dat`, excluding Unreal Engine installs and DLC entries, and wiring `com.epicgames.launcher://apps/...` URIs.
- **GOG Galaxy**, **Ubisoft Connect**, **EA App**, and **Xbox Game Pass** (`MicrosoftGame.config` XML) local installation detectors (`services::platforms::other_launchers`).
- Cross-platform sync orchestrator (`services::platforms::mod`) with SQLite duplicate detection and batch import.
- Optional **Steam Web API** official playtime importer (`services::platforms::steam_api`) importing `playtime_forever` into `platform_playtime_seconds` strictly separated from `local_playtime_seconds`.
- `PlatformSyncModal` in Library and `IntegrationsPanel` in Settings (Accounts & Platform Integrations).

### Phase 4: Playtime Tracker and INK Pulse Engine (2026-12-31)

#### Added
- Cross-platform low-overhead process monitoring via `sysinfo` (minimal `system` feature set).
- SQLite migration `0003_playtime_heartbeats.sql` adding `heartbeat_at`, `process_id`, `exit_code`, and a unique partial index (`idx_play_sessions_single_open`) enforcing single active session per game at database level.
- Playtime session repository (`db::queries::sessions`) with idempotent session start, 15s heartbeats, anti-double-counting finalization, and automatic post-crash orphan session recovery on startup.
- Period analytics & platform import repository (`db::queries::playtime_analytics`) aggregating daily (14d), weekly (12w), monthly (12m), and yearly (5y) buckets while strictly separating `local_playtime_seconds` from `platform_playtime_seconds`.
- Launcher process exclusion filter and path/install-dir matcher (`services::process_matcher`) blocking Steam, Epic, EA, Ubisoft, GOG, Xbox, Battle.net, Riot, anti-cheat, and crash-handler binaries from being counted as gameplay.
- Background async Rust `PlaytimeTracker` (`services::playtime_tracker`) detecting games launched both inside and outside LIQUORA, applying splash-screen exit grace, flagging rapid crashes, and emitting live `liquora://playtime-updated` events.
- **INK Pulse** frontend (`PlaytimeView`, `LiveSessionPill` in TitleBar, per-game Session History and Official Platform Playtime Import modal in Game Details).

### Phase 3: Local Game Detection and Game Launching (2026-12-31)

#### Added
- SQLite migration `0002_emulator_profiles.sql` adding `emulator_profiles` table plus `emulator_profile_id`, `rom_path`, and `launch_uri` columns on `games`.
- Recursive local game folder scanner (`services::scanner`) with smart executable heuristics (excludes uninstallers, crash handlers, redistributables, and updaters; ranks main game binaries; calculates install folder size; detects duplicates against SQLite).
- Live event-driven filesystem directory watcher (`services::watcher` powered by `notify`) emitting `liquora://scan-dir-changed` without polling.
- Missing game installation verifier (`services::verifier`) detecting removed executables/ROMs (`installed` -> `missing`) and automatically restoring status if files return.
- Unified launcher engine (`services::launcher`) supporting direct executables with quoted arguments & working directories, Emulator + ROM `{rom}` template expansion, and official platform URI schemes (`steam://`, `com.epicgames.launcher://`, `uplay://`, `goggalaxy://`, `origin://`, `xbox://`).
- Native OS drag-and-drop `.exe` and folder import onto LIQUORA (`onDragDropEvent`), `ScanImportModal`, and `GameDirectoriesPanel` / `EmulatorsPanel` in Settings.

### Phase 2: Sidebar, Home, Library, and Game Details (2026-12-31)

#### Added
- Expanded Rust SQLite query layer (`db::queries::games`, `db::queries::collections`) and IPC commands (`get_home_feed`, `list_games`, `get_library_filters`, `get_game_detail`, `create_game`, `update_game`, `update_game_notes`, `toggle_game_favorite`, `toggle_game_hidden`, `delete_game`, `upsert_game_media`, `delete_game_media`, `launch_game`, `open_path_in_explorer`, and full collections CRUD).
- Tauri v2 `protocol-asset` support and `tauri-plugin-dialog` native file/folder pickers for executables, directories, custom covers, banners, logos, and screenshots.
- Dynamic ambient backdrop reacting to the active or hovered game's banner/cover with WCAG AA contrast scrim.
- Upgraded collapsible Sidebar with Library navigation and live SQLite custom Collections rail.
- Full Home page: Featured Game Banner, Continue Playing, Favorite Games, Recently Added, Recently Played, 7-day Weekly Playtime chart, Recent INK Trophies, and Quick Launch.
- Virtualized Library view (`@tanstack/react-virtual`) supporting portrait Grid and compact List views, multi-axis filters (platform, genre, release year, status, favorites, hidden, collection), sorting, custom right-click ContextMenu, duplicate detection, and Add Game / Collections modals.
- Dedicated Game Details page displaying hero banner & logo, Play button, description, developer/publisher, release date, genres, media gallery (artwork, screenshots, trailers), Minimum/Recommended system requirements, playtime breakdown, last played, INK Trophy progress, installation & save directory Explorer openers, size, version, launch arguments, and persisted personal notes.

### Phase 1: Project Setup, Database, and Design System (2026-12-31)

#### Added
- Repository documentation: `README.md`, `ROADMAP.md`, `AGENTS.md`, `DESIGN.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`, and `.env.example`.
- Processed LIQUORA brand assets and multi-resolution Windows `.ico` / PNG Tauri application icons from the official LIQUORA wordmark.
- Tauri v2 + Rust backend scaffold (`src-tauri/`) with modular architecture (`commands`, `db`, `models`, `state`, `error`, `logging`).
- Bundled SQLite database engine with WAL mode, foreign keys, tuned performance pragmas, and versioned SQL migration runner (`0001_initial_schema.sql`) covering games, media, collections, play sessions, achievements, unlocks, user profile, settings, scan directories, downloads, plugins, and save backups with indexes sized for 10,000+ games.
- Rust unit and integration tests for migrations, settings persistence, offline profile CRUD, game repository CRUD, duplicate prevention, and error serialization.
- React 19 + TypeScript + Tailwind CSS v4 + Motion + Zustand frontend foundation with bundled offline typography (`Barlow Condensed`, `Plus Jakarta Sans`, `IBM Plex Mono`).
- Custom LIQUORA design system primitives (`Button`, `Surface`, `Input`, `Textarea`, `Select`, `Switch`, `Badge`, `RarityBadge`, `Skeleton`, `StateView`, `Modal`, `ContextMenu`, `PortraitCover`, `AchievementToast`, `LiquoraIcons`).
- Frameless desktop custom title bar (drag region, minimize, maximize/restore, fullscreen toggle, close), collapsible sidebar, live SQLite-backed Foundation Home, persisted Settings & Profile controls, and interactive Design System / INK Trophy notification preview.
