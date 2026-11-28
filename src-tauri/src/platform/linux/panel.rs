//! Session D-Bus service for the panel applets (KDE Plasma widget, GNOME Shell extension).
//! WhiteHub draws the strip itself, so it looks the same on every desktop; an applet only shows
//! the picture and passes clicks on.
//!
//! `com.whitehub.Panel` at `/com/whitehub/Panel`, interface `com.whitehub.Panel1`:
//! - `Render(height u, scale d, foreground s) -> (path s, width u, height u, tooltip s)`: draws the
//!   strip for a panel of `height` physical pixels in the panel's text colour ("#rrggbb") into a
//!   PNG in the user's runtime folder. Width 0 means nothing to show (tray icons chosen, no device).
//! - `Activate()`: opens the window.
//! - `Register()` / `Release()`: an applet was added to or removed from a panel. Desktop shells
//!   share one bus connection between applets, so each connection keeps a count; a connection that
//!   closes (the shell quit or crashed) drops its count.
//! - signal `Changed(revision u)`: the strip changed; applets render again.
//!
//! While at least one applet is registered, the tray icons are hidden.
use super::taskbar::{desktop_is, emit_later, Sink};
use crate::shell::{
    render::{render_strip_rgba, StripItem},
    ShellEvent, StripModel,
};
use std::{
    collections::HashMap,
    fs,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use zbus::{blocking::Connection, message::Header};

pub const BUS_NAME: &str = "com.whitehub.Panel";
pub const PATH: &str = "/com/whitehub/Panel";
pub const INTERFACE: &str = "com.whitehub.Panel1";

#[derive(Default)]
pub struct Shared {
    pub model: StripModel,
    pub revision: u32,
    /// Registered applets per unique bus name.
    pub clients: HashMap<String, u32>,
}

pub type SharedState = Arc<Mutex<Shared>>;

struct Panel {
    shared: SharedState,
    sink: Sink,
    /// `$XDG_RUNTIME_DIR/whitehub`, private to the user.
    dir: Option<PathBuf>,
}

fn parse_rgb(s: &str) -> Option<[u8; 3]> {
    let h = s.strip_prefix('#')?;
    let v = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    (h.len() == 6).then_some([v(0)?, v(2)?, v(4)?])
}

fn runtime_dir() -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    let dir = base.join("whitehub");
    fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).ok()?;
    Some(dir)
}

fn write_png(path: &std::path::Path, rgba: &[u8], w: u32, h: u32) -> Result<(), String> {
    let file = fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().and_then(|mut wr| wr.write_image_data(rgba)).map_err(|e| e.to_string())
}

impl Panel {
    fn draw(&self, items: &[StripItem], height: u32, scale: f32, fg: [u8; 3], revision: u32) -> Result<(String, u32, u32), String> {
        let dir = self.dir.as_ref().ok_or("no runtime folder")?;
        let (rgba, w, h) = render_strip_rgba(items, height, scale, fg).ok_or("cannot draw the strip")?;
        // A new name per picture, so an applet never shows a cached one. Pictures of older
        // revisions are removed; other sizes of this revision may still be loading elsewhere.
        let prefix = format!("strip-{revision}-");
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("strip-") && !name.starts_with(&prefix) {
                let _ = fs::remove_file(entry.path());
            }
        }
        let path = dir.join(format!("{prefix}{height}-{:02x}{:02x}{:02x}.png", fg[0], fg[1], fg[2]));
        write_png(&path, &rgba, w, h)?;
        Ok((path.to_string_lossy().into_owned(), w, h))
    }
}

#[zbus::interface(name = "com.whitehub.Panel1")]
impl Panel {
    #[zbus(out_args("path", "width", "height", "tooltip"))]
    fn render(&self, height: u32, scale: f64, foreground: &str) -> (String, u32, u32, String) {
        let Ok(s) = self.shared.lock() else { return Default::default() };
        let (items, enabled, revision) = (s.model.items.clone(), s.model.enabled, s.revision);
        drop(s);
        if !enabled || items.is_empty() {
            return Default::default();
        }
        let tooltip = items.iter().map(|i| i.tooltip.as_str()).collect::<Vec<_>>().join("\n");
        let fg = parse_rgb(foreground).unwrap_or([0xff; 3]);
        match self.draw(&items, height.clamp(8, 512), (scale as f32).clamp(0.5, 4.0), fg, revision) {
            Ok((path, w, h)) => (path, w, h, tooltip),
            Err(e) => {
                log::warn!("[panel] {e}");
                Default::default()
            }
        }
    }

