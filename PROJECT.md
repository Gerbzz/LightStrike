# LightStrike

LightStrike is the PWDS Strike Suite photo library manager and non-destructive RAW developer, built in pure Rust with `egui` and `wgpu`.

## Architecture

LightStrike is organized as a Cargo workspace with three application hosts over shared engine and rendering crates:

- **`apps/lightcraft`** (`lightcraft.exe`): Native Windows/macOS/Linux GUI desktop application (`eframe` / `egui 0.37` / `wgpu 30` with DX12, Metal, and Vulkan backends, plus CPU fallback).
- **`apps/lightcraft-cli`** (`lightcraft-cli.exe`): Headless command-line interface, batch RAW/image renderer, HDR/panorama merge tool, UI snapshot runner, and stdio JSON-RPC MCP server.
- **`apps/lightcraft-web`**: WebAssembly browser host (`wasm-bindgen` / `eframe`).
- **`crates/`**: Modular processing and application libraries including `lightcraft-catalog`, `lightcraft-raw`, `lightcraft-codecs`, `lightcraft-color`, `lightcraft-develop`, `lightcraft-film`, `lightcraft-pipeline`, `lightcraft-gpu`, `lightcraft-preview`, `lightcraft-merge`, `lightcraft-denoise`, `lightcraft-faces`, `lightcraft-segment`, `lightcraft-engine`, `lightcraft-ui-egui`, `lightcraft-mcp`, and `lightcraft-wincolor`.

## Upstream Baseline

- **Upstream project:** [LightCraft](https://github.com/storytold/lightcraft)
- **Pinned commit:** `d6ba0821586b532c9197f28137a756d437dc9597` (`v0.24.0`, Rust 2024 edition, MSRV `1.95`)
- **Licensing:** MIT OR Apache-2.0 across the workspace, except `crates/segment` (Apache-2.0 only). Optional AI model weights (SAM 3, RawNIND) are not bundled. See [NOTICE](NOTICE), [ATTRIBUTION.md](ATTRIBUTION.md), and [SOURCE_SCOPE.md](SOURCE_SCOPE.md).

> **Catalog schema notice:** Opening an older `v0.8.0` library in `v0.24.0` performs a one-way catalog migration from schema `v17` to `v30`. Back up existing libraries before upgrading.

## PWDS Strike Branding & Customizations

- **Application identity:** `com.pwds.lightstrike` app ID, `LightStrike` window titles, About dialog, embedded Windows `VERSIONINFO`, and approved LightStrike icon set (`assets/branding/platform/LightStrike.{ico,icns}` and PNG sizes) plus the PWDS publisher mark (`assets/branding/PWDS-logo.png`).
- **Isolated data paths:**
  - Windows settings: `%APPDATA%\LightStrike` (override via `LIGHTSTRIKE_CONFIG_DIR`)
  - Windows cache: `%LOCALAPPDATA%\LightStrike\Cache`
  - Default library folder: `Pictures/LightStrike Library` (override via `LIGHTSTRIKE_LIBRARY`)
  - Portable mode: place `portable.txt` or `LightStrike.portable` next to `lightcraft.exe` to store data in `LightStrikeData/`.
- **Updates disabled:** Upstream auto-update checks and self-update prompts are unconditionally disabled (`LightcraftApp::disable_updates()`). Releases are distributed via [Gerbzz/LightStrike Releases](https://github.com/Gerbzz/LightStrike/releases) and managed by PWDS Strike Launcher.
- **Launcher metadata:** Canonical app metadata is published in [`strike-app.json`](strike-app.json).

## Build & Release Workflow

### Local source build

Requires Rust `1.95` or newer and the `x86_64-pc-windows-msvc` target on Windows:

```powershell
$env:LIGHTCRAFT_BUILD_CHANNEL = "stable"
$env:LIGHTCRAFT_REQUIRE_WINRES = "1"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --locked --target x86_64-pc-windows-msvc -p lightcraft -p lightcraft-cli
```

Metadata and formatting checks without compiling:

```powershell
cargo metadata --no-deps --locked
cargo fmt --all --check
```

### Automated Windows release packaging

[`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) runs on `windows-latest` on `workflow_dispatch` and on `v*` tag pushes:

1. Compiles `lightcraft.exe` (Windows GUI subsystem) and `lightcraft-cli.exe` (Console subsystem) with static CRT (`+crt-static`) and embedded LightStrike icon/version resources.
2. Verifies PE machine (`x64`), subsystem, and `ProductName = LightStrike`.
3. Packages `LightStrike-windows-x64.zip` with `portable.txt`, `strike-app.json`, licenses, and documentation.
4. Emits `build-manifest.json` (version, commit, binary names, SHA-256 checksums) and `SHA256SUMS.txt`.
5. Uploads workflow artifacts on every run and publishes a GitHub Release on `v*` tags.
