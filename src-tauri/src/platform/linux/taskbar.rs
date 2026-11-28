//! Linux shell integration. The strip is shown by panel applets for KDE Plasma and GNOME Shell,
//! which get it from the D-Bus service in `panel.rs`; without an applet, tray icons stand in.
//!
//! System events come from three threads that only wait, never poll:
//! - `shell-udev`: hidraw devices added or removed (receivers plugged or unplugged);
//! - `shell-system`: resume from sleep (logind `PrepareForSleep`) and devices UPower adds or removes;
//! - `shell-session`: whether the panel is light or dark. KDE Plasma takes the panel colour from its
//!   Plasma style, which may differ from the window colours; the XDG desktop portal reports only the
//!   latter. GNOME's top bar is always dark. This thread also notices applets that went away.
use super::panel::{self, SharedState};
pub use super::panel::add_to_panel;
use crate::shell::{EventSink, ShellEvent, StripModel};
use std::{
    os::fd::AsRawFd,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
use zbus::{
    blocking::{fdo::DBusProxy, Connection, MessageIterator},
    message::Type,
    zvariant::{OwnedValue, Value},
    MatchRule,
};

const LOGIND: &str = "org.freedesktop.login1";
const UPOWER: &str = "org.freedesktop.UPower";
const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const PORTAL_SETTINGS: &str = "org.freedesktop.portal.Settings";
const APPEARANCE: &str = "org.freedesktop.appearance";
const KCONFIG_NOTIFY: &str = "org.kde.kconfig.notify";

/// Light panel, as last determined.
static LIGHT: AtomicBool = AtomicBool::new(false);

pub(super) type Sink = Arc<Mutex<EventSink>>;

fn emit(sink: &Sink, e: ShellEvent) {
    if let Ok(s) = sink.lock() {
        s(e);
    }
}

/// Emits from a new thread. Used inside D-Bus method handlers: the event may lead back to a
/// blocking D-Bus call, which must not run on the connection's own thread.
pub(super) fn emit_later(sink: &Sink, e: ShellEvent) {
    let sink = sink.clone();
    std::thread::spawn(move || emit(&sink, e));
}

pub struct Shell {
    shared: SharedState,
    /// Connection that offers the panel service.
    panel: Option<Connection>,
}

/// Whether the panel is light. Dark until the session thread has looked.
pub fn taskbar_is_light() -> bool {
    LIGHT.load(Ordering::Relaxed)
}

impl Shell {
    pub fn start(sink: EventSink) -> Self {
        let sink: Sink = Arc::new(Mutex::new(sink));
        let shared = SharedState::default();
        let panel = panel::serve(shared.clone(), sink.clone());
        let s = sink.clone();
        spawn("shell-udev", move || watch_udev(&s));
        let s = sink.clone();
        spawn("shell-system", move || watch_system_bus(&s));
        let sh = shared.clone();
        spawn("shell-session", move || watch_session_bus(&sink, &sh));
        Shell { shared, panel }
    }

    /// Stores the strip and tells the applets to render it again.
    pub fn set_model(&self, model: StripModel) {
        let revision = match self.shared.lock() {
            Ok(mut s) if s.model != model => {
                s.model = model;
                s.revision = s.revision.wrapping_add(1);
                s.revision
            }
            _ => return,
        };
        if let Some(conn) = &self.panel {
            if let Err(e) = conn.emit_signal(None::<&str>, panel::PATH, panel::INTERFACE, "Changed", &(revision,)) {
                log::warn!("[panel] cannot announce a change: {e}");
            }
        }
    }

    /// The threads end with the process.
    pub fn shutdown(&self) {}

    /// Whether a panel applet is registered right now. Asked each time, because an applet may
    /// register before the app has finished starting.
    pub fn available(&self) -> Option<bool> {
        Some(self.shared.lock().is_ok_and(|s| !s.clients.is_empty()))
    }
}

fn spawn(name: &'static str, watch: impl FnOnce() -> Result<(), String> + Send + 'static) {
    let started = std::thread::Builder::new().name(name.into()).spawn(move || {
        if let Err(e) = watch() {
            log::warn!("[{name}] stopped: {e}");
        }
    });
    if let Err(e) = started {
        log::error!("[shell] cannot start {name}: {e}");
    }
}

/// Waits for hidraw devices to appear or disappear.
fn watch_udev(sink: &Sink) -> Result<(), String> {
    let socket = udev::MonitorBuilder::new().and_then(|b| b.match_subsystem("hidraw")).and_then(|b| b.listen()).map_err(|e| e.to_string())?;
    let mut fd = libc::pollfd { fd: socket.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    loop {
        if unsafe { libc::poll(&mut fd, 1, -1) } < 0 {
            let e = std::io::Error::last_os_error();
            if e.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(e.to_string());
        }
        // Read every queued event; one plug produces one event per HID interface.
        let changed = socket.iter().filter(|e| matches!(e.event_type(), udev::EventType::Add | udev::EventType::Remove)).count();
        if changed > 0 {
            log::debug!("[shell] {changed} hidraw changes");
            emit(sink, ShellEvent::DevicesChanged);
        }
    }
}

fn signal_rule<'m>(sender: &'m str, interface: &'m str, member: &'m str) -> zbus::Result<MatchRule<'m>> {
    Ok(MatchRule::builder().msg_type(Type::Signal).sender(sender)?.interface(interface)?.member(member)?.build())
}

