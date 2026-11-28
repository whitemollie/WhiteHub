//! System fonts, memory-mapped rather than read into the heap, so they cost shared file-backed
//! pages instead of private memory.
use windows_sys::Win32::{
    Foundation::{CloseHandle, GENERIC_READ, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{CreateFileW, GetFileSize, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, INVALID_FILE_SIZE, OPEN_EXISTING},
    System::Memory::{CreateFileMappingW, MapViewOfFile, FILE_MAP_READ, PAGE_READONLY},
};

/// Text font, first one found.
pub const TEXT: &[&str] = &["segoeuib.ttf", "segoeui.ttf"];
/// Heavier face for the taskbar strip.
pub const STRIP: &[&str] = &["seguibl.ttf"];
/// Device glyphs (Segoe Fluent Icons, or MDL2 Assets on older systems).
pub const ICONS: &[&str] = &["SegoeIcons.ttf", "segmdl2.ttf"];

/// Font file from the Windows font folder; lives for the whole process.
pub fn load(name: &str) -> Option<&'static [u8]> {
    let path = super::windows_dir().join("Fonts").join(name);
    let path: Vec<u16> = path.to_string_lossy().encode_utf16().chain(Some(0)).collect();
    unsafe {
        let file = CreateFileW(path.as_ptr(), GENERIC_READ, FILE_SHARE_READ, std::ptr::null(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, std::ptr::null_mut());
        if file == INVALID_HANDLE_VALUE {
            return None;
        }
        let size = GetFileSize(file, std::ptr::null_mut());
        if size == 0 || size == INVALID_FILE_SIZE {
            CloseHandle(file);
            return None;
        }
        let mapping = CreateFileMappingW(file, std::ptr::null(), PAGE_READONLY, 0, 0, std::ptr::null());
        CloseHandle(file);
        if mapping.is_null() {
            return None;
        }
        let view = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, 0);
        CloseHandle(mapping); // the view keeps the mapping alive
        if view.Value.is_null() {
            return None;
        }
        // The view is intentionally never unmapped: fonts live for the whole process.
        Some(std::slice::from_raw_parts(view.Value as *const u8, size as usize))
    }
}
