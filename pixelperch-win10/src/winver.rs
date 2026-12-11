//! Runtime Windows 10 & Windows 11 capability detection via `RtlGetVersion`.
//! Avoids manifest-version spoofing and selects safe fallback paths on Win10.

use std::sync::OnceLock;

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
    /// Windows 11 (22000+): DWMWA_SYSTEMBACKDROP_TYPE (Transient/Acrylic) + DWM rounded corners.
    Win11DwmBackdrop,
    /// Windows 10 1803+ (17134..21999): SetWindowCompositionAttribute Acrylic + region clip.
    Win10AcrylicAccent,
    /// Windows 10 pre-1803 / fallback: SetWindowCompositionAttribute BlurBehind.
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
}

impl WinCapabilities {
    pub fn for_build(major: u32, minor: u32, build: u32) -> Self {
        let is_win10_or_newer = major >= 10;
        let is_win11 = major > 10 || (major == 10 && build >= 22000);
        let backdrop = if is_win11 {
            BackdropBackend::Win11DwmBackdrop
        } else if major == 10 && build >= 17134 {
            BackdropBackend::Win10AcrylicAccent
        } else {
            BackdropBackend::Win10BlurBehind
        };
        let icon_font = if is_win11 { "Segoe Fluent Icons" } else { "Segoe MDL2 Assets" };
        Self {
            major,
            minor,
            build,
            is_win11,
            is_win10_or_newer,
            backdrop,
            supports_dwm_corners: is_win11,
            // Sparse MSIX external content requires Windows 10 2004 (Build 19041+).
            supports_sparse_package: major > 10 || (major == 10 && build >= 19041),
            icon_font,
        }
    }
}

pub fn current() -> &'static WinCapabilities {
    static CAPS: OnceLock<WinCapabilities> = OnceLock::new();
    CAPS.get_or_init(|| {
        let mut info = OsVersionInfoExW {
            dw_os_version_info_size: size_of::<OsVersionInfoExW>() as u32,
            dw_major_version: 0,
            dw_minor_version: 0,
            dw_build_number: 0,
            dw_platform_id: 0,
            sz_csd_version: [0; 128],
            w_service_pack_major: 0,
            w_service_pack_minor: 0,
            w_suite_mask: 0,
            w_product_type: 0,
            w_reserved: 0,
        };
        let status = unsafe { RtlGetVersion(&mut info) };
        if status == 0 && info.dw_major_version > 0 {
            WinCapabilities::for_build(info.dw_major_version, info.dw_minor_version, info.dw_build_number)
        } else {
            // Safe baseline if RtlGetVersion fails.
            WinCapabilities::for_build(10, 0, 19045)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_windows_10_1909_without_sparse_package() {
        let c = WinCapabilities::for_build(10, 0, 18363);
        assert!(!c.is_win11);
        assert!(c.is_win10_or_newer);
        assert_eq!(c.backdrop, BackdropBackend::Win10AcrylicAccent);
        assert!(!c.supports_dwm_corners);
        assert!(!c.supports_sparse_package);
        assert_eq!(c.icon_font, "Segoe MDL2 Assets");
    }

    #[test]
    fn detects_windows_10_22h2_with_acrylic_and_sparse_package() {
        let c = WinCapabilities::for_build(10, 0, 19045);
        assert!(!c.is_win11);
        assert_eq!(c.backdrop, BackdropBackend::Win10AcrylicAccent);
        assert!(c.supports_sparse_package);
        assert_eq!(c.icon_font, "Segoe MDL2 Assets");
    }

    #[test]
    fn detects_windows_11_with_fluent_icons_and_dwm_backdrop() {
        let c = WinCapabilities::for_build(10, 0, 22631);
        assert!(c.is_win11);
        assert_eq!(c.backdrop, BackdropBackend::Win11DwmBackdrop);
        assert!(c.supports_dwm_corners);
        assert!(c.supports_sparse_package);
        assert_eq!(c.icon_font, "Segoe Fluent Icons");
    }
}