/// Waits for resume from sleep and for devices that UPower adds or removes.
fn watch_system_bus(sink: &Sink) -> Result<(), String> {
    let conn = Connection::system().map_err(|e| e.to_string())?;
    let bus = DBusProxy::new(&conn).map_err(|e| e.to_string())?;
    for (sender, interface, member) in [(LOGIND, "org.freedesktop.login1.Manager", "PrepareForSleep"), (UPOWER, UPOWER, "DeviceAdded"), (UPOWER, UPOWER, "DeviceRemoved")] {
        bus.add_match_rule(signal_rule(sender, interface, member).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    }
    for msg in MessageIterator::from(&conn) {
        let Ok(msg) = msg else { continue };
        let header = msg.header();
        match header.member().map(|m| m.as_str()) {
            // `false` = the system has just woken up.
            Some("PrepareForSleep") if matches!(msg.body().deserialize::<bool>(), Ok(false)) => {
                log::info!("[shell] resumed from sleep");
                emit(sink, ShellEvent::Resumed);
            }
            Some("DeviceAdded" | "DeviceRemoved") => emit(sink, ShellEvent::DevicesChanged),
            _ => {}
        }
    }
    Err("system bus connection closed".into())
}

/// `color-scheme`: 0 no preference, 1 prefer dark, 2 prefer light. The value arrives wrapped in
/// one or two variants, depending on the portal method.
fn scheme_of(v: &Value) -> Option<u32> {
    match v {
        Value::U32(n) => Some(*n),
        Value::Value(inner) => scheme_of(inner),
        _ => None,
    }
}

fn read_scheme(conn: &Connection) -> Option<u32> {
    let one = conn.call_method(Some(PORTAL), PORTAL_PATH, Some(PORTAL_SETTINGS), "ReadOne", &(APPEARANCE, "color-scheme"));
    // Older portals only have the deprecated `Read`.
    let reply = one.or_else(|_| conn.call_method(Some(PORTAL), PORTAL_PATH, Some(PORTAL_SETTINGS), "Read", &(APPEARANCE, "color-scheme"))).ok()?;
    let v: OwnedValue = reply.body().deserialize().ok()?;
    scheme_of(&v)
}

pub(super) fn desktop_is(name: &str) -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.split(':').any(|d| d.eq_ignore_ascii_case(name)))
}

/// Value of `key` in `[section]` of an INI-style file.
fn ini_value<'a>(text: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) == Some(section);
        } else if inside {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == key {
                    return Some(v.trim());
                }
            }
        }
    }
    None
}

/// "r,g,b" is light when its relative luminance is above the middle.
fn rgb_is_light(rgb: &str) -> Option<bool> {
    let c: Vec<f32> = rgb.split(',').map(|v| v.trim().parse::<f32>()).collect::<Result<_, _>>().ok()?;
    let [r, g, b] = c[..] else { return None };
    Some(0.2126 * r + 0.7152 * g + 0.0722 * b > 128.0)
}

fn xdg_dirs(home_var: &str, home_default: &str, dirs_var: &str, dirs_default: &str) -> Vec<PathBuf> {
    let home = std::env::var_os(home_var).map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(home_default)));
    let dirs = std::env::var(dirs_var).ok().filter(|d| !d.is_empty()).unwrap_or_else(|| dirs_default.into());
    home.into_iter().chain(dirs.split(':').map(PathBuf::from).filter(|p| p.is_absolute())).collect()
}

/// KDE Plasma: `Some(light)` when the Plasma style has its own panel colours, `None` when it
/// follows the colour scheme (Breeze).
fn kde_panel_light() -> Option<bool> {
    let style = xdg_dirs("XDG_CONFIG_HOME", ".config", "XDG_CONFIG_DIRS", "/etc/xdg")
        .iter()
        .find_map(|d| std::fs::read_to_string(d.join("plasmarc")).ok().and_then(|t| ini_value(&t, "Theme", "name").map(str::to_owned)))
        .unwrap_or_else(|| "default".into());
    if style.contains('/') || style.contains("..") {
        return None;
    }
    let colors = xdg_dirs("XDG_DATA_HOME", ".local/share", "XDG_DATA_DIRS", "/usr/local/share:/usr/share")
        .iter()
        .find_map(|d| std::fs::read_to_string(d.join("plasma/desktoptheme").join(&style).join("colors")).ok())?;
    rgb_is_light(ini_value(&colors, "Colors:Window", "BackgroundNormal")?)
}

