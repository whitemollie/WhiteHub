# For developers

You do not need any of this to use WhiteHub: download the installer from [Releases](../../releases).

## Build

Requires Windows 11 x64, Rust (stable, MSVC) and Node.js 22+.

```powershell
npm ci
npm run tauri dev                                  # development
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build                                # release build and installer
```

Release builds are made with `RUSTFLAGS="--remap-path-prefix=$env:USERPROFILE\.cargo=cargo"`, so that they contain no local folder names.

### Linux

Tested on Kubuntu 26.04 (KDE Plasma, Wayland). Code that differs between the systems is in `src-tauri/src/platform/`.

```bash
sudo apt install build-essential pkg-config curl file libwebkit2gtk-4.1-dev libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev libudev-dev nodejs npm
npm ci
npm run tauri build -- --bundles deb,rpm           # appimage downloads extra tools
```

Release builds are made with `RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=$PWD=whitehub"`, so that they contain no local folder names.

The packages install `src-tauri/linux/70-whitehub.rules`, which lets the user at the screen open the supported receivers. Without a package, copy it to `/etc/udev/rules.d/` and run `sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw`.

The packages also install the panel applets: on KDE Plasma add the widget "WhiteHub" to the panel, on GNOME enable the extension "WhiteHub" in Extensions. To try a changed widget without a package, copy `src-tauri/linux/plasma/com.whitehub.panel` to `~/.local/share/plasma/plasmoids/` and restart the shell with `systemctl --user restart plasma-plasmashell`.

## Add a device

Protocols of the supported devices: [docs/PROTOCOLS.md](docs/PROTOCOLS.md).

1. Implement `battery::provider::Provider` in a new module under `src-tauri/src/battery`.
2. Register it in `app.rs` and add its ID to `settings::DEVICE_IDS`. For a source that finds many devices by itself, implement `battery::scanner::Scanner` instead.
3. Match exact USB IDs, send read-only queries only, and validate every reply. Never probe unknown devices.
4. Add unit tests with replies captured from real hardware, without serial numbers.

Not a programmer? [Request a device](../../issues/new?template=device-request.yml) instead.
