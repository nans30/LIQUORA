# LIQUORA Development Roadmap

All phases are executed incrementally. Every completed phase must compile, pass tests, and deliver working end-to-end functionality before advancing.

## Core 12-Phase Plan

### Phase 1: Project Setup, Database, Design System
- [x] Initialize repository, connect GitHub remote, add `.gitignore` and `.env.example`
- [x] Write `README.md`, `CHANGELOG.md`, `ROADMAP.md`, `AGENTS.md`, `DESIGN.md`, `docs/ARCHITECTURE.md`
- [x] Process official LIQUORA brand wordmark and generate multi-size Tauri icons
- [x] Scaffold Tauri v2 + Rust (`tokio`, `reqwest`, `notify`, `rusqlite`, `tracing`, `thiserror`)
- [x] Scaffold React + TypeScript + Tailwind CSS v4 + Motion + Zustand + ESLint
- [x] Implement SQLite connection manager, WAL pragmas, and versioned migration system (`0001_initial_schema.sql`)
- [x] Implement real IPC commands for app bootstrap, system health, settings, profile, and library summary
- [x] Build LIQUORA design system primitives, custom title bar, collapsible shell, and persisted Settings
- [x] Verify `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `pnpm lint`, `pnpm build`, `pnpm tauri build`

### Phase 2: Sidebar, Home, Library, Game Details
- [x] Full Home page (Featured Banner, Continue Playing, Recently Played, Favorites, Recently Added, Weekly Playtime, Recent Achievements, Quick Launch)
- [x] Full Library page with virtualized portrait Grid view & List view (10,000+ game ready)
- [x] Filters (platform, genre, year, status), sorting (playtime, last played, title), Favorites & Hidden games
- [x] Custom Collections CRUD and assignment
- [x] Dedicated Game Details view (banner, logo, Play, metadata, media, system requirements, playtime, achievements, install dir, size, launch args, personal notes, save location, version)
- [x] Dynamic ambient backdrop reacting to selected game artwork
- [x] Custom context menu on game cards (Play, Favorite, Collection, Details, Edit Artwork, Hide, Delete)

### Phase 3: Local Game Detection & Game Launching
- [x] Manual `.exe` import & drag-and-drop onto Library
- [x] Automated folder scanner (`notify` watcher + recursive executable heuristics)
- [x] Duplicate game detection & skip/review flow
- [x] Missing/uninstalled game detection & auto-restore verification
- [x] Game launcher engine (direct executable, custom launch arguments, working directory, platform URI schemes)
- [x] Emulator & ROM profile launching support

### Phase 4: Playtime Tracker (`INK Pulse` Engine)
- [x] Rust process monitor detecting running games (including games launched outside LIQUORA)
- [x] Launcher process exclusion list (prevent Steam/Epic/EA/Ubisoft/GOG launcher counting)
- [x] Session start/end recording, crash detection, and post-crash session recovery (heartbeats)
- [x] Double-counting prevention and session history storage
- [x] Daily, weekly, monthly, and yearly playtime analytics charts (`INK Pulse`)
- [x] Separation of local tracked playtime vs. official platform playtime (with import dialog)

### Phase 5: Steam & Epic Games Integration (plus Multi-Platform Detectors)
- [x] Steam local library manifest parser (`libraryfolders.vdf`, `appmanifest_*.acf`)
- [x] Epic Games local manifest parser (`LauncherInstalled.dat`, `.item` manifests)
- [x] GOG, Ubisoft Connect, EA App, and Xbox Game Pass local installation detectors
- [x] Platform playtime import (optional Steam Web API `GetOwnedGames`) while respecting official launchers & auth

### Phase 6: Metadata & Artwork Manager + Downloads Queue
- [x] Modular metadata provider trait (`Steam Web API`, `SteamGridDB`, `IGDB`, `RAWG`, `PCGamingWiki`, `HowLongToBeat` if permitted)
- [x] Provider fallback chain & local disk/SQLite caching
- [x] Manual game matching modal for misidentified titles
- [x] Custom cover, banner, and logo uploader + disk artwork cache
- [x] Downloads page (metadata queue, artwork download manager, pause/resume, history)

### Phase 7: Universal Achievement System (`INK Trophy` & `INK Memory`)
- [x] Steam Web API achievement schema fetch & caching (name, description, icons, global %, hidden flags)
- [x] Local/offline achievement tracking engine for standalone/non-Steam games (save/log parser plugins)
- [x] Clear distinction between official platform achievements and local LIQUORA achievements (zero spoofing)
- [x] Rarity engine (Bronze, Silver, Gold, Diamond, Legendary, INKO 100%, Unknown) & XP calculation
- [x] Real-time achievement toast notifications (custom position, synthesized/bundled sound, timestamp)
- [x] Achievement search, history, progress bars, completion %, Perfect Game badge, showcase, import/export, deduplication
- [x] `INK Memory`: automatic screenshot capture on trophy unlock

### Phase 8: Statistics (`INK Pulse`, `INK Rewind`) & Profile (`INK Passport`)
- [x] Statistics dashboard (Total Games, Total Playtime, Total Achievements, Most Played, Favorite Genres, Gaming Activity Heatmap, Weekly Chart, Monthly Report, Completion Rate, Longest Session, Gaming Streak)
- [x] `INK Rewind`: annual gaming recap generator
- [x] `INK Passport`: offline-first customizable profile (avatar, banner, username, bio, Level/XP, showcase, favorites, rare trophies)

### Phase 9: Save Backup & Restore (`INK Vault`)
- [x] PCGamingWiki / manual save game path resolver
- [x] Automatic versioned save game backup (compressed archives with SHA-256 integrity)
- [x] One-click restore with safety snapshot
- [x] Full library backup & restore (import/export JSON/archive)

### Phase 10: Plugin System, Customization & Desktop Power Features (`INK Workshop`, `INK Hunt`)
- [x] Sandboxed plugin architecture for per-game local achievement readers and custom integrations
- [x] `INK Workshop`: local theme & plugin manager
- [x] `INK Hunt`: weekly local achievement challenges
- [x] System tray, auto-start with Windows, background tracking mode, global keyboard shortcuts
- [x] Discord Rich Presence, controller navigation, Big Picture Mode, portable mode, i18n (ID & EN)

### Phase 11: Cloud Sync & Optional Online Features (`INK Sync`, `INK Overlay`)
- [ ] Optional Supabase authentication & encrypted `INK Sync` (library metadata, notes, local trophies, settings)
- [ ] Optional cloud save backup sync
- [ ] `INK Overlay`: lightweight in-game overlay prototype

### Phase 12: Optimization, Testing, Installer & Release
- [ ] Memory & CPU profiling against targets (<150 MB idle RAM, <80 MB background RAM, <1% CPU, <3s startup)
- [ ] 10,000+ game stress testing & SQLite query plan audit
- [ ] End-to-end integration tests
- [ ] Signed Windows installer (NSIS / MSI) & Tauri auto-updater with signature verification
- [ ] Linux target compatibility verification & v1.0.0 release
