//! Taskbar strip: the model shared by all platforms, its drawing, and the platform's shell thread
//! (`crate::platform::taskbar`), which shows the strip and reports system events.
pub mod icons;
pub mod render;

pub use crate::platform::taskbar::{taskbar_is_light, Shell};
use render::StripItem;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct StripModel {
    /// Draw the strip at all (taskbar indicator mode).
    pub enabled: bool,
    pub items: Vec<StripItem>,
}

pub enum ShellEvent {
    /// The strip was clicked.
    Clicked,
    DevicesChanged,
    Resumed,
    /// Taskbar theme changed (true = light).
    ThemeChanged(bool),
    /// Whether the strip is currently embedded and drawn.
    StripAvailable(bool),
}

pub type EventSink = Box<dyn Fn(ShellEvent) + Send>;
