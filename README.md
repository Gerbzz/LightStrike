<p align="center">
  <img src="assets/branding/LightStrike-logo.svg" alt="LightStrike product logo" width="128" height="128">
</p>

<p align="center">
  <img src="assets/branding/PWDS-logo.png" alt="PWDS publisher mark" width="120">
</p>
<p align="center"><strong>Published by PWDS</strong></p>

<h1 align="center">LightStrike</h1>

**An open-source photo library and non-destructive raw developer built in Rust.** Organize photographs, refine them with persistent adjustments, and export from a native desktop application, web host, or CLI.

**Status:** Alpha (`v0.24.0` Craft-backed modernization on `upgrade/craft-20261225`). Source builds only; no public installer or release yet.

> **Catalog upgrade warning:** Upgrading from the earlier `v0.8.0` foundation to `v0.24.0` upgrades catalog files from schema `v17` to `v30` (one-way). Back up any existing photo library folder before opening it.

## Rust direction and upstream foundation

- **Foundation:** Upgraded onto [LightCraft `v0.24.0`](https://github.com/storytold/lightcraft) (commit `d6ba0821586b532c9197f28137a756d437dc9597`, +9,526 commits ahead of the prior `0da998f2` snapshot), built on Rust 2024 (`rust-version = "1.95"`), `egui 0.37`, `wgpu 30`, `craft-libs`, `lightcraft-film`, and `lightcraft-wincolor`.
- **LightStrike identity:** Uses `%APPDATA%\LightStrike` for settings (`LIGHTSTRIKE_CONFIG_DIR` override), `Pictures/LightStrike Library` by default (`LIGHTSTRIKE_LIBRARY` override), `com.pwds.lightstrike` app ID, approved LightStrike vector/ICO/ICNS icons, and disables all upstream ArtCraft auto-update checks (`disable_updates()`).
- **Details:** See [PROJECT.md](PROJECT.md), [SOURCE_SCOPE.md](SOURCE_SCOPE.md), [ATTRIBUTION.md](ATTRIBUTION.md), and [docs/LIGHTSTRIKE_STATUS.md](docs/LIGHTSTRIKE_STATUS.md).

![LightStrike native editor with a repository-generated synthetic fixture](docs/images/lightstrike-native-editor-windows2025-20261023.png)

*Historical 1024×768 native capture from the `v0.8.0` baseline ([run 40019671051](https://github.com/Gerbzz/LightStrike/actions/runs/40019671051), [provenance](docs/images/lightstrike-native-editor-windows2025-20261023.provenance.json)). Fresh `v0.24.0` Windows native captures are pending CI/local unsigned binary clearance.*

## Build from source

Requires Rust 1.95 or newer and platform graphics/windowing dependencies:

```sh
git clone -c core.autocrlf=false https://github.com/Gerbzz/LightStrike.git
cd LightStrike
cargo check --locked
cargo build --locked --no-default-features -p lightcraft -p lightcraft-cli
cargo run --locked --no-default-features -p lightcraft
```

## Credits and licenses

- Upstream LightCraft source (`d6ba0821586b532c9197f28137a756d437dc9597`) is licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), except `crates/segment` which is Apache-2.0 only.
- See [NOTICE](NOTICE), [ATTRIBUTION.md](ATTRIBUTION.md), and [assets/ATTRIBUTION.md](assets/ATTRIBUTION.md) for full third-party notices.
- LightStrike is published by PWDS. The PWDS company mark in `assets/branding/PWDS-logo.png` has separate terms in [assets/branding/LICENSE-brand.txt](assets/branding/LICENSE-brand.txt). LightStrike is independent of and not endorsed by ArtCraft.
