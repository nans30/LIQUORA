# LIQUORA

**All Your Games. One Flow.**

LIQUORA is a fast, offline-first desktop game hub built with **Rust**, **Tauri v2**, **React**, **TypeScript**, and **SQLite**. Designed for Windows 10 and 11 (with an architecture ready for Linux), LIQUORA unifies your games across launchers, local installs, and emulators under a single low-memory interface powered by its mascot **INKO**.

## Identity & Visual Direction

- **Application:** LIQUORA
- **Mascot:** INKO
- **Tagline:** All Your Games. One Flow.
- **Aesthetic:** Dark, Liquid Glass (accent-only), Grunge, Underground, Minimalist
- **Palette:** `#0A0A0C` (main), `#121216` (secondary), `#1A1A20` (card), `#F5F5F5` (primary text), `#92929D` (secondary text), `#00E5FF` (accent cyan), `#8B5CF6` (accent purple)

## Signature INK Ecosystem

| Module | Function |
| --- | --- |
| **INK Trophy** | Universal achievement system (official Steam schema + offline/local plugin tracking) with Bronze to INKO rarity tiers |
| **INK Vault** | Automatic save game backup & versioned restore |
| **INK Pulse** | Playtime tracking, activity heatmaps, streaks, and deep gaming analytics |
| **INK Rewind** | Annual gaming recap |
| **INK Overlay** | In-game overlay for trophies and quick telemetry |
| **INK Sync** | Optional cross-device sync (Supabase) |
| **INK Workshop** | Plugin and custom theme sharing |
| **INK Passport** | Offline-first, cross-platform gaming profile |
| **INK Hunt** | Weekly achievement challenges |
| **INK Memory** | Automatic screenshot capture on trophy unlock |

## Tech Stack

| Layer | Technology |
| --- | --- |
| Backend | Rust (`tokio`, `reqwest`, `notify`, `rusqlite`, `tracing`, `thiserror`) |
| Desktop Shell | Tauri v2 |
| Frontend | React 19 + TypeScript (strict) |
| Styling | Tailwind CSS v4 |
| Animation | Motion (`motion/react`) |
| Database | SQLite (bundled, WAL mode, indexed migrations) |
| State | Zustand |
| Package Manager | pnpm |

## Performance Targets

| Metric | Target |
| --- | --- |
| Idle RAM | < 150 MB |
| Background RAM | < 80 MB |
| Idle CPU | < 1% |
| Startup Time | < 3 s |
| UI Animation | 60 FPS |
| Library Scale | 10,000+ games |

## Development Setup

### Prerequisites

- Rust toolchain (`rustc`, `cargo`, `rustfmt`, `clippy`)
- Node.js 20+ and `pnpm`
- Windows 10/11 with WebView2 Runtime and MSVC Build Tools

### Install & Run

```bash
pnpm install
pnpm tauri dev
```

### Verification Commands

```bash
# Rust checks
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

# Frontend & Desktop bundle checks
pnpm lint
pnpm build
pnpm tauri build
```

## Documentation

- [Architecture Overview](docs/ARCHITECTURE.md)
- [Design System Specification](DESIGN.md)
- [Development Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)
- [AI & Contributor Guidelines](AGENTS.md)

## Offline-First & Privacy

All core local functionality works without creating an account or configuring API keys. Optional provider keys are documented in `.env.example` and are never committed to the repository.
