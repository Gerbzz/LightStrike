<p align="center">
  <a href="https://gerbzz.github.io/LightStrike/"><strong>LightStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/LightStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/LightStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/LightStrike/"><img src="assets/branding/LightStrike-logo.png" width="112" height="112" alt="LightStrike logo" /></a>
</p>

<h1 align="center">LightStrike</h1>

<p align="center">
  <strong>An open-source photo library manager and non-destructive RAW developer built in pure Rust.</strong>
</p>

<p align="center">
  Native Rust &nbsp; · &nbsp; Windows x64 (<code>egui</code> + <code>wgpu</code>) &nbsp; · &nbsp; <a href="LICENSE-MIT">MIT</a> / <a href="LICENSE-APACHE">Apache-2.0</a> &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/LightStrike/actions/workflows/release-windows.yml">Windows releases</a> &nbsp; · &nbsp; <a href="ATTRIBUTION.md">Attribution</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/LightStrike/"><img src="docs/assets/lightstrike-develop.jpg" width="100%" alt="LightStrike non-destructive RAW and tone editor workspace" /></a>
</p>

<p align="center">
  <img src="docs/assets/lightstrike-overview.svg" width="100%" alt="Organize local photo libraries, develop RAW images non-destructively, and export cleanly." />
</p>

## Quick start

