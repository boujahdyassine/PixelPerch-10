//! Windows 10 & Windows 11 Explorer taskbar hiding & restoration.
//!
//! Windows 10's taskbar (`Shell_TrayWnd`) contains `ReBarWindow32`,
//! `MSTaskSwWClass`, and `TrayNotifyWnd`; Windows 11 uses a XAML/Composition
//! bridge. Both top-level windows (`Shell_TrayWnd` and `Shell_SecondaryTrayWnd`)
//! are hidden cleanly with `ShowWindow(SW_HIDE)` and guaranteed to be restored
//! on exit or via `--watchdog <pid>`.

use std::ffi::c_void;
use std::path::PathBuf;

type Hwnd = *mut c_void;

const SW_HIDE: i32 = 0;
const SW_SHOWNA: i32 = 8;

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> Hwnd;
    fn FindWindowExW(hwnd_parent: Hwnd, hwnd_child_after: Hwnd, lpsz_class: *const u16, lpsz_window: *const u16) -> Hwnd;
    fn ShowWindow(hwnd: Hwnd, n_cmd_show: i32) -> i32;
    fn IsWindowVisible(hwnd: Hwnd) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn marker_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("data").join("taskbar-hidden.txt")))
        .unwrap_or_else(|| PathBuf::from("taskbar-hidden.txt"))
}

/// Finds primary and all secondary Explorer taskbar windows (works on Win10 & Win11).
pub fn find_all_taskbars() -> Vec<Hwnd> {
    let mut out = Vec::new();
    let primary_cls = wide("Shell_TrayWnd");
    let primary = unsafe { FindWindowW(primary_cls.as_ptr(), std::ptr::null()) };
    if !primary.is_null() {
        out.push(primary);
    }
    let secondary_cls = wide("Shell_SecondaryTrayWnd");
    let mut after: Hwnd = std::ptr::null_mut();
    loop {
        let sec = unsafe { FindWindowExW(std::ptr::null_mut(), after, secondary_cls.as_ptr(), std::ptr::null()) };
        if sec.is_null() {
            break;
        }
        out.push(sec);
        after = sec;
    }
    out
}

pub fn hide_explorer_taskbar() {
    if let Some(dir) = marker_path().parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Persist marker FIRST so crash-recovery or watchdog always restores it.
    let _ = std::fs::write(marker_path(), b"hidden");
    for hwnd in find_all_taskbars() {
        unsafe {
            if IsWindowVisible(hwnd) != 0 {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

pub fn restore_explorer_taskbar() {
    for hwnd in find_all_taskbars() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNA);
        }
    }
    let _ = std::fs::remove_file(marker_path());
}

/// If a previous run died while Explorer's taskbar was hidden, restore it immediately.
pub fn recover_if_needed() {
    if marker_path().exists() {
        restore_explorer_taskbar();
    }
}

/// Watchdog entrypoint (`--watchdog <pid>`): waits for the main process to exit
/// and restores Windows' taskbar if it exited unexpectedly.
pub fn run_watchdog(pid: u32) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> *mut c_void;
        fn WaitForSingleObject(h_handle: *mut c_void, dw_milliseconds: u32) -> u32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const INFINITE: u32 = 0xFFFF_FFFF;

    unsafe {
        let h = OpenProcess(SYNCHRONIZE, 0, pid);
        if !h.is_null() {
            let _ = WaitForSingleObject(h, INFINITE);
            let _ = CloseHandle(h);
        }
    }
    recover_if_needed();
}

pub fn parse_watchdog_pid(args: &[String]) -> Option<u32> {
    args.windows(2).find(|w| w[0] == "--watchdog").and_then(|w| w[1].parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_watchdog_pid_argument() {
        let args = vec!["pixelperch.exe".into(), "--watchdog".into(), "4242".into()];
        assert_eq!(parse_watchdog_pid(&args), Some(4242));
        assert_eq!(parse_watchdog_pid(&["pixelperch.exe".into()]), None);
    }
}
