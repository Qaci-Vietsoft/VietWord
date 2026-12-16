//! `vietword`: opens the VietWord window, with the `.docx` given on the command line if any.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use eframe::egui;

/// The VietWord logo for the title bar and the task bar, rendered from the design system's SVG
/// by tools/brand/make-icon.ps1.
fn icon() -> Option<egui::IconData> {
    let png = include_bytes!("../assets/brand/vietword-256.png");
    let img = image::load_from_memory(png).ok()?.to_rgba8();
    Some(egui::IconData {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    })
}

fn main() -> eframe::Result {
    let path = std::env::args_os().nth(1).map(PathBuf::from);
    let mut viewport = egui::ViewportBuilder::default();
    if let Some(icon) = icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport: viewport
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
