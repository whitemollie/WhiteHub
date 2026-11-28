//! Battery levels of peripherals as UPower knows them: Bluetooth devices, game controllers and
//! wireless devices whose kernel driver reports a battery. UPower is the system service behind the
//! battery the desktop shows; it reads the levels itself, and nothing is sent to the devices.
//!
//! D-Bus: `EnumerateDevices` on `org.freedesktop.UPower`, then the properties of each
//! `org.freedesktop.UPower.Device` (see upower.freedesktop.org, Device interface).
use super::{
    provider::clean_product,
    scanner::{Reading, Scanned, Scanner},
    DeviceKind, Level,
};
use std::collections::HashMap;
use zbus::{
    blocking::Connection,
    zvariant::{OwnedObjectPath, OwnedValue},
};

const SERVICE: &str = "org.freedesktop.UPower";
const DEVICE_INTERFACE: &str = "org.freedesktop.UPower.Device";

/// The device properties WhiteHub uses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Props {
    /// `Type`: 1 line power, 2 battery, 5 mouse, 6 keyboard, 12 gaming input, 17 headset, ...
    pub kind: u32,
    /// True for batteries that power the computer itself.
    pub power_supply: bool,
    pub present: bool,
    pub percentage: f64,
    /// 1 charging, 2 discharging, 4 fully charged, 5 pending charge, 0 unknown.
    pub state: u32,
    /// 0 unknown, 1 none (percentage is used), 3 low, 4 critical, 6 normal, 7 high, 8 full.
    pub battery_level: u32,
    pub model: String,
    pub native_path: String,
    pub serial: String,
}

impl Props {
    fn from_map(m: &HashMap<String, OwnedValue>) -> Self {
        let u = |k: &str| m.get(k).and_then(|v| u32::try_from(v).ok()).unwrap_or(0);
        let b = |k: &str| m.get(k).and_then(|v| bool::try_from(v).ok()).unwrap_or(false);
        let s = |k: &str| m.get(k).and_then(|v| <&str>::try_from(v).ok()).unwrap_or("").to_owned();
        Self {
            kind: u("Type"),
            power_supply: b("PowerSupply"),
            present: b("IsPresent"),
            percentage: m.get("Percentage").and_then(|v| f64::try_from(v).ok()).unwrap_or(0.0),
            state: u("State"),
            battery_level: u("BatteryLevel"),
            model: s("Model"),
            native_path: s("NativePath"),
            serial: s("Serial"),
        }
    }
}

/// `None` for the computer's own power sources.
fn device_kind(t: u32) -> Option<DeviceKind> {
    match t {
        // Line power, battery, UPS, monitor, computer.
        1..=4 | 11 => None,
        // Mouse, touchpad.
        5 | 14 => Some(DeviceKind::Mouse),
        6 => Some(DeviceKind::Keyboard),
        12 => Some(DeviceKind::Gamepad),
        // Headset, headphones.
        17 | 19 => Some(DeviceKind::Headset),
        _ => Some(DeviceKind::Other),
    }
}

fn reading(p: &Props) -> Option<Reading> {
    match p.battery_level {
        3 => Some(Reading::Step(Level::Low)),
        4 => Some(Reading::Step(Level::Empty)),
        6 => Some(Reading::Step(Level::Medium)),
        7 | 8 => Some(Reading::Step(Level::Full)),
        // An unknown state with 0 % is what UPower shows before the device reported anything.
        _ if p.state == 0 && p.percentage <= 0.0 => None,
        _ if (0.0..=100.0).contains(&p.percentage) => Some(Reading::Percent(p.percentage.round() as u8)),
        _ => None,
    }
}

