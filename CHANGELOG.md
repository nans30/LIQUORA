# Changelog

All notable changes to **LIQUORA** are documented in this file.
This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Conventional Commits](https://www.conventionalcommits.org/).

## [Unreleased]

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
