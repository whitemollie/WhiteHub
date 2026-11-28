//! Window helpers: placement near the taskbar, cloaking until the first frame, and the fade.
use super::super::WorkArea;
use tauri::{AppHandle, WebviewWindow};
use windows_sys::Win32::{
    Foundation::{HWND, POINT},
    Graphics::{
        Dwm::{DwmFlush, DwmSetWindowAttribute, DWMWA_CLOAK, DWMWA_TRANSITIONS_FORCEDISABLED},
        Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    },
    UI::{
        HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
        WindowsAndMessaging::{
            GetCursorPos, GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, LWA_ALPHA, SWP_ASYNCWINDOWPOS,
            SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_LAYERED,
        },
    },
};

/// Layered windows can fade; translucent ones use the acrylic backdrop instead.
pub const CAN_FADE: bool = true;
pub const CAN_BE_TRANSLUCENT: bool = true;
/// Windows rounds the corners of the window itself.
pub const PAGE_DRAWS_FRAME: bool = false;

/// Work area of the monitor under the cursor (the user just clicked the taskbar there).
pub fn cursor_work_area(_app: &AppHandle) -> Option<WorkArea> {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let monitor = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut mi) == 0 {
            return None;
        }
        let (mut dx, mut dy) = (96u32, 96u32);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let r = mi.rcWork;
        Some(WorkArea { left: r.left, top: r.top, right: r.right, bottom: r.bottom, scale: f64::from(dx.max(96)) / 96.0 })
    }
}

fn set_dwm_flag(w: &WebviewWindow, attribute: i32, on: bool) {
    let Ok(hwnd) = w.hwnd() else { return };
    let value: i32 = on.into();
    unsafe { DwmSetWindowAttribute(hwnd.0 as _, attribute as u32, (&value as *const i32).cast(), 4) };
}

/// Keeps a shown window off screen (and without the system animation) until it has painted.
pub fn cloak(w: &WebviewWindow, on: bool) {
    set_dwm_flag(w, DWMWA_TRANSITIONS_FORCEDISABLED, on);
    set_dwm_flag(w, DWMWA_CLOAK, on);
}

/// Native window handle that can be used from the animation thread.
#[derive(Clone, Copy)]
pub struct Handle(isize);

pub fn handle(w: &WebviewWindow) -> Option<Handle> {
    w.hwnd().ok().map(|h| Handle(h.0 as isize))
}

impl Handle {
    fn hwnd(self) -> HWND {
        self.0 as HWND
    }

    pub fn make_layered(self) {
        let h = self.hwnd();
        unsafe { SetWindowLongPtrW(h, GWL_EXSTYLE, GetWindowLongPtrW(h, GWL_EXSTYLE) | WS_EX_LAYERED as isize) };
    }

    pub fn set_alpha(self, alpha: u8) {
        unsafe { SetLayeredWindowAttributes(self.hwnd(), 0, alpha, LWA_ALPHA) };
    }

    pub fn move_to(self, x: i32, y: i32) {
        unsafe { SetWindowPos(self.hwnd(), std::ptr::null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS) };
    }
}

/// Waits for the next screen refresh.
pub fn wait_frame() {
    unsafe { DwmFlush() };
}
