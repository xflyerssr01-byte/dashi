#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dashboard;
mod editor;
mod highlight;
mod icons;
mod library;
mod markdown;
mod model;
mod overlays;
mod planner;
mod runner;
mod sidebar;
mod theme;
mod widgets;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Planme")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1040.0, 600.0])
        .with_app_id("planme");
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Planme",
        options,
        Box::new(|cc| Ok(Box::new(app::PlanmeApp::new(cc)))),
    )
}
