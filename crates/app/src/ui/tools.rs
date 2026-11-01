use eframe::egui;

use crate::app::BattlemapApp;
use crate::canvas::ToolMode;
use crate::theme::tool_button;

pub fn show_tools_palette(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Tools").strong());
    ui.add_space(4.0);

    let tools: &[(ToolMode, &str, &str)] = &[
        (ToolMode::FloorBrush, "🟫 Floor", "Paint floor cells with the chosen texture"),
        (ToolMode::Wall, "🧱 Wall", "Click grid corners to chain wall segments"),
        (ToolMode::Door, "🚪 Door", "Click a wall segment to add/remove a portal"),
        (ToolMode::Object, "📦 Object", "Place a sprite on the map"),
        (ToolMode::Light, "💡 Light", "Place a light source"),
        (ToolMode::Select, "👆 Select", "Select and move objects or lights"),
        (ToolMode::Pan, "✋ Pan", "Drag to pan the canvas view"),
    ];

    ui.vertical(|ui| {
        ui.set_width(132.0);
        for (mode, label, tip) in tools {
            let selected = app.tool == *mode;
            if tool_button(ui, selected, label, tip).clicked() {
                app.tool = *mode;
            }
        }
    });

    ui.add_space(8.0);
    ui.separator();
    if tool_button(
        ui,
        app.tool == ToolMode::Erase,
        "🧹 Erase",
        "Click wall segments to remove them",
    )
    .clicked()
    {
        app.tool = ToolMode::Erase;
    }

    if app.tool == ToolMode::Wall {
        ui.add_space(8.0);
        if ui.button("Finish wall chain").clicked() {
            app.wall_chain.clear();
        }
    }
}
