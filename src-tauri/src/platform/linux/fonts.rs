//! System fonts found through fontconfig (`fc-match`), which every desktop has. Files are
//! memory-mapped, so they cost shared file-backed pages instead of private memory.
use std::{fs::File, os::fd::AsRawFd, process::Command};

/// Fontconfig patterns; `fc-match` always returns the closest installed font.
pub const TEXT: &[&str] = &["sans-serif:bold"];
/// Heavier face for the taskbar strip.
pub const STRIP: &[&str] = &["sans-serif:black"];
/// There is no common font with device glyphs; the drawn icon shapes are used instead.
pub const ICONS: &[&str] = &[];

/// Font file for a fontconfig pattern; lives for the whole process.
pub fn load(pattern: &str) -> Option<&'static [u8]> {
    let out = Command::new("fc-match").args(["--format=%{file}", pattern]).output().ok()?;
    let path = String::from_utf8(out.stdout).ok().filter(|p| out.status.success() && !p.is_empty())?;
    let file = File::open(&path).ok()?;
    let len = usize::try_from(file.metadata().ok()?.len()).ok().filter(|&n| n > 0)?;
    let view = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0) };
    if view == libc::MAP_FAILED {
        return None;
    }
    // The mapping outlives the file descriptor and is intentionally never unmapped.
    Some(unsafe { std::slice::from_raw_parts(view as *const u8, len) })
}
