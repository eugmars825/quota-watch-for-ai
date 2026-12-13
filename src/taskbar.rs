//! Native Windows taskbar overlay positioning, owner detachment, and z-order watchdog.
//! Keeps the borderless rounded Quota Watch Bar reliably ABOVE the Windows 11 taskbar
//! (`Shell_TrayWnd`) even after clicking the taskbar or closing/hiding the main window.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

#[derive(Debug, Clone, Copy)]
pub struct TaskbarSlot {
    pub px_x: i32,
    pub px_y: i32,
    pub px_w: i32,
    pub px_h: i32,
    pub logical_x: f32,
    pub logical_y: f32,
    pub scale: f32,
    pub visible: bool,
}

static WATCHDOG_STARTED: AtomicBool = AtomicBool::new(false);
static BAR_ENABLED: AtomicBool = AtomicBool::new(false);
static DESIRED_BAR_W_LOGICAL_X10: AtomicI32 = AtomicI32::new(1300);
static DESIRED_BAR_H_LOGICAL_X10: AtomicI32 = AtomicI32::new(300);
static DESIRED_RADIUS_X10: AtomicI32 = AtomicI32::new(80);

pub fn set_bar_active(enabled: bool, bar_w_logical: f32, bar_h_logical: f32, corner_radius_logical: f32) {
    BAR_ENABLED.store(enabled, Ordering::Relaxed);
    DESIRED_BAR_W_LOGICAL_X10.store((bar_w_logical * 10.0).round() as i32, Ordering::Relaxed);
    DESIRED_BAR_H_LOGICAL_X10.store((bar_h_logical * 10.0).round() as i32, Ordering::Relaxed);
    DESIRED_RADIUS_X10.store((corner_radius_logical * 10.0).round() as i32, Ordering::Relaxed);
}

