# AGENTS.md — LIQUORA Engineering Guide

This document defines the architecture, conventions, visual rules, and verification gates for every AI agent or developer contributing to **LIQUORA**.

## 1. Repository & Git Rules

- Primary remote: `https://github.com/nans30/LIQUORA.git` (branch `main`).
- Use **Conventional Commits**: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`, `perf:`.
- Commit and push after each verified feature or phase milestone.
- **Never force push.**
- **Never delete working features** without a clear documented technical reason.
- **Never commit secrets, API keys, `.env`, or local `.db` files.** Keep `.env.example` updated when adding optional providers.
- Always update `CHANGELOG.md` and `ROADMAP.md` when completing milestones.

## 2. Project Structure

```text
gamehub/
├── docs/
│   └── ARCHITECTURE.md       # Backend/frontend architecture, DB schema, IPC contracts
├── src/                      # React + TypeScript frontend
│   ├── assets/brand/         # Official LIQUORA transparent wordmarks & icons
│   ├── components/
│   │   ├── icons/            # Custom geometric SVG icon set (no emoji, no stock generic icon dump)
│   │   ├── layout/           # Custom TitleBar, collapsible Sidebar, AppShell
│   │   └── ui/               # Design system primitives (Button, Surface, Input, Modal, Toast, etc.)
│   ├── features/             # Domain-driven feature modules (home, settings, foundation, library, etc.)
│   ├── lib/                  # Tauri IPC bridge, formatting utils, i18n helpers
│   ├── stores/               # Zustand state stores (appStore, toastStore)
│   ├── types/                # Shared TypeScript IPC & domain contracts matching Rust structs
│   └── styles/               # Tailwind v4 theme tokens & base styles
├── src-tauri/                # Rust + Tauri v2 desktop backend
│   ├── icons/                # Multi-size PNG & Windows ICO app icons
│   ├── migrations/           # Ordered SQL migrations (0001_initial_schema.sql, ...)
│   ├── src/
│   │   ├── commands/         # Tauri IPC command handlers
│   │   ├── db/               # SQLite manager, migrations runner, modular query repositories
│   │   ├── models/           # Serde-serialized domain models
│   │   ├── error.rs          # AppError (thiserror + Serialize)
│   │   ├── logging.rs        # Tracing structured logging (file + stderr)
│   │   ├── state.rs          # Shared AppState
│   │   └── lib.rs            # Tauri app builder & command registration
│   └── Cargo.toml
├── DESIGN.md                 # Visual identity, palette, typography, dials, anti-slop rules
├── ROADMAP.md                # 12-phase delivery tracker
├── CHANGELOG.md              # Release & phase history
└── README.md                 # Project overview & setup
```

## 3. Core Engineering Standards

1. **No Mockup-Only UI:** Every visible button, toggle, form, and navigation item must execute real logic backed by Rust/SQLite or be explicitly scoped/removed.
2. **No Hardcoded Dummy Data:** Never populate production views with fake games, fake hours, or invented statistics. Empty databases must render clear, helpful empty states.
3. **Offline-First:** Local features must run with zero API keys and zero network access.
4. **Honest Achievement Integrity:** Local/offline achievements are stored separately from official Steam achievements (`source = 'local'` vs `'steam'`). Never spoof platform ownership or manipulate Steam accounts.
5. **Modular Code:** Keep Rust modules and React components focused and separated by domain. Never dump everything into `lib.rs` or `App.tsx`.
6. **Database Migrations:** All schema changes go through numbered SQL files in `src-tauri/migrations/` applied transactionally via `db::migrations`.
7. **Error Handling & Logging:** Never use `.unwrap()` in production IPC paths. Return `Result<T, AppError>` and log diagnostics with `tracing`.

## 4. UI & Design Direction

Read `DESIGN.md` before modifying any UI. Key rules:
- Use the official LIQUORA palette (`#0A0A0C`, `#121216`, `#1A1A20`, `#F5F5F5`, `#92929D`, `#00E5FF`, `#8B5CF6`).
- Restraint on effects: glassmorphism (`backdrop-filter`) capped to titlebar and floating overlays/toasts; glow reserved strictly for active focus/accent cues.
- No emoji as interface icons. Use `src/components/icons/LiquoraIcons.tsx`.
- No em dashes (`—`) in UI copy.
- Always implement Empty, Loading, and Error states (`StateView`) for data-driven views.
- Enforce full keyboard accessibility (Tab order, Enter/Space activation, Escape closes modals/menus, visible focus ring) and WCAG AA contrast.

## 5. Mandatory Verification Gate Before Commit

Run and fix all errors before committing:

```powershell
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
pnpm lint
pnpm build
pnpm tauri build
```

Never claim a feature is complete until it has compiled and passed tests.
