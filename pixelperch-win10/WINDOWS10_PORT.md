# PixelPerch Windows 10 + Windows 11 Port Guide

This directory (`pixelperch-win10/`) contains:
1. A **self-contained, ultra-lightweight Rust Dynamic Island & Glass Dock binary** (zero external runtime crates, static CRT linking `+crt-static`, `opt-level = "s"`, `lto = "fat"`, `strip = "symbols"`, compiling via `.github/workflows/build.yml` on `windows-latest` to a ~200–350 KB `.exe`).
2. **Drop-in Windows 10 compatibility modules & manifests** for merging back into the full 14-tab `Rover1218/PixelPerch` repository (the uploaded ingest stopped at 300k characters in `src/clipboard/store.rs`, omitting ~125 files in `src/render/`, `src/taskbar/`, `src/controls/`, `src/ui/`, `src/setup/`, etc.).

## Key Windows 10 Compatibility Fixes Applied

| Component | Windows 11 Only (Original) | Windows 10 + 11 Fix |
|---|---|---|
| `package/*/AppxManifest.xml` | `MinVersion="10.0.22000.0"` | Lowered to `MinVersion="10.0.19041.0"` (Windows 10 2004+) |
| `src/winver.rs` | Assumed Win11 DWM / Composition | Runtime `RtlGetVersion` check gating Win10 `< 22000`, `19041+`, and Win11 `22000+` |
| `src/glass.rs` | `DWMWA_SYSTEMBACKDROP_TYPE` & `DWMWA_WINDOW_CORNER_PREFERENCE` | Win10 `SetWindowCompositionAttribute` (`ACCENT_ENABLE_ACRYLICBLURBEHIND` / `BLURBEHIND`) + `CreateRoundRectRgn` |
| `src/icons.rs` | `"Segoe Fluent Icons"` | Fallback to `"Segoe MDL2 Assets"` + Win11->Win10 codepoint map |
| `src/taskbar_compat.rs` | Win11 XAML taskbar assumptions | Universal `Shell_TrayWnd` + `Shell_SecondaryTrayWnd` hide/restore + `--watchdog <pid>` |
| `.cargo/config.toml` & `Cargo.toml` | Full WinRT feature matrix | `+crt-static`, `opt-level = "s"`, `lto = "fat"`, `panic = "abort"`, `strip = "symbols"` |

## Merging into the Full `Rover1218/PixelPerch` Repo

When applying these fixes to the complete local clone of `Rover1218/PixelPerch`:
1. Replace `package/content/AppxManifest.xml` and `package/store/AppxManifest.xml` (`MinVersion="10.0.19041.0"`).
2. Add `src/winver.rs`, `src/glass.rs`, `src/icons.rs`, and `src/taskbar_compat.rs` into `src/`.
3. In `src/ui/painter.rs`: select `winver::current().icon_font` instead of hardcoded `"Segoe Fluent Icons"`, and pass glyphs through `icons::resolve_glyph(glyph, winver::current().is_win11)`.
4. In `src/render/island.rs`: if `!winver::current().is_win11`, apply `glass::apply_glass(...)` instead of Win11-only DWM corner/backdrop attributes.
5. In `src/setup/identity.rs`: skip sparse-package registration when `!winver::current().supports_sparse_package` (builds `< 19041` like Win10 1809/1903/1909) so installation and the rest of the island still succeed without notifications.
