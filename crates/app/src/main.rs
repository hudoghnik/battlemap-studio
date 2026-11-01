//! Battlemap Studio — desktop battlemap editor (egui + eframe).

mod app;
mod canvas;
mod paths;
mod theme;
mod ui;

use battlemap_core::assets::PlaceholderAssets;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let assets_dir = paths::assets_root();
    std::fs::create_dir_all(paths::placeholders_dir(&assets_dir)).ok();
    let _ = PlaceholderAssets::write_all(&paths::placeholders_dir(&assets_dir));

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([960.0, 640.0])
            .with_title("Battlemap Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "Battlemap Studio",
        native_options,
        Box::new(move |cc| Ok(Box::new(app::BattlemapApp::new(cc, assets_dir)))),
    )
}
