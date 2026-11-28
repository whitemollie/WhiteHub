<div align="center">

<img src="assets/app-icon.svg" width="112" alt="WhiteHub logo">

# WhiteHub

**Battery levels of your wireless gear, right on the Windows 11 taskbar and the Linux panel.**

No vendor apps in the background. No drivers. No network access.

![Release](https://img.shields.io/badge/release-v0.2.5-0078D4?style=flat-square)
![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20Linux-0078D4?style=flat-square)
![License](https://img.shields.io/badge/license-GPL--3.0-22C55E?style=flat-square)
[![CI](https://github.com/whitemollie/WhiteHub/actions/workflows/ci.yml/badge.svg)](https://github.com/whitemollie/WhiteHub/actions/workflows/ci.yml)

**English** | [Русский](README.ru.md)

### [Download](../../releases) · [What's new](CHANGELOG.md) · [Report an issue](../../issues/new/choose)

[Highlights](#highlights) · [Preview](#preview) · [Quick start](#quick-start) · [Find your device](#find-your-device) · [Devices](#devices) · [FAQ](#faq) · [Privacy](#privacy)

<br>

<img src="assets/screenshots/strip.png" width="430" alt="Battery strip on the taskbar">

</div>

## Highlights

| Feature | What you get |
|---|---|
| **Found by itself** | Connect a supported device and it appears, with nothing to set up |
| **Always in sight** | Battery levels sit next to the clock, so you never have to open another app |
| **Charging status** | A bolt appears when a device is on its cable |
| **Timely alerts** | Low battery, connected and disconnected, with do not disturb |
| **Your look** | Dark and light themes, custom colours, seven icon styles |
| **Lightweight** | One background process; the window is loaded only while it is open |
| **Private** | No telemetry, accounts or network requests |

## Preview

<div align="center">

| Dashboard | Light theme |
|:---:|:---:|
| <img src="assets/screenshots/dashboard.png" width="400" alt="Dashboard"> | <img src="assets/screenshots/dashboard-light.png" width="400" alt="Dashboard in the light theme"> |
| **Devices** | **Appearance** |
| <img src="assets/screenshots/devices.png" width="400" alt="Devices page"> | <img src="assets/screenshots/appearance.png" width="400" alt="Appearance page"> |

<sub>Shown with example devices.</sub>

</div>

## Quick start

### Windows 11

1. Download `WhiteHub_x.y.z_x64-setup.exe` from [Releases](../../releases).
2. Run it. It installs for your user only and needs no administrator rights.
3. Connect a [supported device](#devices). Its battery appears on the taskbar by itself.

> [!NOTE]
> The installer is not code-signed, so Windows SmartScreen may warn about an unknown publisher.

### Linux

1. Download the package for your system from [Releases](../../releases): `.deb` for Ubuntu, Debian, Mint or Kali, `.rpm` for Fedora or openSUSE.
2. Install it, for example `sudo apt install ./WhiteHub_x.y.z_amd64.deb` or `sudo dnf install ./WhiteHub-x.y.z-1.x86_64.rpm`.
3. Start WhiteHub from the application menu and press **Appearance → Add to panel**:
   - KDE Plasma: the strip appears left of the system tray;
   - GNOME: the extension is enabled; right after installing, sign out and in once first;
   - other desktops: battery levels are shown as tray icons.

> [!NOTE]
> Linux packages are attached to releases from the next version on. Until then, build from source: [CONTRIBUTING.md](CONTRIBUTING.md#linux).

## Find your device

There is nothing to search for or add: WhiteHub looks by itself, when it starts and whenever something is connected.

| Your device | What to do |
|---|---|
| Bluetooth | Connect it. If Windows (*Settings → Bluetooth & devices*) or the battery applet of your Linux desktop shows its battery, WhiteHub shows it too |
| 2.4 GHz dongle of a supported model | Plug in the dongle and switch the device on |
| 2.4 GHz dongle of another model | Not supported yet: press **Devices → My device is missing → Create file** and [request it](../../issues/new?template=device-request.yml) |
| Another mouse of a supported vendor | Enter its product ID under **Devices → My device is missing** (untested) |
| Xbox controller (Windows) | Connect it wirelessly and switch it on |
| Game controller (Linux) | Connect it; it appears if its driver reports a battery |

## Devices

| Device | Connection | Status |
|---|---|---|
| Any Bluetooth device whose battery Windows shows | Bluetooth | Tested with a mouse |
| Bluetooth devices and controllers whose battery Linux shows (UPower) | Bluetooth, USB | Untested |
| WLmouse Beast G | 2.4 GHz `36A7:A860`, cable `36A7:A861` | Tested on Windows and Linux |
| HyperX Cloud III **S** Wireless | 2.4 GHz `03F0:06BE` | Tested on Windows and Linux |
| HyperX Cloud III S Wireless, other dongle | 2.4 GHz `03F0:02CC` | Untested |
| Xbox wireless controllers (battery steps, Windows) | XInput | Untested |
| Other WLmouse mice | Product ID entered by hand | Untested |

> [!IMPORTANT]
> Devices on their own 2.4 GHz dongle need support for that model, because every vendor uses its own protocol.

## FAQ

<details>
<summary><b>Why does my mouse show an old value?</b></summary>

A sleeping mouse does not report its battery. WhiteHub shows the last known value dimmed and tries again. Move the mouse and press **Refresh now**.
</details>

<details>
<summary><b>Which Bluetooth devices work?</b></summary>

Those whose level Windows itself shows in *Settings → Bluetooth & devices*. WhiteHub reads that number and sends nothing to the device. The Windows property is not officially documented.
</details>

<details>
<summary><b>Which Linux desktops are supported?</b></summary>

KDE Plasma 6 (tested on Kubuntu 26.04) and GNOME 46 or later (tested on Ubuntu 26.04 with GNOME 50) show the strip in the panel. Other desktops show tray icons if they support them. Tested under Wayland; Fedora and X11 sessions are untested. The packages also install a udev rule, so that the supported receivers can be read without administrator rights.
</details>

<details>
<summary><b>The WhiteHub tray icon is hidden. Where is it?</b></summary>

Windows hides new icons under `^`. Turn it on in *Settings → Personalization → Taskbar → Other system tray icons*.
</details>

<details>
<summary><b>Is the taskbar strip an official Windows feature?</b></summary>

No. It is a small window placed inside the taskbar. If a Windows update breaks that, WhiteHub switches to tray icons.
</details>

<details>
<summary><b>What has not been tested?</b></summary>

On Windows: sleep and hibernation, several monitors, a light taskbar and an auto-hiding taskbar. Only the primary taskbar is used. On Linux: Bluetooth devices, game controllers, Fedora and openSUSE, X11 sessions, and desktops other than KDE Plasma and GNOME. Linux was tested in virtual machines.
</details>

<details>
<summary><b>How much memory does it use?</b></summary>

About 7 MB of private memory in the background once the window has been used (measured with 0.1.7). While the window is open, WebView2 adds about 165 MB (measured with 0.1.0). On Linux, about 166 MB with the window open (measured in a virtual machine).
</details>

<details>
<summary><b>How do I uninstall it?</b></summary>

Windows: *Settings → Apps → WhiteHub*. The uninstaller asks whether to delete settings and logs. Linux: `sudo apt remove white-hub` or `sudo dnf remove white-hub`; settings stay in your home folder.
</details>

## Privacy

WhiteHub sends only read-only battery queries, and only to the USB receivers listed above or to one you choose by its product ID. Bluetooth levels come from Windows or, on Linux, from UPower. Settings live in `%APPDATA%\com.whitehub.desktop`, logs in `%LOCALAPPDATA%\com.whitehub.desktop`; on Linux in `~/.config/com.whitehub.desktop` and `~/.local/share/com.whitehub.desktop/logs`. The Linux udev rule opens only the receivers listed above. Vulnerabilities: [SECURITY.md](SECURITY.md).

## For developers

Users only need the installer. Building from source and adding devices: [CONTRIBUTING.md](CONTRIBUTING.md). Device protocols: [docs/PROTOCOLS.md](docs/PROTOCOLS.md).

## Licence

[GPL-3.0](LICENSE), © 2026 whitemollie. Protocol sources and credits: [CREDITS.md](CREDITS.md).

<sub>WhiteHub is an independent project. It is not affiliated with or endorsed by any device manufacturer.</sub>
