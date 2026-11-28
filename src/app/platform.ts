// Texts that differ between Windows and Linux. The backend reports the platform in `AppInfo`.
import { state } from "./store";

export type Platform = "windows" | "linux";

export const isLinux = () => state.app?.platform === "linux";

/** Settings of the strip apply: always on Windows, on Linux while a panel applet shows it. */
export const hasStrip = () => !isLinux() || state.app?.stripAvailable === true;

const TEXT = {
  windows: {
    about: "Shows the battery levels of wireless devices on the Windows taskbar.",
    supported: "Bluetooth devices whose battery Windows knows · Xbox controllers",
    method: "for everything else the level Windows itself reports.",
    emptyBluetooth: "Bluetooth: any device whose battery Windows shows",
    emptyGamepads: "Xbox wireless controllers",
    missing: "Bluetooth devices appear if Windows shows their battery under Settings, Bluetooth & devices.",
    reported: "Reported by Windows",
    forget: "Remove from WhiteHub. The device stays paired in Windows.",
    kind: "Sets the icon, if Windows reports the wrong type.",
    showInIndicator: "Show on taskbar",
    autostart: "Start with Windows",
    indicator: "Taskbar indicator",
  },
  linux: {
    about: "Shows the battery levels of wireless devices in the panel.",
    supported: "Bluetooth devices and game controllers whose battery the system knows",
    method: "for everything else the level the system reports through UPower.",
    emptyBluetooth: "Bluetooth: any device whose battery the system shows",
    emptyGamepads: "Game controllers whose driver reports a battery",
    missing: "Bluetooth devices and game controllers appear if the system shows their battery, for example in the battery applet of the panel.",
    reported: "Reported by the system",
    forget: "Remove from WhiteHub. The device stays paired in the system.",
    kind: "Sets the icon, if the system reports the wrong type.",
    showInIndicator: "Show in the panel",
    autostart: "Start at sign-in",
    indicator: "Panel indicator",
  },
};

export const text = () => TEXT[isLinux() ? "linux" : "windows"];
