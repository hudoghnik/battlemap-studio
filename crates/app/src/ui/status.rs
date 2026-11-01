use eframe::egui;

use crate::app::BattlemapApp;
use crate::canvas::ToolMode;

pub fn show_status_bar(app: &BattlemapApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(&app.status_message)
                .size(12.0)
                .color(egui::Color32::from_gray(200)),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some((gx, gy)) = app.canvas.hover_grid {
                ui.label(
                    egui::RichText::new(format!("Cursor: ({gx:.2}, {gy:.2})"))
                        .weak()
                        .size(12.0),
                );
            }
            ui.label(
                egui::RichText::new(format!(
                    "Grid: {}×{}",
                    app.doc.width, app.doc.height
                ))
                .weak()
                .size(12.0),
            );
            ui.label(
                egui::RichText::new(format!("Zoom: {:.0}%", app.canvas.zoom * 100.0))
                    .weak()
                    .size(12.0),
            );
            ui.label(
                egui::RichText::new(format!("Tool: {}", tool_label(app.tool)))
                    .weak()
                    .size(12.0),
            );
        });
    });
}

fn tool_label(tool: ToolMode) -> &'static str {
    match tool {
        ToolMode::FloorBrush => "Floor",
        ToolMode::Wall => "Wall",
        ToolMode::Door => "Door",
        ToolMode::Object => "Object",
        ToolMode::Light => "Light",
        ToolMode::Select => "Select",
        ToolMode::Pan => "Pan",
        ToolMode::Erase => "Erase",
    }
}
