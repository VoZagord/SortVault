#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod drives;
mod error;
mod gui;
mod i18n;
mod safety;
mod sorter;

fn main() {
    if let Err(err) = gui::run_gui() {
        eprintln!("GUI error: {err}");
        std::process::exit(1);
    }
}
