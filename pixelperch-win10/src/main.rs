#![windows_subsystem = "windows"]

mod glass;
mod icons;
mod layout;
mod taskbar_compat;
mod winver;

use std::cell::RefCell;
use std::ffi::c_void;

use layout::{IslandState, RectI, dock_rect, island_rect};

type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type Hdc = *mut c_void;
type Hicon = *mut c_void;
type Hcursor = *mut c_void;
type Hbrush = *mut c_void;
type Hmenu = *mut c_void;
type Hfont = *mut c_void;
type Hgdiobj = *mut c_void;

const WS_POPUP: u32 = 0x8000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_TIMER: u32 = 0x0113;
const WM_COMMAND: u32 = 0x0111;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_APP: u32 = 0x8000;
const WM_TRAY: u32 = WM_APP + 3;

const SW_HIDE: i32 = 0;
const SW_SHOWNA: i32 = 8;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_NOZORDER: u32 = 0x0004;
const HWND_TOPMOST: Hwnd = (-1isize) as Hwnd;

const TIMER_CLOCK: usize = 1;
const TIMER_HOVER_CLOSE: usize = 2;

const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const ERROR_ALREADY_EXISTS: u32 = 183;

const TME_LEAVE: u32 = 0x0000_0002;
const TRANSPARENT: i32 = 1;
const DT_CENTER: u32 = 0x01;
const DT_VCENTER: u32 = 0x04;
const DT_SINGLELINE: u32 = 0x20;
const DT_LEFT: u32 = 0x00;

const NIM_ADD: u32 = 0x0000_0000;
const NIM_DELETE: u32 = 0x0000_0002;
const NIF_MESSAGE: u32 = 0x0000_0001;
const NIF_ICON: u32 = 0x0000_0002;
const NIF_TIP: u32 = 0x0000_0004;

const MF_STRING: u32 = 0x0000_0000;
const MF_CHECKED: u32 = 0x0000_0008;
const MF_SEPARATOR: u32 = 0x0000_0800;
const TPM_RIGHTALIGN: u32 = 0x0008;
const TPM_BOTTOMALIGN: u32 = 0x0020;

const CMD_TOGGLE_DOCK: usize = 1001;
const CMD_TOGGLE_HIDE_TASKBAR: usize = 1002;
const CMD_QUIT: usize = 1099;

const IDC_ARROW: *const u16 = 32512usize as *const u16;
const IDI_APPLICATION: *const u16 = 32512usize as *const u16;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: Point,
}

#[repr(C)]
struct WndClassExW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: Hicon,
    h_cursor: Hcursor,
    hbr_background: Hbrush,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: Hicon,
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    f_erase: i32,
    rc_paint: Rect,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct TrackMouseEventStruct {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: Hwnd,
    dw_hover_time: u32,
}

#[repr(C)]
struct SystemTime {
    w_year: u16,
    w_month: u16,
    w_day_of_week: u16,
    w_day: u16,
    w_hour: u16,
    w_minute: u16,
    w_second: u16,
    w_milliseconds: u16,
}

