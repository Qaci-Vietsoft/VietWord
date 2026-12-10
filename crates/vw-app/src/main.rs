//! `vietword`: opens the VietWord window, with the `.docx` given on the command line if any.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use eframe::egui;

fn main() -> eframe::Result {
    let path = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VietWord")
            .with_app_id("vn.vietsoft.vietword")
            .with_inner_size([1366.0, 860.0])
            .with_min_inner_size([980.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "VietWord",
        options,
        Box::new(move |cc| Ok(Box::new(vw_app::app::VietWordApp::new(cc, path)))),
    )
}
