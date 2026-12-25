# LightStrike Source Scope

## Upstream Base

- **Upstream repository:** `https://github.com/storytold/lightcraft`
- **Pinned commit:** `d6ba0821586b532c9197f28137a756d437dc9597` (`v0.24.0`, 2026-12-25; +9,526 commits ahead of prior `0da998f24dfc03069d49867f8877af2bf7c51f94` / `v0.8.0`)
- **Prior archive tag:** `archive/pre-20261225` (preserves pre-upgrade `origin/main` at `d5de346`)
- **Upgrade branch:** `upgrade/craft-20261225`

## Stripped Upstream Files

To prevent upstream CI, agent instructions, signing keys, and ArtCraft trademarks from leaking into LightStrike:

- Removed `.github/workflows/*`, `.github/ISSUE_TEMPLATE/`, `.github/dependabot.yml`, `.github/nightly-linux-signing-key.asc`, `.github/nightly-signing-policy.json`
- Removed `AGENTS.md`, `CLAUDE.md`, `docs/user/AGENTS.md`, `docs/user/CLAUDE.md`
- Removed `docs/brand/` (ArtCraft trademarks) and `assets/app-icon/` (upstream lynx icon set)
- Added `.gitattributes` (`* -text`) to prevent line-ending drift on Windows

## First-Party LightStrike Delta

- **Branding & assets:** Restored `assets/branding/` (`LightStrike-logo.svg`, `PWDS-logo.png`, `LICENSE-brand.txt`, `assets/branding/platform/**`), `apps/lightcraft-web/LightStrike-logo.svg`, `tools/approved-branding.json`, `tools/export_approved_branding.py`, `tools/export_approved_dmg.py`, `packaging/macos/dmg/background-approved.*`, historical captures in `docs/images/lightstrike-*`, and `docs/LIGHTSTRIKE_STATUS.md`.
- **Desktop & UI identity:**
  - `crates/ui-egui/src/brand.rs` (startup launch card + About artwork decoding `PWDS-logo.png` via `lightcraft_engine::map::service::decode_tile`, zero extra dependencies).
  - `crates/ui-egui/src/channel.rs` (`APP_ID = "com.pwds.lightstrike"`, `APP_NAME = "LightStrike"`).
  - `crates/ui-egui/src/links.rs`, `dialogs.rs`, `menus/ui_commands.rs`, `menus/menubar.rs`, `panels/topbar.rs`, `apps/lightcraft/src/native_menu.rs`, `apps/lightcraft/build.rs`, `apps/lightcraft/src/build_channel.rs`, `apps/lightcraft/src/main.rs`, `apps/lightcraft-cli/src/main.rs`, `apps/lightcraft-web/index.html`, `xtask/src/web.rs`.
- **Disabled upstream auto-updates:**
  - `crates/ui-egui/src/dialogs/updates_ui.rs` adds `LightcraftApp::disable_updates()` and defaults `Runtime::disabled = true`, short-circuiting `tick`, `show`, `blocks_input`, `check`, and `start_pending_update`.
  - `apps/lightcraft/src/main.rs` calls `app.set_startup_update_check(false); app.disable_updates();` and removes the Windows `craft_update::self_update::finish` hook.
  - `crates/ui-egui/src/state/settings.rs` defaults `check_for_updates_at_start: false`; `dialogs/settings/general.rs` hides the update-check checkbox while disabled.
- **Isolated data & library paths:**
  - `crates/engine/src/config.rs` stores settings in `%APPDATA%\LightStrike` (Windows), `~/Library/Application Support/LightStrike` (macOS), `$XDG_CONFIG_HOME/lightstrike` (Linux), with `LIGHTSTRIKE_CONFIG_DIR` (and `LIGHTCRAFT_CONFIG_DIR` fallback) override and `LightStrikeData` portable mode.
  - `crates/engine/src/library.rs` defaults to `Pictures/LightStrike Library` with `LIGHTSTRIKE_LIBRARY` (and `LIGHTCRAFT_LIBRARY` fallback).
  - **Catalog upgrade note:** Upstream `v0.24.0` upgrades catalog schema `v17 → v30` (one-way); back up existing libraries before opening with `v0.24.0`.
- **Upstreamed prior port:** PR #2's downloader DNS cancellation and shared connect deadline (`crates/fetch/src/http.rs`) is now natively included in upstream `v0.24.0`.
- **Manifest & license boundaries:**
  - Stripped `license.workspace = true` from modified first-party manifests (`apps/lightcraft/Cargo.toml`, `apps/lightcraft-cli/Cargo.toml`, `crates/ui-egui/Cargo.toml`, `crates/engine/Cargo.toml`).
  - Kept optional `rawnind-model` off by default in `apps/lightcraft` and `apps/lightcraft-cli`.
  - Preserved `crates/segment/Cargo.toml` as `Apache-2.0` only; SAM 3 and denoise model weights are never bundled.