#[repr(C)]
struct NotifyIconDataW {
    cb_size: u32,
    hwnd: Hwnd,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: Hicon,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_timeout_or_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: [u8; 16],
    h_balloon_icon: Hicon,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
    fn CreateMutexW(lp_mutex_attributes: *const c_void, b_initial_owner: i32, lp_name: *const u16) -> *mut c_void;
    fn GetLastError() -> u32;
    fn GetLocalTime(lp_system_time: *mut SystemTime);
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(lp_wnd_class: *const WndClassExW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        hwnd_parent: Hwnd,
        h_menu: Hmenu,
        h_instance: Hinstance,
        lp_param: *const c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn GetMessageW(lp_msg: *mut Msg, hwnd: Hwnd, w_msg_filter_min: u32, w_msg_filter_max: u32) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    fn PostQuitMessage(n_exit_code: i32);
    fn ShowWindow(hwnd: Hwnd, n_cmd_show: i32) -> i32;
    fn SetWindowPos(hwnd: Hwnd, hwnd_insert_after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, u_flags: u32) -> i32;
    fn InvalidateRect(hwnd: Hwnd, lp_rect: *const Rect, b_erase: i32) -> i32;
    fn BeginPaint(hwnd: Hwnd, lp_paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, lp_paint: *const PaintStruct) -> i32;
    fn FillRect(hdc: Hdc, lprc: *const Rect, hbr: Hbrush) -> i32;
    fn DrawTextW(hdc: Hdc, lpch_text: *const u16, cch_text: i32, lprc: *mut Rect, format: u32) -> i32;
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn GetDpiForSystem() -> u32;
    fn LoadCursorW(h_instance: Hinstance, lp_cursor_name: *const u16) -> Hcursor;
    fn LoadIconW(h_instance: Hinstance, lp_icon_name: *const u16) -> Hicon;
    fn SetTimer(hwnd: Hwnd, n_id_event: usize, u_elapse: u32, lp_timer_func: *const c_void) -> usize;
    fn KillTimer(hwnd: Hwnd, u_id_event: usize) -> i32;
    fn TrackMouseEvent(lp_event_track: *mut TrackMouseEventStruct) -> i32;
    fn GetCursorPos(lp_point: *mut Point) -> i32;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn CreatePopupMenu() -> Hmenu;
    fn AppendMenuW(h_menu: Hmenu, u_flags: u32, u_id_new_item: usize, lp_new_item: *const u16) -> i32;
    fn TrackPopupMenu(h_menu: Hmenu, u_flags: u32, x: i32, y: i32, n_reserved: i32, hwnd: Hwnd, prc_rect: *const Rect) -> i32;
    fn DestroyMenu(h_menu: Hmenu) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateSolidBrush(color: u32) -> Hbrush;
    fn DeleteObject(ho: Hgdiobj) -> i32;
    fn SelectObject(hdc: Hdc, h: Hgdiobj) -> Hgdiobj;
    fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    fn SetTextColor(hdc: Hdc, color: u32) -> u32;
    fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: u32,
        b_underline: u32,
        b_strike_out: u32,
        i_char_set: u32,
        i_out_precision: u32,
        i_clip_precision: u32,
        i_quality: u32,
        i_pitch_and_family: u32,
        psz_face_name: *const u16,
    ) -> Hfont;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NotifyIconDataW) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Music,
    Calendar,
    Notes,
    Clipboard,
    Controls,
}

impl Tab {
    const ALL: [Tab; 5] = [Tab::Music, Tab::Calendar, Tab::Notes, Tab::Clipboard, Tab::Controls];

    fn title(self) -> &'static str {
        match self {
            Tab::Music => "Music",
            Tab::Calendar => "Calendar",
            Tab::Notes => "Notes",
            Tab::Clipboard => "Clipboard",
            Tab::Controls => "Controls",
        }
    }

    fn glyph(self, is_win11: bool) -> char {
        let fluent = match self {
            Tab::Music => '\u{F6FA}',
            Tab::Calendar => '\u{E787}',
            Tab::Notes => '\u{F4A5}',
            Tab::Clipboard => '\u{E77F}',
            Tab::Controls => '\u{E713}',
        };
        icons::resolve_glyph(fluent, is_win11)
    }
}

struct AppState {
    island_hwnd: Hwnd,
    dock_hwnd: Hwnd,
    state: IslandState,
    active_tab: Tab,
    dock_enabled: bool,
    hide_win_taskbar: bool,
    screen_w: i32,
    screen_h: i32,
    scale: f32,
    tracking_mouse: bool,
}

impl AppState {
    fn new() -> Self {
        Self {
            island_hwnd: std::ptr::null_mut(),
            dock_hwnd: std::ptr::null_mut(),
            state: IslandState::Collapsed,
            active_tab: Tab::Music,
            dock_enabled: false,
            hide_win_taskbar: false,
            screen_w: 1920,
            screen_h: 1080,
            scale: 1.0,
            tracking_mouse: false,
        }
    }
}

thread_local! {
    static APP: RefCell<AppState> = RefCell::new(AppState::new());
}

fn current_island_rect() -> RectI {
    APP.with(|a| {
        let s = a.borrow();
        island_rect(s.screen_w, 0, s.scale, s.state, true)
    })
}

