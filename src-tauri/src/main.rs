// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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
