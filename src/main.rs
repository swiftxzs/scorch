#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod backdrop;
mod hid;
mod hid_real;
mod keys;
mod macros;
mod mouse;
mod pages;
mod theme;

fn main() -> eframe::Result<()> {
    app::run()
}
