# Changelog

All notable changes to **LIQUORA** are documented in this file.
This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Conventional Commits](https://www.conventionalcommits.org/).

## [Unreleased]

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
