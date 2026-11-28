//! Windows: system facts, time, memory, files and the shell integration.
pub mod autostart;
pub mod fonts;
pub mod taskbar;
pub mod window;

use super::LocalTime;
use std::{
    path::{Path, PathBuf},
    process::Command,
};
use windows_sys::Win32::{
    Foundation::{FILETIME, SYSTEMTIME},
    System::{
        Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ},
        SystemInformation::{GetLocalTime, GetSystemWindowsDirectoryW},
        Threading::{GetCurrentProcess, SetProcessWorkingSetSize},
        Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime},
    },
    UI::{
        HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi},
        WindowsAndMessaging::SM_CXSMICON,
    },
};

/// Replaces the user's profile folder in exported reports.
pub const HOME_PLACEHOLDER: &str = "%USERPROFILE%";

/// The Windows folder as reported by the system (not the environment, which a user can change).
pub fn windows_dir() -> PathBuf {
    let mut buf = [0u16; 260];
    let n = unsafe { GetSystemWindowsDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return PathBuf::from(r"C:\Windows");
    }
    PathBuf::from(String::from_utf16_lossy(&buf[..n]))
}

/// Null-terminated UTF-16, as Windows functions expect it.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn windows_build() -> String {
    let (key, name) = (wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"), wide("CurrentBuildNumber"));
    let mut buf = [0u16; 32];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let rc = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size) };
    if rc != 0 {
        return "unknown".into();
    }
    String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)])
}

/// Operating system for reports, e.g. "Windows build 26200".
pub fn os_version() -> String {
    format!("Windows build {}", windows_build())
}

/// Explorer by absolute path: a bare name would be searched in the application folder first.
fn explorer() -> Command {
    Command::new(windows_dir().join("explorer.exe"))
}

pub fn open_folder(dir: &Path) -> std::io::Result<()> {
    explorer().arg(dir).spawn().map(|_| ())
}

/// Opens the folder of a file with the file selected.
pub fn show_file(path: &Path) {
    let _ = explorer().arg(format!("/select,{}", path.display())).spawn();
}

pub fn now_local() -> LocalTime {
    let t = unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    from_systemtime(&t)
}

fn from_systemtime(t: &SYSTEMTIME) -> LocalTime {
    LocalTime { year: t.wYear, month: t.wMonth as u8, day: t.wDay as u8, hour: t.wHour as u8, minute: t.wMinute as u8, second: t.wSecond as u8, millis: t.wMilliseconds }
}

/// Local time of a Unix-millisecond timestamp.
pub fn local_from_unix_ms(ms: u64) -> Option<LocalTime> {
    let ticks = (ms + 11_644_473_600_000) * 10_000; // 100 ns since 1601
    let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    unsafe {
        let (mut utc, mut local): (SYSTEMTIME, SYSTEMTIME) = (std::mem::zeroed(), std::mem::zeroed());
        if FileTimeToSystemTime(&ft, &mut utc) == 0 || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) == 0 {
            return None;
        }
        Some(from_systemtime(&local))
    }
}

/// Returns pages the process no longer touches (e.g. after the WebView closed) to the OS.
pub fn trim_memory() {
    unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}

/// Size of a notification-area icon in pixels.
pub fn tray_icon_size() -> u32 {
    unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()).clamp(16, 64) as u32 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_windows() {
        assert!(super::windows_dir().join("explorer.exe").exists());
        assert!(super::windows_build().parse::<u32>().unwrap() >= 22000);
    }
}