#[cfg(target_os = "windows")]
mod win {
    use super::{
        TaskbarSlot, BAR_ENABLED, DESIRED_BAR_H_LOGICAL_X10, DESIRED_BAR_W_LOGICAL_X10,
        DESIRED_RADIUS_X10, WATCHDOG_STARTED,
    };
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering};
    use std::time::Duration;

    type HWND = isize;
    type HMONITOR = isize;
    type HRGN = isize;
    type BOOL = i32;
    type UINT = u32;
    type DWORD = u32;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct RECT {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MONITORINFO {
        cb_size: DWORD,
        rc_monitor: RECT,
        rc_work: RECT,
        dw_flags: DWORD,
    }

    const GWLP_HWNDPARENT: i32 = -8;
    const GWL_STYLE: i32 = -16;
    const GWL_EXSTYLE: i32 = -20;

    const WS_POPUP: isize = 0x8000_0000u32 as isize;
    const WS_BORDER: isize = 0x0080_0000;
    const WS_DLGFRAME: isize = 0x0040_0000;
    const WS_CAPTION: isize = 0x00C0_0000;
    const WS_SYSMENU: isize = 0x0008_0000;
    const WS_THICKFRAME: isize = 0x0004_0000;
    const WS_MINIMIZEBOX: isize = 0x0002_0000;
    const WS_MAXIMIZEBOX: isize = 0x0001_0000;

    const WS_EX_TOPMOST: isize = 0x0000_0008;
    const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
    const WS_EX_APPWINDOW: isize = 0x0004_0000;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;

    const HWND_TOP: HWND = 0;
    const HWND_TOPMOST: HWND = -1;
    const HWND_NOTOPMOST: HWND = -2;

    const GW_HWNDPREV: UINT = 3;

    const SWP_NOSIZE: UINT = 0x0001;
    const SWP_NOMOVE: UINT = 0x0002;
    const SWP_NOZORDER: UINT = 0x0004;
    const SWP_NOACTIVATE: UINT = 0x0010;
    const SWP_FRAMECHANGED: UINT = 0x0020;
    const SWP_SHOWWINDOW: UINT = 0x0040;
    const SWP_HIDEWINDOW: UINT = 0x0080;

    const SW_HIDE: i32 = 0;
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;
    const MONITOR_DEFAULTTOPRIMARY: DWORD = 1;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> DWORD;
    }

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(
            enum_func: unsafe extern "system" fn(HWND, isize) -> BOOL,
            lparam: isize,
        ) -> BOOL;
        fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut DWORD) -> DWORD;
        fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max_count: i32) -> i32;
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
        fn FindWindowExW(
            parent: HWND,
            child_after: HWND,
            class_name: *const u16,
            window_name: *const u16,
        ) -> HWND;
        fn GetWindow(hwnd: HWND, cmd: UINT) -> HWND;
        fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
        fn GetDpiForWindow(hwnd: HWND) -> UINT;
        fn IsWindowVisible(hwnd: HWND) -> BOOL;
        fn GetForegroundWindow() -> HWND;
        fn GetClassNameW(hwnd: HWND, buf: *mut u16, max_count: i32) -> i32;
        fn MonitorFromWindow(hwnd: HWND, flags: DWORD) -> HMONITOR;
        fn GetMonitorInfoW(monitor: HMONITOR, info: *mut MONITORINFO) -> BOOL;
        fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: HWND, index: i32, new_long: isize) -> isize;
        fn SetWindowPos(
            hwnd: HWND,
            insert_after: HWND,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: UINT,
        ) -> BOOL;
        fn ShowWindow(hwnd: HWND, cmd_show: i32) -> BOOL;
        fn SetForegroundWindow(hwnd: HWND) -> BOOL;
        fn SetWindowRgn(hwnd: HWND, hrgn: HRGN, redraw: BOOL) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateRoundRectRgn(
            x1: i32,
            y1: i32,
            x2: i32,
            y2: i32,
            w_ellipse: i32,
            h_ellipse: i32,
        ) -> HRGN;
    }

    static LAST_RGN_W: AtomicI32 = AtomicI32::new(-1);
    static LAST_RGN_H: AtomicI32 = AtomicI32::new(-1);
    static LAST_RGN_HWND: AtomicIsize = AtomicIsize::new(0);

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    struct FindOwnCtx<'a> {
        target_pid: DWORD,
        target_title: &'a str,
        found: HWND,
    }

    unsafe extern "system" fn enum_own_window_proc(hwnd: HWND, lparam: isize) -> BOOL {
        let ctx = &mut *(lparam as *mut FindOwnCtx<'_>);
        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != ctx.target_pid {
            return 1;
        }
        let mut buf = [0u16; 128];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len > 0 {
            let title = String::from_utf16_lossy(&buf[..len as usize]);
            if title == ctx.target_title {
                ctx.found = hwnd;
                return 0;
            }
        }
        1
    }

    /// Finds a top-level window by exact title belonging strictly to THIS process.
    fn find_own_window(title: &str) -> HWND {
        unsafe {
            let mut ctx = FindOwnCtx {
                target_pid: GetCurrentProcessId(),
                target_title: title,
                found: 0,
            };
            EnumWindows(enum_own_window_proc, &mut ctx as *mut FindOwnCtx<'_> as isize);
            ctx.found
        }
    }

    /// Returns true if `tray_hwnd` (or a taskbar XAML window) is currently stacked ABOVE `bar_hwnd`.
    fn is_bar_behind_taskbar(bar_hwnd: HWND, tray_hwnd: HWND) -> bool {
        unsafe {
            let mut cur = GetWindow(bar_hwnd, GW_HWNDPREV);
            let mut steps = 0;
            while cur != 0 && steps < 64 {
                if cur == tray_hwnd {
                    return true;
                }
                let mut class_buf = [0u16; 64];
                let len = GetClassNameW(cur, class_buf.as_mut_ptr(), class_buf.len() as i32);
                if len > 0 {
                    let cls = String::from_utf16_lossy(&class_buf[..len as usize]);
                    if cls == "Shell_TrayWnd" || cls == "Shell_SecondaryTrayWnd" {
                        return true;
                    }
                }
                cur = GetWindow(cur, GW_HWNDPREV);
                steps += 1;
            }
            false
        }
    }

    fn is_fullscreen_foreground(tray_hwnd: HWND, bar_hwnd: HWND) -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            if fg == 0 || fg == tray_hwnd || fg == bar_hwnd {
                return false;
            }
            let mut class_buf = [0u16; 64];
            let len = GetClassNameW(fg, class_buf.as_mut_ptr(), class_buf.len() as i32);
            if len > 0 {
                let cls = String::from_utf16_lossy(&class_buf[..len as usize]);
                if matches!(
                    cls.as_str(),
                    "Shell_TrayWnd"
                        | "Shell_SecondaryTrayWnd"
                        | "Progman"
                        | "WorkerW"
                        | "Windows.UI.Core.CoreWindow"
                ) {
                    return false;
                }
            }
            let mut fg_rect = RECT::default();
            if GetWindowRect(fg, &mut fg_rect) == 0 {
                return false;
            }
            let mon = MonitorFromWindow(tray_hwnd, MONITOR_DEFAULTTOPRIMARY);
            if mon == 0 {
                return false;
            }
            let mut mi = MONITORINFO {
                cb_size: std::mem::size_of::<MONITORINFO>() as DWORD,
                rc_monitor: RECT::default(),
                rc_work: RECT::default(),
                dw_flags: 0,
            };
            if GetMonitorInfoW(mon, &mut mi) == 0 {
                return false;
            }
            fg_rect.left <= mi.rc_monitor.left
                && fg_rect.top <= mi.rc_monitor.top
                && fg_rect.right >= mi.rc_monitor.right
                && fg_rect.bottom >= mi.rc_monitor.bottom
        }
    }

    pub fn compute_taskbar_slot(bar_w_logical: f32, bar_h_logical: f32) -> Option<TaskbarSlot> {
        unsafe {
            let tray_cls = wide("Shell_TrayWnd");
            let tray = FindWindowW(tray_cls.as_ptr(), std::ptr::null());
            if tray == 0 {
                return None;
            }
            let mut tray_rect = RECT::default();
            if GetWindowRect(tray, &mut tray_rect) == 0 {
                return None;
            }

            let notify_cls = wide("TrayNotifyWnd");
            let notify = FindWindowExW(tray, 0, notify_cls.as_ptr(), std::ptr::null());
            let mut notify_rect = RECT::default();
            let has_notify = notify != 0 && GetWindowRect(notify, &mut notify_rect) != 0;

            let dpi = GetDpiForWindow(tray);
            let scale = if dpi >= 96 { dpi as f32 / 96.0 } else { 1.0 };

            let px_w = (bar_w_logical * scale).round().max(40.0) as i32;
            let px_h = (bar_h_logical * scale).round().max(22.0) as i32;
            let gap_px = (8.0 * scale).round() as i32;

            let anchor_right = if has_notify && notify_rect.left > tray_rect.left + px_w {
                notify_rect.left - gap_px
            } else {
                tray_rect.right - (220.0 * scale).round() as i32
            };

            let px_x = (anchor_right - px_w).max(tray_rect.left + gap_px);
            let tray_h = (tray_rect.bottom - tray_rect.top).max(px_h);
            let px_y = tray_rect.top + (tray_h - px_h) / 2;

            let bar_hwnd = find_own_window("Quota Watch Bar");
            let visible = IsWindowVisible(tray) != 0 && !is_fullscreen_foreground(tray, bar_hwnd);

            Some(TaskbarSlot {
                px_x,
                px_y,
                px_w,
                px_h,
                logical_x: px_x as f32 / scale,
                logical_y: px_y as f32 / scale,
                scale,
                visible,
            })
        }
    }

    pub fn sync_taskbar_overlay_window(slot: TaskbarSlot, corner_radius_logical: f32) {
        unsafe {
            let hwnd = find_own_window("Quota Watch Bar");
            if hwnd == 0 {
                return;
            }

            // 1. Detach from main window owner so hiding/unfocusing Quota Watch NEVER
            //    pulls the taskbar bar behind other windows or hides it.
            let owner = GetWindowLongPtrW(hwnd, GWLP_HWNDPARENT);
            if owner != 0 {
                SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, 0);
            }

            // 2. Strip ALL Win32 caption/border/sysmenu bits so Windows can NEVER paint a
            //    classic mini "[Quota Watch ... X]" toolwindow titlebar inside the pill!
            let mut frame_changed = false;
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let strip_style = WS_CAPTION
                | WS_BORDER
                | WS_DLGFRAME
                | WS_SYSMENU
                | WS_THICKFRAME
                | WS_MINIMIZEBOX
                | WS_MAXIMIZEBOX;
            let desired_style = (style & !strip_style) | WS_POPUP;
            if desired_style != style {
                SetWindowLongPtrW(hwnd, GWL_STYLE, desired_style);
                frame_changed = true;
            }

            // 3. Ensure WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE (and no WS_EX_APPWINDOW)
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let desired_ex =
                (ex | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE) & !WS_EX_APPWINDOW;
            if desired_ex != ex {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, desired_ex);
                frame_changed = true;
            }

            if frame_changed {
                SetWindowPos(
                    hwnd,
                    0,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }

            // 3. Apply crisp rounded window region
            if LAST_RGN_HWND.load(Ordering::Relaxed) != hwnd
                || LAST_RGN_W.load(Ordering::Relaxed) != slot.px_w
                || LAST_RGN_H.load(Ordering::Relaxed) != slot.px_h
            {
                let dia = (corner_radius_logical * 2.0 * slot.scale).round().max(4.0) as i32;
                let rgn = CreateRoundRectRgn(0, 0, slot.px_w + 1, slot.px_h + 1, dia, dia);
                if rgn != 0 {
                    SetWindowRgn(hwnd, rgn, 1);
                    LAST_RGN_HWND.store(hwnd, Ordering::Relaxed);
                    LAST_RGN_W.store(slot.px_w, Ordering::Relaxed);
                    LAST_RGN_H.store(slot.px_h, Ordering::Relaxed);
                }
            }

            if !slot.visible {
                if IsWindowVisible(hwnd) != 0 {
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        slot.px_x,
                        slot.px_y,
                        slot.px_w,
                        slot.px_h,
                        SWP_NOACTIVATE | SWP_HIDEWINDOW,
                    );
                }
                return;
            }

            let tray_cls = wide("Shell_TrayWnd");
            let tray_hwnd = FindWindowW(tray_cls.as_ptr(), std::ptr::null());
            let behind = tray_hwnd != 0 && is_bar_behind_taskbar(hwnd, tray_hwnd);
            let mut cur_rect = RECT::default();
            let rect_ok = GetWindowRect(hwnd, &mut cur_rect) != 0;
            let moved_or_resized = !rect_ok
                || cur_rect.left != slot.px_x
                || cur_rect.top != slot.px_y
                || (cur_rect.right - cur_rect.left) != slot.px_w
                || (cur_rect.bottom - cur_rect.top) != slot.px_h;
            let was_hidden = IsWindowVisible(hwnd) == 0;

            if behind {
                // Force Windows 11 DWM to re-promote our bar strictly ABOVE Shell_TrayWnd
                SetWindowPos(
                    hwnd,
                    HWND_NOTOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    slot.px_x,
                    slot.px_y,
                    slot.px_w,
                    slot.px_h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    slot.px_x,
                    slot.px_y,
                    slot.px_w,
                    slot.px_h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            } else if moved_or_resized || was_hidden {
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    slot.px_x,
                    slot.px_y,
                    slot.px_w,
                    slot.px_h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
    }

    /// Starts a lightweight background thread that keeps the taskbar bar strictly above
    /// Windows 11's `Shell_TrayWnd` (even when the taskbar is clicked or the main window is hidden)
    /// and wakes up egui periodically so live log metrics stay fresh in the background.
    pub fn ensure_watchdog_started(ctx: egui::Context) {
        if WATCHDOG_STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let bar_vp_id = egui::ViewportId::from_hash_of("quota_watch_taskbar_bar");
        std::thread::spawn(move || {
            let mut tick: u32 = 0;
            loop {
                std::thread::sleep(Duration::from_millis(150));
                tick = tick.wrapping_add(1);
                if !BAR_ENABLED.load(Ordering::Relaxed) {
                    continue;
                }
                let bw = DESIRED_BAR_W_LOGICAL_X10.load(Ordering::Relaxed) as f32 / 10.0;
                let bh = DESIRED_BAR_H_LOGICAL_X10.load(Ordering::Relaxed) as f32 / 10.0;
                let rad = DESIRED_RADIUS_X10.load(Ordering::Relaxed) as f32 / 10.0;
                if let Some(slot) = compute_taskbar_slot(bw, bh) {
                    sync_taskbar_overlay_window(slot, rad);
                }
                // Wake up egui ~once per second so log polling & bar numbers update even while main window is hidden
                if tick % 7 == 0 {
                    ctx.request_repaint_of(egui::ViewportId::ROOT);
                    ctx.request_repaint_of(bar_vp_id);
                }
            }
        });
    }

    pub fn reset_region_cache() {
        LAST_RGN_W.store(-1, Ordering::Relaxed);
        LAST_RGN_H.store(-1, Ordering::Relaxed);
        LAST_RGN_HWND.store(0, Ordering::Relaxed);
    }

    pub fn hide_main_window() {
        unsafe {
            let hwnd = find_own_window("Quota Watch for AI");
            if hwnd != 0 {
                ShowWindow(hwnd, SW_HIDE);
            }
        }
    }

    pub fn focus_main_window() {
        unsafe {
            let hwnd = find_own_window("Quota Watch for AI");
            if hwnd != 0 {
                ShowWindow(hwnd, SW_SHOW);
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod win {
    use super::TaskbarSlot;
    pub fn compute_taskbar_slot(_bar_w_logical: f32, _bar_h_logical: f32) -> Option<TaskbarSlot> {
        None
    }
    pub fn sync_taskbar_overlay_window(_slot: TaskbarSlot, _corner_radius_logical: f32) {}
    pub fn ensure_watchdog_started(_ctx: egui::Context) {}
    pub fn reset_region_cache() {}
    pub fn hide_main_window() {}
    pub fn focus_main_window() {}
}

pub use win::{
    compute_taskbar_slot, ensure_watchdog_started, focus_main_window, hide_main_window,
    reset_region_cache, sync_taskbar_overlay_window,
};