fn reposition_island() {
    let caps = winver::current();
    let (hwnd, r, radius) = APP.with(|a| {
        let s = a.borrow();
        let r = island_rect(s.screen_w, 0, s.scale, s.state, true);
        let rad = match s.state {
            IslandState::Slim => 3.0,
            IslandState::Collapsed => 16.0,
            IslandState::Expanded => 24.0,
        };
        (s.island_hwnd, r, (rad * s.scale).round() as i32)
    });
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = SetWindowPos(hwnd, HWND_TOPMOST, r.left, r.top, r.width(), r.height(), SWP_NOACTIVATE);
        glass::apply_glass(hwnd, r.width(), r.height(), radius, glass::pack_abgr(24, 24, 28, 210), caps);
        let _ = InvalidateRect(hwnd, std::ptr::null(), 1);
    }
}

fn update_dock_visibility() {
    let caps = winver::current();
    let (dock_hwnd, enabled, hide_tb, sw, sh, scale) = APP.with(|a| {
        let s = a.borrow();
        (s.dock_hwnd, s.dock_enabled, s.hide_win_taskbar, s.screen_w, s.screen_h, s.scale)
    });
    if hide_tb && enabled {
        taskbar_compat::hide_explorer_taskbar();
    } else {
        taskbar_compat::restore_explorer_taskbar();
    }
    if dock_hwnd.is_null() {
        return;
    }
    unsafe {
        if enabled {
            let r = dock_rect(sw, sh, scale, 6);
            let _ = SetWindowPos(dock_hwnd, HWND_TOPMOST, r.left, r.top, r.width(), r.height(), SWP_NOACTIVATE);
            glass::apply_glass(dock_hwnd, r.width(), r.height(), (16.0 * scale).round() as i32, glass::pack_abgr(24, 24, 28, 200), caps);
            let _ = ShowWindow(dock_hwnd, SW_SHOWNA);
            let _ = InvalidateRect(dock_hwnd, std::ptr::null(), 1);
        } else {
            let _ = ShowWindow(dock_hwnd, SW_HIDE);
        }
    }
}

fn time_string() -> String {
    let mut st = SystemTime {
        w_year: 0,
        w_month: 0,
        w_day_of_week: 0,
        w_day: 0,
        w_hour: 0,
        w_minute: 0,
        w_second: 0,
        w_milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut st) };
    format!("{:02}:{:02}", st.w_hour, st.w_minute)
}

unsafe fn draw_text_line(hdc: Hdc, text: &str, mut rect: Rect, font_name: &str, px_size: i32, weight: i32, rgb: u32, flags: u32) {
    unsafe {
        let face = wide(font_name);
        let font = CreateFontW(-px_size, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
        let old = SelectObject(hdc, font);
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, rgb);
        let w = wide(text);
        let _ = DrawTextW(hdc, w.as_ptr(), -1, &mut rect, flags);
        SelectObject(hdc, old);
        DeleteObject(font);
    }
}