1. Download [`LightStrike-windows-x64.zip`](https://github.com/Gerbzz/LightStrike/releases/latest), verify its SHA-256 against `SHA256SUMS.txt` or `build-manifest.json`, extract it, and run **`lightcraft.exe`**.
2. **Portable or isolated storage:** keep the bundled `portable.txt` next to `lightcraft.exe` to store settings in `LightStrikeData/`, or remove it to use `%APPDATA%\LightStrike` (`LIGHTSTRIKE_CONFIG_DIR` override) and `Pictures/LightStrike Library` (`LIGHTSTRIKE_LIBRARY` override).
3. **Import or start developing:** open folders of camera RAWs (`DNG`, `CR2`, `CR3`, `ARW`, `NEF`, `RAF` incl. X-Trans, `RW2`, `RWL`, `PEF`, `ORF`) or standard images (`JPEG`, `PNG`, `TIFF`, `WebP`, `PSD`, `JPEG XL`), or import existing Lightroom Classic `.lrcat` catalogs and `XMP` sidecars.
4. **Automate headlessly:** run **`lightcraft-cli.exe`** for batch RAW rendering, HDR/panorama merges, camera calibration, or stdio JSON-RPC MCP workflows.

> **Catalog upgrade warning:** Upgrading from the earlier `v0.8.0` foundation to `v0.24.0` performs a one-way catalog schema migration from `v17` to `v30`. Back up any existing photo library folder before opening it.

## Inside the workspace

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/lightstrike-library.jpg"><img src="docs/assets/lightstrike-library.jpg" width="100%" alt="LightStrike photo library grid, albums, star ratings, flags, and live tone curve" /></a>
      <br/><strong>Local photo library &amp; journaled catalog</strong><br/>
      Organize albums, smart albums, stacks, ratings, flags, and keywords backed by an append-only crash-safe journal.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/lightstrike-masking.jpg"><img src="docs/assets/lightstrike-masking.jpg" width="100%" alt="LightStrike local masking workspace with radial gradient, sky mask, and local tone sliders" /></a>
      <br/><strong>Layered local masks &amp; optional SAM 3</strong><br/>
      Combine linear, radial, brush, luminance, and color-range masks with optional pure-Rust concept selection (model weights are never bundled).
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/lightstrike-presets-color.jpg"><img src="docs/assets/lightstrike-presets-color.jpg" width="100%" alt="LightStrike presets browser, RGB histogram, and Color Mixer HSL panel" /></a>
      <br/><strong>Presets, film negatives &amp; Color Mixer</strong><br/>
      Apply non-destructive B&amp;W, color, and film looks, convert scanned film negatives in density space, and dial in per-hue HSL channels.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/lightstrike-grading.jpg"><img src="docs/assets/lightstrike-grading.jpg" width="100%" alt="LightStrike three-way color grading wheels for Shadows, Midtones, and Highlights" /></a>
      <br/><strong>Three-way color grading &amp; display ICC</strong><br/>
      Balance shadows, midtones, and highlights on dedicated color wheels with <code>wgpu</code> DX12/Vulkan acceleration, CPU fallback, and monitor ICC color management.
    </td>
  </tr>
</table>

**LightStrike identity & privacy:** Uses `com.pwds.lightstrike` app identity, isolated `%APPDATA%\LightStrike` settings, approved LightStrike vector/ICO/ICNS artwork, and unconditionally disables all upstream auto-update checks (`LightcraftApp::disable_updates()`). See [PROJECT.md](PROJECT.md), [SOURCE_SCOPE.md](SOURCE_SCOPE.md), [SECURITY.md](SECURITY.md), and [docs/LIGHTSTRIKE_STATUS.md](docs/LIGHTSTRIKE_STATUS.md).

## Development

<details>
<summary><strong>Workspace guide</strong> · Core crates and three application hosts</summary>

| Package | What it does |
| --- | --- |
| [`apps/lightcraft`](apps/lightcraft) | Native desktop GUI (`lightcraft.exe`) built on `eframe` / `egui 0.37` and `wgpu 30` (DX12, Vulkan, Metal, CPU fallback). |
| [`apps/lightcraft-cli`](apps/lightcraft-cli) | Headless CLI (`lightcraft-cli.exe`) for batch RAW rendering, HDR/panorama merges, calibration, snapshots, and MCP. |
| [`apps/lightcraft-web`](apps/lightcraft-web) | WebAssembly browser host built with `cargo xtask web`. |
| [`crates/raw`](crates/raw) & [`crates/codecs`](crates/codecs) | Pure-Rust RAW decoders, demosaicing, DNG color matrices, ICC linear decoding, HDR gain maps, and export encoders (`JPEG`, `PNG`, `TIFF`, `PSD`, `WebP`, `AVIF`, `JXL`, `DNG`). |
| [`crates/pipeline`](crates/pipeline) & [`crates/gpu`](crates/gpu) | Resolution-independent scene-referred float develop pipeline (CPU oracle) and `wgpu` WGSL compute twin. |
| [`crates/develop`](crates/develop), [`crates/color`](crates/color), [`crates/film`](crates/film) | Non-destructive edit model, XMP `crs:` sidecars, color grading, Windows display ICC (`wincolor`), and film-negative conversion. |
| [`crates/segment`](crates/segment), [`crates/denoise`](crates/denoise), [`crates/inpaint`](crates/inpaint), [`crates/merge`](crates/merge) | Local masking & optional SAM 3 segmentation (`Apache-2.0`), AI denoise, PatchMatch spot removal, and HDR/panorama merge. |
| [`crates/catalog`](crates/catalog), [`crates/engine`](crates/engine), [`crates/ui-egui`](crates/ui-egui), [`crates/mcp`](crates/mcp) | Journaled photo library, Lightroom `.lrcat` import, command registry, preview cache, egui darkroom UI, and stdio MCP server. |

</details>

<details>
<summary><strong>Build and verify on Windows</strong></summary>

Requires Rust `1.95` or newer and the `x86_64-pc-windows-msvc` target (see [PROJECT.md](PROJECT.md) and [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml)):

```powershell
cargo metadata --no-deps --locked
cargo fmt --all --check
$env:LIGHTCRAFT_BUILD_CHANNEL = "stable"
$env:LIGHTCRAFT_REQUIRE_WINRES = "1"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --locked --target x86_64-pc-windows-msvc -p lightcraft -p lightcraft-cli
```

Verify a downloaded Windows release archive against `SHA256SUMS.txt`:

```powershell
Get-FileHash .\LightStrike-windows-x64.zip -Algorithm SHA256
```

</details>

## Upstream foundation, credits, and licenses

- **Upstream foundation:** Independent source-based fork of [LightCraft `v0.24.0`](https://github.com/storytold/lightcraft) (commit `d6ba0821586b532c9197f28137a756d437dc9597`, Rust 2024, `rust-version = "1.95"`, `egui 0.37`, `wgpu 30`, `craft-libs`).
- **Software licenses:** Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), except [`crates/segment`](crates/segment) which is **Apache-2.0 only**. Optional AI model weights (SAM 3, RawNIND) are never bundled.
- **Third-party notices & sample imagery:** See [NOTICE](NOTICE), [ATTRIBUTION.md](ATTRIBUTION.md), and [assets/ATTRIBUTION.md](assets/ATTRIBUTION.md) (including public-domain photographs by Ansel Adams, Dorothea Lange, and NASA shown in workspace screenshots).
- **Publisher & brand:** LightStrike is published by **ProWebDevSolutions (PWDS, `@Gerbzz`)** and is independent of and not endorsed by ArtCraft. The PWDS company mark in `assets/branding/PWDS-logo.png` has separate terms in [assets/branding/LICENSE-brand.txt](assets/branding/LICENSE-brand.txt).
- **Release builds & signing:** Official Windows x64 packages are built on GitHub-hosted runners via [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) with `SHA256SUMS.txt` and `build-manifest.json` release manifests and Strike Suite signing verification (Azure Artifact Signing / [SignPath.io](https://signpath.io) & [SignPath Foundation](https://signpath.org)).
