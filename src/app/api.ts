import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type DeviceKind = "mouse" | "keyboard" | "headset" | "gamepad" | "other";
export type Level = "empty" | "low" | "medium" | "full";
export type Status = "unknown" | "online" | "asleep" | "off" | "disconnected" | "error" | "disabled";

export interface Device {
  id: string;
  name: string;
  defaultName: string;
  known: boolean;
  discovered: boolean;
  kind: DeviceKind;
  connection: string;
  status: Status;
  percent: number | null;
  level: Level | null;
  charging: boolean;
  millivolts: number | null;
  lastUpdate: number | null;
  lastAttempt: number | null;
  source: string;
  hardware: string | null;
  product: string | null;
  error: string | null;
  enabled: boolean;
}

export type ThemeMode = "dark" | "light";
export type IndicatorMode = "taskbar" | "tray";
export type Colorize = "off" | "lowOnly" | "all";
export type IconSet = "fluent" | "alternate" | "text" | "filled" | "battery" | "ring" | "hidden";
export type ChargeMark = "bolt" | "boltOutline" | "plug" | "plus" | "hidden";

export interface Colors {
  accent: string | null;
  background: string | null;
  card: string | null;
  text: string | null;
  textMuted: string | null;
  high: string | null;
  mid: string | null;
  low: string | null;
}

export interface DeviceSettings {
  enabled: boolean;
  name: string | null;
  productId: string | null;
  notifyLow: boolean;
  lowThreshold: number;
  showInIndicator: boolean;
  customIcon: string | null;
  iconSet: IconSet | null;
  kind: DeviceKind | null;
  known: { name: string; kind: DeviceKind } | null;
}

export interface Settings {
  version: number;
  pollIntervalMinutes: number;
  autostart: boolean;
  debugLogging: boolean;
  appearance: {
    mode: ThemeMode;
    colors: Colors;
    opacity: number;
    iconSet: IconSet;
    highThreshold: number;
    lowThreshold: number;
  };
  indicators: { mode: IndicatorMode; colorize: Colorize; chargeMark: ChargeMark };
  notifications: { doNotDisturb: boolean; onConnect: boolean; onDisconnect: boolean; onLow: boolean };
  devices: Record<string, DeviceSettings>;
  ui: { lastPage: string };
}

export interface AppInfo {
  version: string;
  stripAvailable: boolean | null;
  platform: "windows" | "linux";
}

export interface FullState {
  devices: Device[];
  settings: Settings;
  app: AppInfo;
  initialPage: string | null;
}

export const api = {
  getState: () => invoke<FullState>("get_state"),
  updateSettings: (settings: Settings) => invoke<Settings>("update_settings", { settings }),
  defaultSettings: () => invoke<Settings>("default_settings"),
  refresh: (id?: string) => invoke<void>("refresh", { id: id ?? null }),
  windowReady: () => invoke<void>("window_ready"),
  closeWindow: () => invoke<void>("close_window"),
  forgetDevice: (id: string) => invoke<Settings>("forget_device", { id }),
  exportDeviceRequest: () => invoke<string>("export_device_request"),
  exportDiagnostics: () => invoke<string>("export_diagnostics"),
  openLogsFolder: () => invoke<void>("open_logs_folder"),
  quit: () => invoke<void>("quit"),
  addToPanel: () => invoke<string>("add_to_panel"),
  onDevices: (cb: (d: Device[]) => void): Promise<UnlistenFn> => listen<Device[]>("devices", (e) => cb(e.payload)),
  onSettings: (cb: (s: Settings) => void): Promise<UnlistenFn> => listen<Settings>("settings", (e) => cb(e.payload)),
  onNavigate: (cb: (page: string) => void): Promise<UnlistenFn> => listen<string>("navigate", (e) => cb(e.payload)),
  /** Linux: the window is about to close (true) or was reopened while closing (false). */
  onClosing: (cb: (closing: boolean) => void): Promise<UnlistenFn> => listen<boolean>("closing", (e) => cb(e.payload)),
};
