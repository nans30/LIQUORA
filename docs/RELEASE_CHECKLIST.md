# LIQUORA v1.0.0 Release & Signed Auto-Updater Guide

## 1. Signed Tauri Auto-Updater Setup

`src-tauri/tauri.conf.json` keeps `"createUpdaterArtifacts": false` in local unsigned builds so `pnpm tauri build` works out of the box without a private key. When cutting a signed production release, set `"createUpdaterArtifacts": true` and configure `plugins.updater.pubkey` + `plugins.updater.endpoints`.

Generate an Ed25519 updater keypair (never commit the private key):

```powershell
pnpm tauri signer generate -w "$env:USERPROFILE\.tauri\liquora.key"
```

Export secrets in CI or your release shell before building:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "$env:USERPROFILE\.tauri\liquora.key" -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "<your-password>"
pnpm tauri build
```

## 2. Performance Targets & Verification

| Metric | Target | Verification Method |
| --- | --- | --- |
| Idle RAM | < 150 MB | Live `Backend Process RSS` in Settings + Windows Task Manager |
| Background RAM (Tray) | < 80 MB | Minimize to Tray (`minimizeToTray: true`) |
| Idle CPU | < 1% | Event-driven `notify` watcher, `tokio::sync::Notify` download worker, zero-polling Gamepad hook |
| Startup Time | < 3 s | Live `Core Startup Latency` in Settings (`AppState::startup_ms`) |
| Library Capacity | 10,000+ games | Automated `scale_and_e2e` stress test (`10,500` games + `EXPLAIN QUERY PLAN` audit) |

## 3. Cross-Platform Targets

- **Windows 10 / 11 (Primary):** `LIQUORA_1.0.0_x64-setup.exe` (NSIS) and `LIQUORA_1.0.0_x64_en-US.msi` (WiX MSI).
- **Linux (CI-Verified):** Automated compile, `clippy`, and full test suite on `ubuntu-latest` via `.github/workflows/ci.yml`.
