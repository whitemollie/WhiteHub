//! Linux: system facts, time, memory, files and the shell integration.
pub mod autostart;
pub mod fonts;
mod panel;
pub mod taskbar;
pub mod window;

use super::LocalTime;
use std::{
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

/// Replaces the user's home folder in exported reports.
pub const HOME_PLACEHOLDER: &str = "~";

/// Operating system for reports, e.g. "Ubuntu 24.04.1 LTS".
pub fn os_version() -> String {
    ["/etc/os-release", "/usr/lib/os-release"]
        .iter()
        .find_map(|f| std::fs::read_to_string(f).ok())
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_owned())))
        .unwrap_or_else(|| "Linux".into())
}

pub fn open_folder(dir: &Path) -> std::io::Result<()> {
    Command::new("xdg-open").arg(dir).spawn().map(|_| ())
}

/// Opens the folder of a file. Selecting the file needs the file manager's D-Bus interface.
pub fn show_file(path: &Path) {
    if let Some(dir) = path.parent() {
        let _ = open_folder(dir);
    }
}

fn local(secs: u64, millis: u16) -> Option<LocalTime> {
    let t = libc::time_t::try_from(secs).ok()?;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return None;
    }
    Some(LocalTime {
        year: u16::try_from(tm.tm_year + 1900).ok()?,
        month: u8::try_from(tm.tm_mon + 1).ok()?,
        day: u8::try_from(tm.tm_mday).ok()?,
        hour: u8::try_from(tm.tm_hour).ok()?,
        minute: u8::try_from(tm.tm_min).ok()?,
        second: u8::try_from(tm.tm_sec).ok()?,
        millis,
    })
}

pub fn now_local() -> LocalTime {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    local(d.as_secs(), d.subsec_millis() as u16).unwrap_or(LocalTime { year: 1970, month: 1, day: 1, hour: 0, minute: 0, second: 0, millis: 0 })
}

/// Local time of a Unix-millisecond timestamp.
pub fn local_from_unix_ms(ms: u64) -> Option<LocalTime> {
    local(ms / 1000, (ms % 1000) as u16)
}

/// Returns freed heap pages (e.g. after the WebView closed) to the OS.
pub fn trim_memory() {
    #[cfg(target_env = "gnu")]
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Size of a tray icon in pixels; panels scale it to their own size.
pub fn tray_icon_size() -> u32 {
    32
}

#[cfg(test)]
mod tests {
    #[test]
    fn local_time_is_plausible() {
        let t = super::now_local();
        assert!(t.year >= 2024 && (1..=12).contains(&t.month) && (1..=31).contains(&t.day));
        assert!(super::local_from_unix_ms(0).is_some());
    }
}
