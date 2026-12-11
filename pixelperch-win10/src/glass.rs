//! Unified Windows 10 & Windows 11 glass backdrop and rounded-corner layer.
//!
//! - Windows 11 (22000+): DwmSetWindowAttribute (DWMWA_WINDOW_CORNER_PREFERENCE,
//!   DWMWA_SYSTEMBACKDROP_TYPE) + DwmExtendFrameIntoClientArea.
//! - Windows 10 (17134..21999): SetWindowCompositionAttribute with
//!   ACCENT_ENABLE_ACRYLICBLURBEHIND / BLURBEHIND + CreateRoundRectRgn clip.

use std::ffi::c_void;

use crate::winver::{BackdropBackend, WinCapabilities};

type Hwnd = *mut c_void;
type Hrgn = *mut c_void;
type Hmodule = *mut c_void;

const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
const DWMWCP_ROUND: u32 = 2;
const DWMSBT_TRANSIENTWINDOW: u32 = 3;

const WCA_ACCENT_POLICY: u32 = 19;
const ACCENT_ENABLE_BLURBEHIND: u32 = 3;
const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;

#[repr(C)]
struct Margins {
    cx_left_width: i32,
    cx_right_width: i32,
    cy_top_height: i32,
    cy_bottom_height: i32,
}

#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32, // ABGR
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

type SetWindowCompositionAttributeFn =
    unsafe extern "system" fn(hwnd: Hwnd, data: *mut WindowCompositionAttribData) -> i32;

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(hwnd: Hwnd, dw_attribute: u32, pv_attribute: *const c_void, cb_attribute: u32) -> i32;
    fn DwmExtendFrameIntoClientArea(hwnd: Hwnd, p_mar_inset: *const Margins) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> Hrgn;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetWindowRgn(hwnd: Hwnd, hrgn: Hrgn, b_redraw: i32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleA(lp_module_name: *const u8) -> Hmodule;
    fn GetProcAddress(h_module: Hmodule, lp_proc_name: *const u8) -> *const c_void;
}

/// Applies glass blur and rounded corners appropriate for the running Windows version.
/// `abgr_tint` is packed `0xAABBGGRR` (e.g. `0xB81E1C1C` for dark frosted glass).
pub fn apply_glass(hwnd: Hwnd, width: i32, height: i32, radius_px: i32, abgr_tint: u32, caps: &WinCapabilities) {
    unsafe {
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            size_of::<i32>() as u32,
        );

        let margins = Margins { cx_left_width: -1, cx_right_width: -1, cy_top_height: -1, cy_bottom_height: -1 };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

        match caps.backdrop {
            BackdropBackend::Win11DwmBackdrop => {
                let corner = DWMWCP_ROUND;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    (&raw const corner).cast(),
                    size_of::<u32>() as u32,
                );
                let backdrop = DWMSBT_TRANSIENTWINDOW;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_SYSTEMBACKDROP_TYPE,
                    (&raw const backdrop).cast(),
                    size_of::<u32>() as u32,
                );
                // Clear any prior GDI clip region on Win11 so DWM shadows stay smooth.
                let _ = SetWindowRgn(hwnd, std::ptr::null_mut(), 1);
            }
            BackdropBackend::Win10AcrylicAccent | BackdropBackend::Win10BlurBehind => {
                let state = if caps.backdrop == BackdropBackend::Win10AcrylicAccent {
                    ACCENT_ENABLE_ACRYLICBLURBEHIND
                } else {
                    ACCENT_ENABLE_BLURBEHIND
                };
                apply_win10_accent(hwnd, state, abgr_tint);
                apply_round_region(hwnd, width, height, radius_px);
            }
        }
    }
}

/// Clips a Windows 10 window to a rounded pill/card shape cleanly.
pub fn apply_round_region(hwnd: Hwnd, width: i32, height: i32, radius_px: i32) {
    if width <= 0 || height <= 0 {
        return;
    }
    let d = (radius_px * 2).max(2);
    unsafe {
        let rgn = CreateRoundRectRgn(0, 0, width + 1, height + 1, d, d);
        if !rgn.is_null() {
            // SetWindowRgn takes ownership of rgn on success.
            let _ = SetWindowRgn(hwnd, rgn, 1);
        }
    }
}

unsafe fn apply_win10_accent(hwnd: Hwnd, accent_state: u32, abgr_tint: u32) {
    unsafe {
        let user32 = GetModuleHandleA(b"user32.dll\0".as_ptr());
        if user32.is_null() {
            return;
        }
        let proc_ptr = GetProcAddress(user32, b"SetWindowCompositionAttribute\0".as_ptr());
        if proc_ptr.is_null() {
            return;
        }
        let set_wca: SetWindowCompositionAttributeFn = std::mem::transmute(proc_ptr);
        let mut policy = AccentPolicy {
            accent_state,
            accent_flags: 2, // Draw all borders cleanly
            gradient_color: abgr_tint,
            animation_id: 0,
        };
        let mut data = WindowCompositionAttribData {
            attrib: WCA_ACCENT_POLICY,
            pv_data: (&raw mut policy).cast(),
            cb_data: size_of::<AccentPolicy>(),
        };
        let _ = set_wca(hwnd, &mut data);
    }
}

/// Packs RGBA bytes into Windows `ACCENT_POLICY` `0xAABBGGRR` format.
pub const fn pack_abgr(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((a as u32) << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abgr_packing_orders_channels_for_win10_acrylic() {
        assert_eq!(pack_abgr(0x1C, 0x20, 0x28, 0xC0), 0xC028_201C);
    }
}
