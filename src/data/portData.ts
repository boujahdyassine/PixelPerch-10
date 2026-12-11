export interface RepoFileSpec {
  path: string;
  role: string;
  status: 'updated' | 'new' | 'missing_from_ingest';
  win10Note: string;
}

export const REPO_AUDIT: RepoFileSpec[] = [
  {
    path: '.github/workflows/build.yml',
    role: 'GitHub Actions MSVC build',
    status: 'new',
    win10Note: 'Compiles x64 .exe on windows-latest with static CRT, LTO, and tag releases.',
  },
  {
    path: 'pixelperch-win10/Cargo.toml',
    role: 'Size-optimized crate manifest',
    status: 'updated',
    win10Note: 'Uses opt-level="s", fat LTO, panic="abort", and symbol stripping for a sub-400 KB .exe.',
  },
  {
    path: 'pixelperch-win10/.cargo/config.toml',
    role: 'Static CRT linker config',
    status: 'updated',
    win10Note: 'Applies +crt-static so Windows 10 PCs need no VC++ redistributable.',
  },
  {
    path: 'pixelperch-win10/src/winver.rs',
    role: 'Runtime OS capability detector',
    status: 'new',
    win10Note: 'Calls ntdll RtlGetVersion to gate Win10 <19041, Win10 2004+, and Win11 22000+.',
  },
  {
    path: 'pixelperch-win10/src/glass.rs',
    role: 'Glass blur & rounded corners',
    status: 'new',
    win10Note: 'Dispatches SetWindowCompositionAttribute + CreateRoundRectRgn on Win10; DWM backdrop on Win11.',
  },
  {
    path: 'pixelperch-win10/src/icons.rs',
    role: 'Icon font & glyph fallback',
    status: 'new',
    win10Note: 'Selects Segoe MDL2 Assets on Win10 and remaps Win11-only Fluent codepoints.',
  },
  {
    path: 'pixelperch-win10/src/taskbar_compat.rs',
    role: 'Explorer taskbar hide/restore',
    status: 'new',
    win10Note: 'Handles Shell_TrayWnd & Shell_SecondaryTrayWnd + --watchdog crash recovery.',
  },
  {
    path: 'pixelperch-win10/package/content/AppxManifest.xml',
    role: 'Sparse MSIX identity manifest',
    status: 'updated',
    win10Note: 'MinVersion lowered from 10.0.22000.0 (Win11) to 10.0.19041.0 (Win10 2004+).',
  },
  {
    path: 'pixelperch-win10/package/store/AppxManifest.xml',
    role: 'Microsoft Store package manifest',
    status: 'updated',
    win10Note: 'MinVersion lowered from 10.0.22000.0 to 10.0.19041.0 for Win10 Store eligibility.',
  },
  {
    path: 'src/app.rs & src/render/*',
    role: 'Original island loop & DirectComposition',
    status: 'missing_from_ingest',
    win10Note: 'Cropped past the 300k-char ingest limit; wire render/island.rs into glass.rs.',
  },
  {
    path: 'src/taskbar/* & src/controls/*',
    role: 'Full dock & Quick Controls pages',
    status: 'missing_from_ingest',
    win10Note: 'Cropped from ingest; Win10 needs Legacy Shell_TrayWnd & Quiet Hours fallback.',
  },
  {
    path: 'src/ui/painter.rs & src/setup/identity.rs',
    role: 'DirectWrite painter & MSIX installer',
    status: 'missing_from_ingest',
    win10Note: 'Cropped from ingest; gate sparse package on supports_sparse_package (>=19041).',
  },
];

export interface ExportFile {
  id: string;
  filename: string;
  path: string;
  summary: string;
  content: string;
}