/// 64-bit FNV-1a over the parts, separated by a zero byte.
fn fnv1a(parts: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for (i, part) in parts.iter().enumerate() {
        let sep = (i > 0).then_some(0u8);
        for b in sep.into_iter().chain(part.bytes()) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// Stable ID that does not reveal the device's address: the serial (a Bluetooth address for most
/// devices) is hashed together with this installation's machine ID, which is never exported.
fn device_id(p: &Props, salt: &str) -> String {
    let key = if p.serial.is_empty() { &p.native_path } else { &p.serial };
    let prefix = if p.native_path.starts_with("/org/bluez/") { "bt" } else { "up" };
    format!("{prefix}:{:016x}", fnv1a(&[salt, key]))
}

pub fn scanned(p: &Props, salt: &str) -> Option<Scanned> {
    if p.power_supply {
        return None;
    }
    let kind = device_kind(p.kind)?;
    let id = device_id(p, salt);
    let name = Some(clean_product(&p.model)).filter(|n| !n.is_empty());
    let fallback = if id.starts_with("bt:") { "Bluetooth device" } else { "Wireless device" };
    Some(Scanned {
        id,
        name: name.unwrap_or_else(|| fallback.into()),
        kind,
        connected: p.present,
        reading: reading(p),
        // Fully charged or waiting to charge still means the cable is attached.
        charging: matches!(p.state, 1 | 4 | 5),
    })
}

fn machine_id() -> String {
    ["/etc/machine-id", "/var/lib/dbus/machine-id"].iter().find_map(|f| std::fs::read_to_string(f).ok()).map(|s| s.trim().to_owned()).unwrap_or_default()
}

#[derive(Default)]
pub struct UPower {
    /// System bus connection; dropped after an error and opened again at the next scan.
    conn: Option<Connection>,
    salt: Option<String>,
    failing: bool,
}

impl UPower {
    fn devices(&mut self) -> zbus::Result<Vec<Props>> {
        let conn = match self.conn.take() {
            Some(c) => c,
            None => Connection::system()?,
        };
        let paths: Vec<OwnedObjectPath> = conn.call_method(Some(SERVICE), "/org/freedesktop/UPower", Some(SERVICE), "EnumerateDevices", &())?.body().deserialize()?;
        let mut out = Vec::with_capacity(paths.len());
        for path in &paths {
            let reply = conn.call_method(Some(SERVICE), path.as_str(), Some("org.freedesktop.DBus.Properties"), "GetAll", &(DEVICE_INTERFACE,))?;
            out.push(Props::from_map(&reply.body().deserialize()?));
        }
        self.conn = Some(conn);
        Ok(out)
    }
}

impl Scanner for UPower {
    fn prefix(&self) -> &'static str {
        "up"
    }

    fn owns(&self, id: &str) -> bool {
        id.starts_with("up:") || id.starts_with("bt:")
    }

    fn source(&self) -> &'static str {
        "UPower"
    }

    fn scan(&mut self, _taken: &[Scanned]) -> Vec<Scanned> {
        match self.devices() {
            Ok(list) => {
                if std::mem::take(&mut self.failing) {
                    log::info!("[upower] available again");
                }
                let salt = self.salt.get_or_insert_with(machine_id);
                list.iter().filter_map(|p| scanned(p, salt)).collect()
            }
            Err(e) => {
                if !std::mem::replace(&mut self.failing, true) {
                    log::warn!("[upower] cannot read devices: {e}");
                }
                Vec::new()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mouse() -> Props {
        Props {
            kind: 5,
            present: true,
            percentage: 80.0,
            state: 2,
            battery_level: 1,
            model: "BT Mouse".into(),
            native_path: "/org/bluez/hci0/dev_00_11_22_33_44_55".into(),
            serial: "00:11:22:33:44:55".into(),
            ..Default::default()
        }
    }

    #[test]
    fn bluetooth_mouse_is_found_without_its_address() {
        let s = scanned(&mouse(), "salt").unwrap();
        assert!(s.id.starts_with("bt:") && s.id.len() == 19, "{}", s.id);
        assert!(!s.id.contains("00_11") && !s.id.contains("0011"));
        assert_eq!((s.name.as_str(), s.kind, s.connected, s.reading, s.charging), ("BT Mouse", DeviceKind::Mouse, true, Some(Reading::Percent(80)), false));
        // Stable for one installation, different on another.
        assert_eq!(scanned(&mouse(), "salt").unwrap().id, s.id);
        assert_ne!(scanned(&mouse(), "other").unwrap().id, s.id);
    }

    #[test]
    fn computer_power_sources_are_skipped() {
        let laptop = Props { kind: 2, power_supply: true, percentage: 50.0, native_path: "BAT0".into(), ..Default::default() };
        let line = Props { kind: 1, power_supply: true, native_path: "AC".into(), ..Default::default() };
        let ups = Props { kind: 3, native_path: "ups".into(), ..Default::default() };
        assert!([laptop, line, ups].iter().all(|p| scanned(p, "").is_none()));
    }

    #[test]
    fn kernel_battery_with_coarse_level_and_charging() {
        let pad = Props { kind: 12, present: true, percentage: 55.0, state: 1, battery_level: 6, native_path: "ps-controller-battery-aa:bb".into(), ..Default::default() };
        let s = scanned(&pad, "").unwrap();
        assert!(s.id.starts_with("up:"));
        assert_eq!((s.name.as_str(), s.kind, s.reading, s.charging), ("Wireless device", DeviceKind::Gamepad, Some(Reading::Step(Level::Medium)), true));
    }

    #[test]
    fn no_value_before_the_device_reports() {
        let fresh = Props { state: 0, percentage: 0.0, ..mouse() };
        assert_eq!(scanned(&fresh, "").unwrap().reading, None);
        let odd = Props { percentage: 250.0, ..mouse() };
        assert_eq!(scanned(&odd, "").unwrap().reading, None);
    }

    #[test]
    fn hash_is_fixed() {
        // FNV-1a test vector; IDs must never change between versions.
        assert_eq!(fnv1a(&["a"]), 0xaf63_dc4c_8601_ec8c);
    }
}