unsafe fn paint_island(hwnd: Hwnd) {
    unsafe {
        let mut ps = std::mem::zeroed::<PaintStruct>();
        let hdc = BeginPaint(hwnd, &mut ps);
        let caps = winver::current();
        let (state, tab, scale) = APP.with(|a| {
            let s = a.borrow();
            (s.state, s.active_tab, s.scale)
        });
        let r = current_island_rect();
        let full = Rect { left: 0, top: 0, right: r.width(), bottom: r.height() };
        let bg = CreateSolidBrush(0x001C_1818);
        FillRect(hdc, &full, bg);
        DeleteObject(bg);

        match state {
            IslandState::Slim => {}
            IslandState::Collapsed => {
                let time = time_string();
                let icon = icons::resolve_glyph('\u{E8D6}', caps.is_win11);
                let mut glyph_buf = [0u8; 4];
                let glyph_str = icon.encode_utf8(&mut glyph_buf);
                let pad = (14.0 * scale).round() as i32;
                draw_text_line(
                    hdc,
                    glyph_str,
                    Rect { left: pad, top: 0, right: pad + (24.0 * scale) as i32, bottom: r.height() },
                    caps.icon_font,
                    (14.0 * scale).round() as i32,
                    400,
                    0x00EA_E42B,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                draw_text_line(
                    hdc,
                    &time,
                    Rect { left: 0, top: 0, right: r.width() - pad, bottom: r.height() },
                    "Segoe UI",
                    (13.0 * scale).round() as i32,
                    600,
                    0x00F5_F5F7,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
            }
            IslandState::Expanded => {
                let pad = (18.0 * scale).round() as i32;
                let tab_h = (36.0 * scale).round() as i32;
                let tab_w = (r.width() - pad * 2) / Tab::ALL.len() as i32;
                for (i, t) in Tab::ALL.iter().enumerate() {
                    let x0 = pad + i as i32 * tab_w;
                    let tr = Rect { left: x0, top: (10.0 * scale) as i32, right: x0 + tab_w, bottom: (10.0 * scale) as i32 + tab_h };
                    let color = if *t == tab { 0x00FF_FFFF } else { 0x009E_9AA0 };
                    draw_text_line(hdc, t.title(), tr, "Segoe UI", (12.0 * scale).round() as i32, 600, color, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                }
                let os_label = if caps.is_win11 {
                    format!("Windows 11 (Build {}) · Fluent Icons · DWM Acrylic", caps.build)
                } else {
                    format!("Windows 10 (Build {}) · MDL2 Assets · WCA Acrylic", caps.build)
                };
                let body = Rect {
                    left: pad,
                    top: (64.0 * scale).round() as i32,
                    right: r.width() - pad,
                    bottom: (110.0 * scale).round() as i32,
                };
                let mut glyph_buf = [0u8; 4];
                let glyph_str = tab.glyph(caps.is_win11).encode_utf8(&mut glyph_buf);
                draw_text_line(hdc, glyph_str, Rect { right: pad + (32.0 * scale) as i32, ..body }, caps.icon_font, (22.0 * scale).round() as i32, 400, 0x00EA_E42B, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                draw_text_line(hdc, &format!("{} — {}", tab.title(), time_string()), Rect { left: pad + (36.0 * scale) as i32, ..body }, "Segoe UI", (18.0 * scale).round() as i32, 700, 0x00FF_FFFF, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                draw_text_line(
                    hdc,
                    &os_label,
                    Rect { left: pad, top: (124.0 * scale).round() as i32, right: r.width() - pad, bottom: r.height() - pad },
                    "Segoe UI",
                    (12.0 * scale).round() as i32,
                    400,
                    0x00B8_B4BC,
                    DT_LEFT | DT_SINGLELINE,
                );
            }
        }
        EndPaint(hwnd, &ps);
    }
}

unsafe fn paint_dock(hwnd: Hwnd) {
    unsafe {
        let mut ps = std::mem::zeroed::<PaintStruct>();
        let hdc = BeginPaint(hwnd, &mut ps);
        let caps = winver::current();
        let (sw, sh, scale) = APP.with(|a| {
            let s = a.borrow();
            (s.screen_w, s.screen_h, s.scale)
        });
        let r = dock_rect(sw, sh, scale, 6);
        let full = Rect { left: 0, top: 0, right: r.width(), bottom: r.height() };
        let bg = CreateSolidBrush(0x001E_1A1A);
        FillRect(hdc, &full, bg);
        DeleteObject(bg);

        let dock_glyphs = ['\u{E8B7}', '\u{E721}', '\u{E77F}', '\u{E787}', '\u{E8D6}', '\u{E713}'];
        let cell_w = r.width() / dock_glyphs.len() as i32;
        for (i, g) in dock_glyphs.iter().enumerate() {
            let resolved = icons::resolve_glyph(*g, caps.is_win11);
            let mut buf = [0u8; 4];
            let s = resolved.encode_utf8(&mut buf);
            let cell = Rect { left: i as i32 * cell_w, top: 0, right: (i as i32 + 1) * cell_w, bottom: r.height() };
            draw_text_line(hdc, s, cell, caps.icon_font, (18.0 * scale).round() as i32, 400, 0x00F2_F0F4, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        EndPaint(hwnd, &ps);
    }
}

unsafe fn show_tray_menu(hwnd: Hwnd) {
    unsafe {
        let menu = CreatePopupMenu();
        let (dock_on, hide_tb) = APP.with(|a| {
            let s = a.borrow();
            (s.dock_enabled, s.hide_win_taskbar)
        });
        let dock_flag = MF_STRING | if dock_on { MF_CHECKED } else { 0 };
        let hide_flag = MF_STRING | if hide_tb { MF_CHECKED } else { 0 };
        let l1 = wide("Glass Dock");
        let l2 = wide("Hide Windows Taskbar");
        let l3 = wide("Quit PixelPerch");
        AppendMenuW(menu, dock_flag, CMD_TOGGLE_DOCK, l1.as_ptr());
        AppendMenuW(menu, hide_flag, CMD_TOGGLE_HIDE_TASKBAR, l2.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, CMD_QUIT, l3.as_ptr());
        let mut pt = Point::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(menu, TPM_RIGHTALIGN | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, std::ptr::null());
        DestroyMenu(menu);
    }
}

unsafe extern "system" fn island_wnd_proc(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize {
    unsafe {
        match msg {
            WM_CREATE => {
                SetTimer(hwnd, TIMER_CLOCK, 15_000, std::ptr::null());
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                paint_island(hwnd);
                0
            }
            WM_MOUSEMOVE => {
                let need_expand = APP.with(|a| {
                    let mut s = a.borrow_mut();
                    if !s.tracking_mouse {
                        let mut tme = TrackMouseEventStruct {
                            cb_size: size_of::<TrackMouseEventStruct>() as u32,
                            dw_flags: TME_LEAVE,
                            hwnd_track: hwnd,
                            dw_hover_time: 0,
                        };
                        TrackMouseEvent(&mut tme);
                        s.tracking_mouse = true;
                    }
                    KillTimer(hwnd, TIMER_HOVER_CLOSE);
                    if s.state != IslandState::Expanded {
                        s.state = IslandState::Expanded;
                        true
                    } else {
                        false
                    }
                });
                if need_expand {
                    reposition_island();
                }
                0
            }
            WM_MOUSELEAVE => {
                APP.with(|a| a.borrow_mut().tracking_mouse = false);
                SetTimer(hwnd, TIMER_HOVER_CLOSE, 350, std::ptr::null());
                0
            }
            WM_LBUTTONUP => {
                let x = (l_param & 0xFFFF) as i16 as i32;
                let changed = APP.with(|a| {
                    let mut s = a.borrow_mut();
                    if s.state != IslandState::Expanded {
                        return false;
                    }
                    let r = island_rect(s.screen_w, 0, s.scale, s.state, true);
                    let pad = (18.0 * s.scale).round() as i32;
                    let tab_w = ((r.width() - pad * 2) / Tab::ALL.len() as i32).max(1);
                    let idx = ((x - pad) / tab_w).clamp(0, (Tab::ALL.len() - 1) as i32) as usize;
                    s.active_tab = Tab::ALL[idx];
                    true
                });
                if changed {
                    InvalidateRect(hwnd, std::ptr::null(), 1);
                }
                0
            }
            WM_TIMER => {
                if w_param == TIMER_CLOCK {
                    InvalidateRect(hwnd, std::ptr::null(), 1);
                } else if w_param == TIMER_HOVER_CLOSE {
                    KillTimer(hwnd, TIMER_HOVER_CLOSE);
                    let changed = APP.with(|a| {
                        let mut s = a.borrow_mut();
                        if s.state == IslandState::Expanded {
                            s.state = IslandState::Collapsed;
                            true
                        } else {
                            false
                        }
                    });
                    if changed {
                        reposition_island();
                    }
                }
                0
            }
            WM_TRAY => {
                if (l_param as u32) == WM_RBUTTONUP {
                    show_tray_menu(hwnd);
                }
                0
            }
            WM_COMMAND => {
                let cmd = w_param & 0xFFFF;
                match cmd {
                    CMD_TOGGLE_DOCK => {
                        APP.with(|a| {
                            let mut s = a.borrow_mut();
                            s.dock_enabled = !s.dock_enabled;
                        });
                        update_dock_visibility();
                    }
                    CMD_TOGGLE_HIDE_TASKBAR => {
                        APP.with(|a| {
                            let mut s = a.borrow_mut();
                            s.hide_win_taskbar = !s.hide_win_taskbar;
                        });
                        update_dock_visibility();
                    }
                    CMD_QUIT => {
                        taskbar_compat::restore_explorer_taskbar();
                        PostQuitMessage(0);
                    }
                    _ => {}
                }
                0
            }
            WM_DESTROY => {
                taskbar_compat::restore_explorer_taskbar();
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }
}

unsafe extern "system" fn dock_wnd_proc(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize {
    unsafe {
        match msg {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                paint_dock(hwnd);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }
}

fn add_tray_icon(hwnd: Hwnd, hinst: Hinstance) {
    let mut nid = unsafe { std::mem::zeroed::<NotifyIconDataW>() };
    nid.cb_size = size_of::<NotifyIconDataW>() as u32;
    nid.hwnd = hwnd;
    nid.u_id = 1;
    nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.u_callback_message = WM_TRAY;
    let app_icon = unsafe { LoadIconW(hinst, 1usize as *const u16) };
    nid.h_icon = if app_icon.is_null() { unsafe { LoadIconW(std::ptr::null_mut(), IDI_APPLICATION) } } else { app_icon };
    let tip = wide("PixelPerch (Windows 10 & 11)");
    let len = tip.len().min(nid.sz_tip.len());
    nid.sz_tip[..len].copy_from_slice(&tip[..len]);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

fn remove_tray_icon(hwnd: Hwnd) {
    let mut nid = unsafe { std::mem::zeroed::<NotifyIconDataW>() };
    nid.cb_size = size_of::<NotifyIconDataW>() as u32;
    nid.hwnd = hwnd;
    nid.u_id = 1;
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pid) = taskbar_compat::parse_watchdog_pid(&args) {
        taskbar_compat::run_watchdog(pid);
        return;
    }

    let mutex_name = wide("Local\\PixelPerch.Win10.SingleInstance");
    unsafe {
        let m = CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr());
        if m.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
    }

    taskbar_compat::recover_if_needed();

    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let sw = GetSystemMetrics(SM_CXSCREEN).max(800);
        let sh = GetSystemMetrics(SM_CYSCREEN).max(600);
        let dpi = GetDpiForSystem().max(96);
        let scale = dpi as f32 / 96.0;

        APP.with(|a| {
            let mut s = a.borrow_mut();
            s.screen_w = sw;
            s.screen_h = sh;
            s.scale = scale;
        });

        let cls_island = wide("PixelPerchIslandWin10");
        let wc_island = WndClassExW {
            cb_size: size_of::<WndClassExW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(island_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: {
                let ic = LoadIconW(hinst, 1usize as *const u16);
                if ic.is_null() { LoadIconW(std::ptr::null_mut(), IDI_APPLICATION) } else { ic }
            },
            h_cursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbr_background: std::ptr::null_mut(),
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls_island.as_ptr(),
            h_icon_sm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc_island);

        let cls_dock = wide("PixelPerchDockWin10");
        let wc_dock = WndClassExW {
            cb_size: size_of::<WndClassExW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(dock_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: std::ptr::null_mut(),
            h_cursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbr_background: std::ptr::null_mut(),
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls_dock.as_ptr(),
            h_icon_sm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc_dock);

        let r = island_rect(sw, 0, scale, IslandState::Collapsed, true);
        let title = wide("PixelPerch");
        let island_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            cls_island.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_VISIBLE,
            r.left,
            r.top,
            r.width(),
            r.height(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );

        let dr = dock_rect(sw, sh, scale, 6);
        let dock_title = wide("PixelPerch Dock");
        let dock_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            cls_dock.as_ptr(),
            dock_title.as_ptr(),
            WS_POPUP,
            dr.left,
            dr.top,
            dr.width(),
            dr.height(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );

        APP.with(|a| {
            let mut s = a.borrow_mut();
            s.island_hwnd = island_hwnd;
            s.dock_hwnd = dock_hwnd;
        });

        reposition_island();
        add_tray_icon(island_hwnd, hinst);

        let mut msg = std::mem::zeroed::<Msg>();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        remove_tray_icon(island_hwnd);
        taskbar_compat::restore_explorer_taskbar();
    }
}