fn panel_is_light(scheme: Option<u32>) -> bool {
    if desktop_is("KDE") {
        if let Some(light) = kde_panel_light() {
            return light;
        }
    }
    scheme == Some(2)
}

fn set_light(sink: &Sink, light: bool, always: bool) {
    if LIGHT.swap(light, Ordering::Relaxed) != light || always {
        log::info!("[shell] panel {}", if light { "light" } else { "dark" });
        emit(sink, ShellEvent::ThemeChanged(light));
    }
}

/// KDE announces a changed Plasma style only as a changed configuration file; any program may send
/// it, so it only makes WhiteHub read the files again.
fn plasmarc_rule() -> zbus::Result<MatchRule<'static>> {
    Ok(MatchRule::builder().msg_type(Type::Signal).interface(KCONFIG_NOTIFY)?.member("ConfigChanged")?.path("/plasmarc")?.build())
}

/// Follows the panel between light and dark, and notices applets whose connection closed.
fn watch_session_bus(sink: &Sink, shared: &SharedState) -> Result<(), String> {
    // GNOME's top bar stays dark in both schemes.
    let follow_colours = !desktop_is("GNOME");
    let conn = Connection::session().map_err(|e| e.to_string())?;
    let bus = DBusProxy::new(&conn).map_err(|e| e.to_string())?;
    let mut rules = vec![signal_rule("org.freedesktop.DBus", "org.freedesktop.DBus", "NameOwnerChanged").map_err(|e| e.to_string())?];
    if follow_colours {
        rules.push(signal_rule(PORTAL, PORTAL_SETTINGS, "SettingChanged").map_err(|e| e.to_string())?);
        rules.push(plasmarc_rule().map_err(|e| e.to_string())?);
    }
    for rule in rules {
        bus.add_match_rule(rule).map_err(|e| e.to_string())?;
    }
    let mut scheme = None;
    if follow_colours {
        scheme = read_scheme(&conn);
        set_light(sink, panel_is_light(scheme), true);
    }
    for msg in MessageIterator::from(&conn) {
        let Ok(msg) = msg else { continue };
        let header = msg.header();
        match (header.interface().map(|i| i.as_str()), header.member().map(|m| m.as_str())) {
            (Some("org.freedesktop.DBus"), Some("NameOwnerChanged")) => {
                // (name, old owner, new owner): a unique name with no new owner has disconnected.
                let Ok((name, _, new_owner)) = msg.body().deserialize::<(String, String, String)>() else { continue };
                if new_owner.is_empty() && panel::client_gone(shared, &name) {
                    log::info!("[panel] the shell with the applets left the bus, tray icons again");
                    emit(sink, ShellEvent::StripAvailable(false));
                }
                continue;
            }
            (Some(PORTAL_SETTINGS), Some("SettingChanged")) => {
                let Ok((namespace, key, value)) = msg.body().deserialize::<(String, String, OwnedValue)>() else { continue };
                if namespace == APPEARANCE && key == "color-scheme" {
                    scheme = scheme_of(&value);
                }
            }
            (Some(KCONFIG_NOTIFY), Some("ConfigChanged")) => {}
            _ => continue,
        }
        // Applying a KDE theme changes many settings at once; the files are read again each time.
        set_light(sink, panel_is_light(scheme), false);
    }
    Err("session bus connection closed".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheme_is_found_in_nested_variants() {
        assert_eq!(scheme_of(&Value::U32(2)), Some(2));
        assert_eq!(scheme_of(&Value::Value(Box::new(Value::Value(Box::new(Value::U32(1)))))), Some(1));
        assert_eq!(scheme_of(&Value::Str("dark".into())), None);
    }

    #[test]
    fn plasma_style_colours_decide_the_panel() {
        // Excerpts of /usr/share/plasma/desktoptheme/{kubuntu,breeze-light}/colors and
        // ~/.config/kdedefaults/plasmarc on Kubuntu 26.04.
        let kubuntu = "[Colors:Button]\nBackgroundNormal=255,255,255\n[Colors:Window]\nBackgroundAlternate=41,44,48\nBackgroundNormal=32,35,38\n";
        let light = "[Colors:Window]\nBackgroundAlternate=227,229,231\nBackgroundNormal=239,240,241\n";
        assert_eq!(ini_value(kubuntu, "Colors:Window", "BackgroundNormal"), Some("32,35,38"));
        assert_eq!(rgb_is_light("32,35,38"), Some(false));
        assert_eq!(ini_value(light, "Colors:Window", "BackgroundNormal").and_then(rgb_is_light), Some(true));
        assert_eq!(ini_value("[Theme]\nname=kubuntu\n", "Theme", "name"), Some("kubuntu"));
        assert_eq!(ini_value("[Theme]\nname=kubuntu\n", "Other", "name"), None);
        assert_eq!(rgb_is_light("1,2"), None);
    }
}