    fn activate(&self) {
        emit_later(&self.sink, ShellEvent::Clicked);
    }

    fn register(&self, #[zbus(header)] header: Header<'_>) {
        let Some(name) = header.sender().map(|n| n.to_string()) else { return };
        let first = self.shared.lock().is_ok_and(|mut s| {
            let was_empty = s.clients.is_empty();
            *s.clients.entry(name).or_default() += 1;
            was_empty
        });
        if first {
            log::info!("[panel] applet added, strip shown in the panel");
            emit_later(&self.sink, ShellEvent::StripAvailable(true));
        }
    }

    fn release(&self, #[zbus(header)] header: Header<'_>) {
        let Some(name) = header.sender().map(|n| n.to_string()) else { return };
        let last = self.shared.lock().is_ok_and(|mut s| {
            let left = s.clients.get_mut(&name).map(|n| {
                *n = n.saturating_sub(1);
                *n
            });
            if left == Some(0) {
                s.clients.remove(&name);
            }
            left.is_some() && s.clients.is_empty()
        });
        if last {
            log::info!("[panel] last applet removed, tray icons again");
            emit_later(&self.sink, ShellEvent::StripAvailable(false));
        }
    }
}

/// Starts the service; `None` if the name is taken (another WhiteHub) or there is no session bus.
pub fn serve(shared: SharedState, sink: Sink) -> Option<Connection> {
    let panel = Panel { shared, sink, dir: runtime_dir() };
    let conn = zbus::blocking::connection::Builder::session().and_then(|b| b.name(BUS_NAME)).and_then(|b| b.serve_at(PATH, panel)).and_then(|b| b.build());
    match conn {
        Ok(c) => Some(c),
        Err(e) => {
            log::warn!("[panel] cannot offer {BUS_NAME}: {e}");
            None
        }
    }
}

/// Places the WhiteHub widget in front of the system tray of the panel that has one (KDE Plasma);
/// a WhiteHub widget elsewhere is moved there. Inserting at the tray's position works like a drop.
const KDE_ADD: &str = r#"
var done = false;
panels().forEach(function (p) {
    var tray = p.widgets("org.kde.plasma.systemtray")[0];
    if (done || !tray) return;
    p.widgets("com.whitehub.panel").forEach(function (w) { w.remove(); });
    var g = tray.geometry;
    p.addWidget("com.whitehub.panel", g.x, g.y + g.height / 2);
    done = true;
});
print(done ? "added" : "no tray");
"#;

const GNOME_UUID: &str = "whitehub@whitemollie.github.io";

/// Shows the strip in the panel: adds the KDE Plasma widget or enables the GNOME Shell extension.
pub fn add_to_panel() -> Result<String, String> {
    let conn = Connection::session().map_err(|e| e.to_string())?;
    if desktop_is("KDE") {
        let reply = conn.call_method(Some("org.kde.plasmashell"), "/PlasmaShell", Some("org.kde.PlasmaShell"), "evaluateScript", &(KDE_ADD,)).map_err(|e| e.to_string())?;
        let out: String = reply.body().deserialize().map_err(|e| e.to_string())?;
        return match out.trim() {
            "added" => Ok("Added next to the system tray.".into()),
            _ => Err("No panel with a system tray was found.".into()),
        };
    }
    if desktop_is("GNOME") {
        let reply = conn
            .call_method(Some("org.gnome.Shell.Extensions"), "/org/gnome/Shell/Extensions", Some("org.gnome.Shell.Extensions"), "EnableExtension", &(GNOME_UUID,))
            .map_err(|e| e.to_string())?;
        // GNOME learns about newly installed extensions at the next sign-in.
        return match reply.body().deserialize::<bool>() {
            Ok(true) => Ok("Extension enabled.".into()),
            _ => Err("GNOME does not know the extension yet. Sign out and in again, then try once more.".into()),
        };
    }
    Err("The panel applet exists for KDE Plasma and GNOME only; tray icons are used here.".into())
}

/// A connection closed; returns true if it held the last registered applets.
pub fn client_gone(shared: &SharedState, name: &str) -> bool {
    shared.lock().is_ok_and(|mut s| s.clients.remove(name).is_some() && s.clients.is_empty())
}

#[cfg(test)]
mod tests {
    #[test]
    fn colours_are_parsed() {
        assert_eq!(super::parse_rgb("#1a2B3c"), Some([0x1a, 0x2b, 0x3c]));
        assert_eq!(super::parse_rgb("1a2b3c"), None);
        assert_eq!(super::parse_rgb("#fff"), None);
    }
}
