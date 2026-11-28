//! Start with the desktop session through an XDG autostart entry of the current user
//! (`~/.config/autostart/whitehub.desktop`), which needs no administrator rights.
use std::{fs, path::PathBuf};

fn entry() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart").join("whitehub.desktop"))
}

/// The program to start: the AppImage file itself when running from one, because the mounted
/// executable path changes at every start.
fn program() -> Result<String, String> {
    let path = match std::env::var_os("APPIMAGE") {
        Some(p) => PathBuf::from(p),
        None => std::env::current_exe().map_err(|e| e.to_string())?,
    };
    let path = path.to_str().ok_or("the program path is not valid UTF-8")?.to_owned();
    // Exec quoting with these characters needs several escaping layers; such paths are not used.
    if path.chars().any(|c| matches!(c, '"' | '`' | '$' | '\\' | '\n' | '\r')) {
        return Err("the program path contains characters an autostart entry cannot hold".into());
    }
    Ok(path.replace('%', "%%"))
}

fn content() -> Result<String, String> {
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=WhiteHub\nComment=Battery levels of wireless devices\nExec=\"{}\" {}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        program()?,
        crate::app::AUTOSTART_ARG
    ))
}

/// Enabled and pointing at this program.
pub fn is_enabled() -> bool {
    match (entry(), content()) {
        (Some(path), Ok(c)) => fs::read_to_string(path).is_ok_and(|v| v == c),
        _ => false,
    }
}

pub fn set(enabled: bool) -> Result<(), String> {
    let path = entry().ok_or("no home folder")?;
    if enabled {
        let c = content()?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        fs::write(&path, c).map_err(|e| e.to_string())
    } else if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}
