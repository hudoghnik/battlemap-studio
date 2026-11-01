//! Battlemap Studio — desktop battlemap editor (egui + eframe).

mod app;
mod canvas;

use std::path::PathBuf;

use battlemap_core::assets::PlaceholderAssets;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let assets_dir = assets_root();
    std::fs::create_dir_all(assets_dir.join("assets/placeholders")).ok();
    let _ = PlaceholderAssets::write_all(&assets_dir.join("assets/placeholders"));

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("Battlemap Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "Battlemap Studio",
        native_options,
        Box::new(move |cc| Ok(Box::new(app::BattlemapApp::new(cc, assets_dir)))),
    )
}

fn assets_root() -> PathBuf {
    if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
        let p = PathBuf::from(manifest);
        if p.join("assets/placeholders").exists() || p.parent().is_some() {
            return p.parent().unwrap_or(&p).to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
