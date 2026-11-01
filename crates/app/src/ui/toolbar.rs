use eframe::egui;

use crate::app::BattlemapApp;

pub fn show_toolbar(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Battlemap Studio").strong().size(16.0));
        ui.separator();
        if ui.button("📄 New").on_hover_text("New map (Ctrl+N)").clicked() {
            app.new_map(20, 15);
        }
        if ui.button("📂 Open").on_hover_text("Open project (Ctrl+O)").clicked() {
            app.open_project();
        }
        if ui.button("🏠 Room").on_hover_text("Insert empty room with walls + door").clicked() {
            app.insert_empty_room();
        }
        if ui.button("💾 Save").on_hover_text("Save (Ctrl+S)").clicked() {
            app.save_project_dialog();
        }
        if ui
            .button("💾 Save As")
            .on_hover_text("Save As (Ctrl+Shift+S)")
            .clicked()
        {
            app.save_as_project();
        }
        ui.separator();
        if ui
            .add_enabled(app.history.can_undo(), egui::Button::new("↩ Undo"))
            .on_hover_text("Undo (Ctrl+Z)")
            .clicked()
        {
            app.history.undo(&mut app.doc);
        }
        if ui
            .add_enabled(app.history.can_redo(), egui::Button::new("↪ Redo"))
            .on_hover_text("Redo (Ctrl+Y)")
            .clicked()
        {
            app.history.redo(&mut app.doc);
        }
        ui.separator();
        if ui.button("🖼 PNG").on_hover_text("Export PNG").clicked() {
            app.export_png();
        }
        if ui.button("📋 UVTT").on_hover_text("Export Universal VTT").clicked() {
            app.export_uvtt();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(path) = &app.project_path {
                ui.label(
                    egui::RichText::new(path.file_name().and_then(|s| s.to_str()).unwrap_or("…"))
                        .weak()
                        .size(12.0),
                );
            } else {
                ui.label(egui::RichText::new("Untitled").weak().size(12.0));
            }
        });
    });
}
