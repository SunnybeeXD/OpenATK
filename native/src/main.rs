#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod bitmouse;
mod compx;
mod driver;
mod hid;
#[cfg(test)]
mod mock;
#[cfg(windows)]
mod hid_windows;
mod registry;
#[cfg_attr(not(windows), allow(dead_code))]
mod ui_logic;

fn main() {
    if let Err(e) = app::run() {
        eprintln!("{e}");
    }
}
