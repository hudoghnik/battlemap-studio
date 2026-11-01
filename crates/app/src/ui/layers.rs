use eframe::egui;

use crate::app::BattlemapApp;

#[derive(Debug, Clone, Copy, Default)]
pub struct LayerLocks {
    pub background: bool,
    pub floor: bool,
    pub walls: bool,
    pub objects: bool,
    pub lights: bool,
}

pub fn show_layers_panel(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Layers").strong());
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Visibility toggles rendering; lock prevents edits (stub).")
            .weak()
            .size(11.0),
    );
    ui.add_space(6.0);

    layer_row(
        ui,
        "Background",
        &mut app.layers.background,
        &mut app.layer_locks.background,
    );
    layer_row(ui, "Floor", &mut app.layers.floor, &mut app.layer_locks.floor);
    layer_row(ui, "Walls", &mut app.layers.walls, &mut app.layer_locks.walls);
    layer_row(
        ui,
        "Objects",
        &mut app.layers.objects,
        &mut app.layer_locks.objects,
    );
    layer_row(ui, "Lights", &mut app.layers.lights, &mut app.layer_locks.lights);
    ui.horizontal(|ui| {
        ui.checkbox(&mut app.layers.grid, "Grid overlay");
    });
}

fn layer_row(ui: &mut egui::Ui, name: &str, visible: &mut bool, locked: &mut bool) {
    ui.horizontal(|ui| {
        ui.checkbox(visible, name);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let lock_label = if *locked { "🔒" } else { "🔓" };
            if ui.small_button(lock_label).on_hover_text("Lock layer (roadmap)").clicked() {
                *locked = !*locked;
            }
        });
    });
}
