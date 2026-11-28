// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// The strip renderer, scanners and shell events are not used on Linux until the port's later
// stages (UPower scanner, system events, panel applets). Remove this line then.
#![cfg_attr(target_os = "linux", allow(dead_code))]

mod app;
mod battery;
mod commands;
mod indicators;
mod logging;
mod notifications;
mod platform;
mod settings;
mod shell;
mod tray;
mod window;

fn main() {
    app::run();
}
