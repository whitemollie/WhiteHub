//! Everything that differs between operating systems. Each platform module offers the same items:
//! system facts, time, memory, files, fonts, autostart, window helpers and the taskbar shell.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use windows::*;

#[cfg(not(any(windows, target_os = "linux")))]
compile_error!("WhiteHub supports Windows and Linux only");

/// Usable area of a monitor in physical pixels, and its scale factor.
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub scale: f64,
}

/// Local wall-clock time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub millis: u16,
}