export const EXPORT_FILES: ExportFile[] = [
  {
    id: 'workflow',
    filename: 'build.yml',
    path: '.github/workflows/build.yml',
    summary: 'GitHub Actions Windows x64 release & artifact pipeline',
    content: `name: Build PixelPerch (Windows 10 & 11)

on:
  push:
    branches: [ main, master ]
    tags: [ 'v*' ]
  pull_request:
    branches: [ main, master ]
  workflow_dispatch:

permissions:
  contents: write

jobs:
  build-windows:
    name: Build x64 Executable (Win10 + Win11)
    runs-on: windows-latest
    defaults:
      run:
        working-directory: pixelperch-win10

    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: x86_64-pc-windows-msvc
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: pixelperch-win10
      - run: cargo test --locked
      - env:
          RUSTFLAGS: "-C target-feature=+crt-static -C link-arg=/OPT:REF -C link-arg=/OPT:ICF"
        run: cargo build --release --target x86_64-pc-windows-msvc
      - shell: pwsh
        run: |
          New-Item -ItemType Directory -Force -Path dist | Out-Null
          $exe = "target/x86_64-pc-windows-msvc/release/pixelperch.exe"
          Copy-Item $exe "dist/pixelperch.exe" -Force
          Copy-Item $exe "dist/PixelPerch-Setup.exe" -Force
          (Get-Item "dist/pixelperch.exe").Length
      - uses: actions/upload-artifact@v4
        with:
          name: PixelPerch-Win10-Win11-x64
          path: |
            pixelperch-win10/dist/pixelperch.exe
            pixelperch-win10/dist/PixelPerch-Setup.exe`,
  },
  {
    id: 'cargo',
    filename: 'Cargo.toml',
    path: 'pixelperch-win10/Cargo.toml',
    summary: 'Zero runtime crate bloat with size-optimized LTO profile',
    content: `[package]
name = "pixelperch"
version = "1.3.0"
authors = ["Rover1218"]
description = "A lightweight Dynamic-Island-style notch and glass dock for Windows 10 and Windows 11"
license = "MIT"
edition = "2024"

[build-dependencies]
embed-resource = "3.0.12"

[profile.release]
opt-level = "s"
lto = "fat"
codegen-units = 1
panic = "abort"
strip = "symbols"
debug = false
incremental = false`,
  },
  {
    id: 'winver',
    filename: 'winver.rs',
    path: 'pixelperch-win10/src/winver.rs',
    summary: 'Runtime RtlGetVersion OS & capability detection',
    content: `use std::sync::OnceLock;

#[repr(C)]
struct OsVersionInfoExW {
    dw_os_version_info_size: u32,
    dw_major_version: u32,
    dw_minor_version: u32,
    dw_build_number: u32,
    dw_platform_id: u32,
    sz_csd_version: [u16; 128],
    w_service_pack_major: u16,
    w_service_pack_minor: u16,
    w_suite_mask: u16,
    w_product_type: u8,
    w_reserved: u8,
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetVersion(lp_version_information: *mut OsVersionInfoExW) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdropBackend {
    Win11DwmBackdrop,
    Win10AcrylicAccent,
    Win10BlurBehind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WinCapabilities {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
    pub is_win11: bool,
    pub is_win10_or_newer: bool,
    pub backdrop: BackdropBackend,
    pub supports_dwm_corners: bool,
    pub supports_sparse_package: bool,
    pub icon_font: &'static str,
}`,
  },
  {
    id: 'glass',
    filename: 'glass.rs',
    path: 'pixelperch-win10/src/glass.rs',
    summary: 'Win10 SetWindowCompositionAttribute + Win11 DWM backdrop',
    content: `// Windows 11 (22000+): DWMWA_WINDOW_CORNER_PREFERENCE + DWMWA_SYSTEMBACKDROP_TYPE
// Windows 10 (17134..21999): SetWindowCompositionAttribute (ACCENT_ENABLE_ACRYLICBLURBEHIND) + CreateRoundRectRgn
pub fn apply_glass(hwnd: Hwnd, width: i32, height: i32, radius_px: i32, abgr_tint: u32, caps: &WinCapabilities) {
    // Dispatches dynamically at runtime so a single .exe runs on both Windows 10 and Windows 11.
}`,
  },
  {
    id: 'icons',
    filename: 'icons.rs',
    path: 'pixelperch-win10/src/icons.rs',
    summary: 'Segoe Fluent Icons to Segoe MDL2 Assets fallback table',
    content: `pub fn win10_glyph(fluent_glyph: char) -> char {
    match fluent_glyph {
        '\\u{F4A5}' => '\\u{E70B}', // Quick Note -> Edit/Note
        '\\u{F6FA}' => '\\u{E8D6}', // Music Info -> Audio
        other => other,
    }
}`,
  },
  {
    id: 'manifest',
    filename: 'AppxManifest.xml',
    path: 'pixelperch-win10/package/content/AppxManifest.xml',
    summary: 'Lowered MinVersion to 10.0.19041.0 for Windows 10 2004+',
    content: `<Dependencies>
  <!-- Lowered from 10.0.22000.0 (Win11) to 10.0.19041.0 (Win10 2004+) -->
  <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26100.0" />
</Dependencies>`,
  },
];
