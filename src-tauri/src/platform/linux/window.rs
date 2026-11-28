//! Window helpers. GTK windows cannot be cloaked or faded as a whole, so the window is shown
//! directly; under Wayland the compositor also decides where it appears.
use super::super::WorkArea;
use std::time::Duration;
use tauri::{AppHandle, WebviewWindow};

pub const CAN_FADE: bool = false;
pub const CAN_BE_TRANSLUCENT: bool = false;
/// The window is transparent and the page draws its rounded corners, border and fades, because
/// desktops do not round undecorated windows.
pub const PAGE_DRAWS_FRAME: bool = true;

/// Work area of the monitor under the cursor. Wayland does not tell applications where the
/// cursor is; then nothing is returned and the window is placed by the compositor.
pub fn cursor_work_area(app: &AppHandle) -> Option<WorkArea> {
    let p = app.cursor_position().ok()?;
    let m = app.monitor_from_point(p.x, p.y).ok()??;
    let r = m.work_area();
    let (w, h) = (i32::try_from(r.size.width).ok()?, i32::try_from(r.size.height).ok()?);
    Some(WorkArea { left: r.position.x, top: r.position.y, right: r.position.x + w, bottom: r.position.y + h, scale: m.scale_factor() })
}

pub fn cloak(_w: &WebviewWindow, _on: bool) {}

/// Never created on Linux, because windows do not fade.
#[derive(Clone, Copy)]
pub enum Handle {}

pub fn handle(_w: &WebviewWindow) -> Option<Handle> {
    None
}

impl Handle {
    pub fn make_layered(self) {
        match self {}
    }

    pub fn set_alpha(self, _alpha: u8) {
        match self {}
    }

    pub fn move_to(self, _x: i32, _y: i32) {
        match self {}
    }
}

/// Waits about one screen refresh.
pub fn wait_frame() {
    std::thread::sleep(Duration::from_millis(16));
}
