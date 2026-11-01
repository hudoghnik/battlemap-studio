use eframe::egui;

use battlemap_core::{
    generate_into_document, GenerateParams, GeneratePreset, LayoutKind, MapCommand, Density,
};

use crate::app::BattlemapApp;

pub fn show_generate_panel(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Generate").strong());
    ui.add_space(4.0);

    let mut params = app.generate_params.clone();

    egui::ComboBox::from_id_source("gen_preset")
        .selected_text(params.preset.label())
        .show_ui(ui, |ui| {
            for preset in GeneratePreset::ALL {
                ui.selectable_value(&mut params.preset, preset, preset.label());
            }
        });

    if !params.preset.layout_locked() {
        ui.checkbox(&mut params.layout_override, "Override layout");
        if params.layout_override {
            egui::ComboBox::from_id_source("gen_layout")
                .selected_text(layout_label(params.layout))
                .show_ui(ui, |ui| {
                    for layout in LAYOUTS {
                        ui.selectable_value(&mut params.layout, layout, layout_label(layout));
                    }
                });
        }
    }

    ui.horizontal(|ui| {
        ui.add(
            egui::DragValue::new(&mut params.width)
                .range(5..=100)
                .prefix("W "),
        );
        ui.add(
            egui::DragValue::new(&mut params.height)
                .range(5..=100)
                .prefix("H "),
        );
    });

    ui.horizontal(|ui| {
        ui.label("Density");
        for d in Density::ALL {
            ui.selectable_value(&mut params.density, d, d.label());
        }
    });

    ui.horizontal(|ui| {
        ui.label("Seed");
        ui.text_edit_singleline(&mut params.seed);
        if ui.button("Randomize").clicked() {
            params.seed = format!("{}", rand_seed_from_time());
        }
    });

    preset_controls(ui, &mut params);

    app.generate_params = params.clone();

    ui.add_space(6.0);
    if ui.button("Generate map").clicked() {
        run_generate(app, &params);
    }
}

fn rand_seed_from_time() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

const LAYOUTS: [LayoutKind; 8] = [
    LayoutKind::Linear,
    LayoutKind::Hub,
    LayoutKind::Branch,
    LayoutKind::Cross,
    LayoutKind::ArenaMirror,
    LayoutKind::Bsp,
    LayoutKind::Cave,
    LayoutKind::OutdoorVoronoi,
];

fn layout_label(l: LayoutKind) -> &'static str {
    match l {
        LayoutKind::Linear => "Linear",
        LayoutKind::Hub => "Hub",
        LayoutKind::Branch => "Branch",
        LayoutKind::Cross => "Cross",
        LayoutKind::ArenaMirror => "Arena mirror",
        LayoutKind::Bsp => "BSP",
        LayoutKind::Cave => "Cave",
        LayoutKind::OutdoorVoronoi => "Outdoor Voronoi",
    }
}

fn preset_controls(ui: &mut egui::Ui, params: &mut GenerateParams) {
    ui.add_space(6.0);
    match params.preset {
        GeneratePreset::RandomRooms => {}
        GeneratePreset::Tavern => {
            ui.add(
                egui::Slider::new(&mut params.tavern.tables, 2..=24).text("Tables"),
            );
            ui.checkbox(&mut params.tavern.bar, "Bar counter");
            ui.add(
                egui::Slider::new(&mut params.tavern.chairs_per_table, 0..=4)
                    .text("Chairs / table"),
            );
            ui.checkbox(&mut params.tavern.hearth, "Hearth / fireplace");
        }
        GeneratePreset::Cemetery => {
            ui.add(
                egui::Slider::new(&mut params.cemetery.gravestones, 4..=80).text("Gravestones"),
            );
            ui.add(
                egui::Slider::new(&mut params.cemetery.mausoleums, 0..=4).text("Mausoleums"),
            );
            ui.add(egui::Slider::new(&mut params.cemetery.trees, 0..=20).text("Trees"));
            ui.checkbox(&mut params.cemetery.fence, "Fence / walls");
        }
        GeneratePreset::Clearing => {
            ui.add(egui::Slider::new(&mut params.clearing.bushes, 0..=60).text("Bushes"));
            ui.add(egui::Slider::new(&mut params.clearing.trees, 0..=40).text("Trees"));
            ui.add(egui::Slider::new(&mut params.clearing.rocks, 0..=20).text("Rocks"));
            ui.checkbox(&mut params.clearing.path, "Dirt path");
        }
        GeneratePreset::Dungeon => {
            ui.add(egui::Slider::new(&mut params.dungeon.rooms, 3..=20).text("Rooms"));
            ui.add(
                egui::Slider::new(&mut params.dungeon.secret_doors, 0..=5).text("Secret doors"),
            );
            ui.checkbox(&mut params.dungeon.torches, "Torch lights");
            ui.add(egui::Slider::new(&mut params.dungeon.chests, 0..=12).text("Chests"));
            ui.add(egui::Slider::new(&mut params.dungeon.pillars, 0..=16).text("Pillars"));
        }
        GeneratePreset::House => {
            ui.add(egui::Slider::new(&mut params.house.rooms, 2..=6).text("Rooms"));
            ui.add(egui::Slider::new(&mut params.house.beds, 0..=4).text("Beds"));
            ui.add(egui::Slider::new(&mut params.house.tables, 0..=4).text("Tables"));
            ui.checkbox(&mut params.house.garden, "Garden plants");
        }
        GeneratePreset::Castle => {
            ui.add(egui::Slider::new(&mut params.castle.towers, 0..=4).text("Towers"));
            ui.checkbox(&mut params.castle.courtyard, "Open courtyard");
            ui.add(egui::Slider::new(&mut params.castle.banners, 0..=8).text("Banners"));
            ui.add(egui::Slider::new(&mut params.castle.tables, 0..=6).text("Great hall tables"));
        }
        GeneratePreset::Arena => {
            ui.add(
                egui::Slider::new(&mut params.arena.cover_pairs, 2..=12).text("Cover pairs"),
            );
            ui.checkbox(&mut params.arena.pillars, "Center pillars");
        }
    }
}

fn run_generate(app: &mut BattlemapApp, params: &GenerateParams) {
    let non_empty = !app.doc.walls.is_empty()
        || !app.doc.objects.is_empty()
        || app.doc.floor.len() > 4;
    if non_empty && !app.generate_confirm_pending {
        app.generate_confirm_pending = true;
        app.set_status("Generate again to replace current map content.");
        return;
    }
    app.generate_confirm_pending = false;

    let before = app.doc.clone();
    let mut after = before.clone();
    match generate_into_document(&mut after, params, &app.assets) {
        Ok(()) => {
            app.history.execute(
                &mut app.doc,
                MapCommand::ReplaceDocument { before, after },
            );
            app.wall_chain.clear();
            app.selected_object = None;
            app.selected_light = None;
            app.set_status(format!(
                "Generated {} ({}×{})",
                params.preset.label(),
                params.width,
                params.height
            ));
        }
        Err(e) => app.set_status(format!("Generate failed: {e}")),
    }
}
