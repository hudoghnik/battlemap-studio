use eframe::egui;
use egui::color_picker::color_edit_button_srgb;

use crate::app::BattlemapApp;
use crate::canvas::{CanvasAction, ToolMode};
use battlemap_core::{MapCommand, ObjectId};

pub fn show_inspector(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Properties").strong());
    ui.add_space(6.0);

    if let Some(id) = app.selected_object {
        show_object_inspector(app, ui, id);
        return;
    }
    if let Some(id) = app.selected_light {
        show_light_inspector(app, ui, id);
        return;
    }

    match app.tool {
        ToolMode::FloorBrush => show_floor_inspector(app, ui),
        ToolMode::Wall => {
            ui.label("Click grid corners to place wall segments along cell edges.");
            ui.label(format!("Chain points: {}", app.wall_chain.len()));
        }
        ToolMode::Door => {
            ui.checkbox(&mut app.door_closed, "Door closed (blocks sight when closed)");
            ui.label("Click an existing wall segment to toggle a portal.");
        }
        ToolMode::Object => show_object_tool_inspector(app, ui),
        ToolMode::Light => show_light_tool_inspector(app, ui),
        ToolMode::Select => {
            ui.label("Click an object or light to inspect it here.");
            ui.label("Drag to move; Delete removes selection.");
        }
        ToolMode::Pan => {
            ui.label("Drag on the canvas to pan. Scroll wheel zooms.");
        }
        ToolMode::Erase => {
            ui.label("Click wall segments to remove them.");
        }
    }

    if let Some(bg) = app.doc.background.clone() {
        ui.add_space(10.0);
        ui.separator();
        ui.label(egui::RichText::new("Background map").strong());
        ui.label(format!("Asset: {}", bg.asset_id));
        let mut opacity = bg.opacity;
        if ui
            .add(egui::Slider::new(&mut opacity, 0.1..=1.0).text("Opacity"))
            .changed()
        {
            let before = app.doc.background.clone();
            let mut after = bg.clone();
            after.opacity = opacity;
            app.history.execute(
                &mut app.doc,
                MapCommand::SetBackground {
                    before,
                    after: Some(after),
                },
            );
        }
        if ui.button("Clear background").clicked() {
            let before = app.doc.background.clone();
            app.history.execute(
                &mut app.doc,
                MapCommand::SetBackground {
                    before,
                    after: None,
                },
            );
        }
    }
}

fn show_floor_inspector(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.label("Floor texture");
    egui::ComboBox::from_id_source("floor_tex")
        .selected_text(&app.selected_floor_texture)
        .show_ui(ui, |ui| {
            for entry in app.assets.floors().collect::<Vec<_>>() {
                ui.selectable_value(
                    &mut app.selected_floor_texture,
                    entry.id.clone(),
                    &entry.name,
                );
            }
        });
    ui.add_space(8.0);
    ui.label(format!("Map: {}×{} cells", app.doc.width, app.doc.height));
    ui.label(format!("Export PPI: {} px/cell", app.doc.pixels_per_grid));
}

fn show_object_tool_inspector(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.label("Object sprite");
    egui::ComboBox::from_id_source("obj_sprite")
        .selected_text(&app.selected_object_asset)
        .show_ui(ui, |ui| {
            for entry in app.assets.objects().collect::<Vec<_>>() {
                ui.selectable_value(
                    &mut app.selected_object_asset,
                    entry.id.clone(),
                    &entry.name,
                );
            }
        });
    ui.checkbox(&mut app.object_blocks_light, "Blocks light (objects_line_of_sight)");
    if ui.button("Import user PNG…").clicked() {
        app.import_user_png();
    }
}

fn show_light_tool_inspector(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.add(egui::Slider::new(&mut app.light_radius, 0.5..=12.0).text("Radius (cells)"));
    ui.add(
        egui::Slider::new(&mut app.light_intensity, 0.2..=2.0).text("Intensity"),
    );
    ui.horizontal(|ui| {
        ui.label("Color");
        let mut rgb = app.light_color_rgb;
        color_edit_button_srgb(ui, &mut rgb);
        app.light_color_rgb = rgb;
    });
}

fn show_object_inspector(app: &mut BattlemapApp, ui: &mut egui::Ui, id: ObjectId) {
    let Some(before) = app.doc.objects.iter().find(|o| o.id == id).cloned() else {
        ui.label("Object not found.");
        return;
    };
    let mut after = before.clone();

    ui.label(format!("Position: ({:.2}, {:.2})", after.x, after.y));
    ui.add(
        egui::Slider::new(&mut after.rotation, -3.14..=3.14).text("Rotation (rad)"),
    );
    ui.add(egui::Slider::new(&mut after.scale, 0.25..=3.0).text("Scale"));
    egui::ComboBox::from_id_source("sel_obj_asset")
        .selected_text(&after.asset_id)
        .show_ui(ui, |ui| {
            for entry in app.assets.objects().collect::<Vec<_>>() {
                ui.selectable_value(&mut after.asset_id, entry.id.clone(), &entry.name);
            }
        });
    ui.checkbox(&mut after.blocks_light, "Blocks light");

    if after != before {
        app.history.execute(
            &mut app.doc,
            MapCommand::UpdateObject { id, before, after },
        );
    }

    ui.add_space(8.0);
    if ui.button("Rotate +15°").clicked() {
        app.handle_canvas_action(CanvasAction::RotateObject {
            id,
            delta: 15.0_f32.to_radians(),
        });
    }
    if ui.button("Delete object").clicked() {
        app.handle_canvas_action(CanvasAction::DeleteSelection);
    }
}

fn show_light_inspector(app: &mut BattlemapApp, ui: &mut egui::Ui, id: ObjectId) {
    let Some(before) = app.doc.lights.iter().find(|l| l.id == id).cloned() else {
        ui.label("Light not found.");
        return;
    };
    let mut after = before.clone();

    ui.label(format!("Position: ({:.2}, {:.2})", after.x, after.y));
    ui.add(egui::Slider::new(&mut after.radius, 0.5..=12.0).text("Radius"));
    ui.add(egui::Slider::new(&mut after.intensity, 0.2..=2.0).text("Intensity"));
    ui.horizontal(|ui| {
        ui.label("Color");
        color_edit_button_srgb(ui, &mut after.color_rgb);
    });

    if after != before {
        app.history.execute(
            &mut app.doc,
            MapCommand::UpdateLight { id, before, after },
        );
    }

    ui.add_space(8.0);
    if ui.button("Delete light").clicked() {
        app.handle_canvas_action(CanvasAction::DeleteSelection);
    }
}
