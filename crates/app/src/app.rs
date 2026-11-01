use std::path::PathBuf;

use battlemap_core::{
    assets::PlaceholderAssets,
    cmd_add_wall, cmd_remove_wall, load_project, save_project, AssetCatalog, CommandHistory,
    FloorCell, GridPoint, LightSource, MapCommand, MapDocument, MapObject, ObjectId, WallSegment,
    export_png, export_uvtt_json, PngExportOptions, UvttExportOptions,
};
use eframe::egui;

use crate::canvas::{self, CanvasAction, CanvasInput, LayerVisibility, ToolMode};

pub struct BattlemapApp {
    pub doc: MapDocument,
    pub history: CommandHistory,
    pub assets: AssetCatalog,
    pub assets_root: PathBuf,
    pub project_path: Option<PathBuf>,
    pub tool: ToolMode,
    pub layers: LayerVisibility,
    pub selected_floor_texture: String,
    pub selected_object_asset: String,
    pub light_radius: f32,
    pub light_intensity: f32,
    pub door_closed: bool,
    pub status_message: String,
    pub wall_chain: Vec<GridPoint>,
    pub selected_object: Option<ObjectId>,
    pub selected_light: Option<ObjectId>,
    pub canvas: canvas::CanvasState,
}

impl BattlemapApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, assets_root: PathBuf) -> Self {
        let assets = AssetCatalog::with_placeholders(&assets_root);
        let ph = assets_root.join("assets/placeholders");
        if ph.exists() {
            let _ = PlaceholderAssets::write_all(&ph);
        }
        let selected_floor = "floor_stone".to_string();
        let selected_object = "obj_crate".to_string();
        let doc = MapDocument::new("Untitled", 20, 15).expect("default map");
        Self {
            doc,
            history: CommandHistory::new(200),
            assets,
            assets_root,
            project_path: None,
            tool: ToolMode::FloorBrush,
            layers: LayerVisibility::default(),
            selected_floor_texture: selected_floor,
            selected_object_asset: selected_object,
            light_radius: 3.0,
            light_intensity: 1.0,
            door_closed: true,
            status_message: "Ready. Draw floor, walls, objects, and lights.".into(),
            wall_chain: Vec::new(),
            selected_object: None,
            selected_light: None,
            canvas: canvas::CanvasState::default(),
        }
    }

    fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
    }

    fn new_map(&mut self, w: u32, h: u32) {
        match MapDocument::new("Untitled", w, h) {
            Ok(doc) => {
                self.doc = doc;
                self.history.clear();
                self.project_path = None;
                self.wall_chain.clear();
                self.set_status(format!("New map {w}×{h}"));
            }
            Err(e) => self.set_status(format!("{e}")),
        }
    }

    fn save_project_dialog(&mut self) {
        if let Some(path) = &self.project_path {
            self.save_to_path(path.clone());
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Battlemap project", &["bms.json", "json"])
            .save_file()
        {
            self.save_to_path(path);
        }
    }

    fn save_to_path(&mut self, path: PathBuf) {
        match save_project(&self.doc, &path) {
            Ok(()) => {
                self.project_path = Some(path.clone());
                self.set_status(format!("Saved {}", path.display()));
            }
            Err(e) => self.set_status(format!("Save failed: {e}")),
        }
    }

    fn open_project(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Battlemap project", &["bms.json", "json"])
            .pick_file()
        {
            match load_project(&path) {
                Ok(doc) => {
                    self.doc = doc;
                    self.history.clear();
                    self.project_path = Some(path.clone());
                    self.set_status(format!("Opened {}", path.display()));
                }
                Err(e) => self.set_status(format!("Open failed: {e}")),
            }
        }
    }

    fn export_png(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG image", &["png"])
            .save_file()
        {
            let opts = PngExportOptions {
                draw_grid: self.doc.show_grid_overlay,
                ..Default::default()
            };
            match export_png(&self.doc, &self.assets, &opts) {
                Ok(bytes) => match std::fs::write(&path, bytes) {
                    Ok(()) => self.set_status(format!("Exported PNG to {}", path.display())),
                    Err(e) => self.set_status(format!("Write failed: {e}")),
                },
                Err(e) => self.set_status(format!("Export PNG failed: {e}")),
            }
        }
    }

    fn export_uvtt(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Universal VTT", &["uvtt", "dd2vtt", "json"])
            .save_file()
        {
            let opts = UvttExportOptions::default();
            match export_uvtt_json(&self.doc, &self.assets, &opts) {
                Ok(json) => match std::fs::write(&path, json) {
                    Ok(()) => self.set_status(format!("Exported UVTT to {}", path.display())),
                    Err(e) => self.set_status(format!("Write failed: {e}")),
                },
                Err(e) => self.set_status(format!("Export UVTT failed: {e}")),
            }
        }
    }

    fn import_user_png(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("PNG", &["png"]).pick_file() {
            let id = format!("user_{}", path.file_stem().and_then(|s| s.to_str()).unwrap_or("png"));
            match self.assets.register_user_png(
                id.clone(),
                path.file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Custom")
                    .to_string(),
                battlemap_core::AssetKind::Object,
                path,
            ) {
                Ok(()) => {
                    self.selected_object_asset = id;
                    self.set_status("Imported PNG as object asset");
                }
                Err(e) => self.set_status(format!("Import failed: {e}")),
            }
        }
    }

    fn handle_canvas_action(&mut self, action: CanvasAction) {
        match action {
            CanvasAction::PaintFloor(cell) => {
                let before = self.doc.floor_cell(cell).cloned();
                let after = FloorCell {
                    texture_asset: Some(self.selected_floor_texture.clone()),
                    color_rgb: [50, 55, 65],
                };
                self.history.execute(
                    &mut self.doc,
                    MapCommand::SetFloor {
                        point: cell,
                        before,
                        after,
                    },
                );
            }
            CanvasAction::WallCorner(p) => {
                if let Some(last) = self.wall_chain.last().copied() {
                    if last != p {
                        let seg = WallSegment { a: last, b: p };
                        if let Some(cmd) = cmd_add_wall(&self.doc, seg) {
                            self.history.execute(&mut self.doc, cmd);
                        }
                    }
                }
                if self.wall_chain.last() != Some(&p) {
                    self.wall_chain.push(p);
                }
            }
            CanvasAction::FinishWallChain => {
                self.wall_chain.clear();
            }
            CanvasAction::ToggleDoor(segment) => {
                let seg = segment.normalized();
                if let Some(door) = self
                    .doc
                    .doors
                    .iter()
                    .find(|d| d.segment.normalized() == seg)
                    .cloned()
                {
                    self.history
                        .execute(&mut self.doc, MapCommand::RemoveDoor { door });
                } else if self.doc.walls.contains(&seg) {
                    let door = battlemap_core::Door {
                        segment: seg,
                        closed: self.door_closed,
                    };
                    self.history.execute(
                        &mut self.doc,
                        MapCommand::SetDoor {
                            door,
                            before: None,
                        },
                    );
                } else {
                    self.set_status("Place door on an existing wall segment");
                }
            }
            CanvasAction::PlaceObject { x, y } => {
                let obj = MapObject {
                    id: ObjectId::new_v4(),
                    asset_id: self.selected_object_asset.clone(),
                    x,
                    y,
                    rotation: 0.0,
                    blocks_light: false,
                };
                self.history
                    .execute(&mut self.doc, MapCommand::AddObject { object: obj });
            }
            CanvasAction::PlaceLight { x, y } => {
                let light = LightSource {
                    id: ObjectId::new_v4(),
                    x,
                    y,
                    radius: self.light_radius,
                    color_rgb: [255, 220, 140],
                    intensity: self.light_intensity,
                };
                self.history
                    .execute(&mut self.doc, MapCommand::AddLight { light });
            }
            CanvasAction::SelectObject(id) => {
                self.selected_object = Some(id);
                self.selected_light = None;
            }
            CanvasAction::SelectLight(id) => {
                self.selected_light = Some(id);
                self.selected_object = None;
            }
            CanvasAction::DeleteSelection => {
                if let Some(id) = self.selected_object.take() {
                    if let Some(obj) = self.doc.objects.iter().find(|o| o.id == id).cloned() {
                        self.history
                            .execute(&mut self.doc, MapCommand::RemoveObject { object: obj });
                    }
                }
                if let Some(id) = self.selected_light.take() {
                    if let Some(light) = self.doc.lights.iter().find(|l| l.id == id).cloned() {
                        self.history
                            .execute(&mut self.doc, MapCommand::RemoveLight { light });
                    }
                }
            }
            CanvasAction::MoveObject { id, x, y } => {
                if let Some(before) = self.doc.objects.iter().find(|o| o.id == id).cloned() {
                    let mut after = before.clone();
                    after.x = x;
                    after.y = y;
                    self.history.execute(
                        &mut self.doc,
                        MapCommand::UpdateObject { id, before, after },
                    );
                }
            }
            CanvasAction::RotateObject { id, delta } => {
                if let Some(before) = self.doc.objects.iter().find(|o| o.id == id).cloned() {
                    let mut after = before.clone();
                    after.rotation += delta;
                    self.history.execute(
                        &mut self.doc,
                        MapCommand::UpdateObject { id, before, after },
                    );
                }
            }
            CanvasAction::EraseWall(segment) => {
                if let Some(cmd) = cmd_remove_wall(&self.doc, segment) {
                    self.history.execute(&mut self.doc, cmd);
                }
            }
        }
    }
}

impl eframe::App for BattlemapApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New 20×15…").clicked() {
                        self.new_map(20, 15);
                        ui.close_menu();
                    }
                    if ui.button("Open…").clicked() {
                        self.open_project();
                        ui.close_menu();
                    }
                    if ui.button("Save…").clicked() {
                        self.save_project_dialog();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Export PNG…").clicked() {
                        self.export_png();
                        ui.close_menu();
                    }
                    if ui.button("Export Universal VTT…").clicked() {
                        self.export_uvtt();
                        ui.close_menu();
                    }
                });
                ui.menu_button("Edit", |ui| {
                    if ui
                        .add_enabled(self.history.can_undo(), egui::Button::new("Undo"))
                        .clicked()
                    {
                        self.history.undo(&mut self.doc);
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(self.history.can_redo(), egui::Button::new("Redo"))
                        .clicked()
                    {
                        self.history.redo(&mut self.doc);
                        ui.close_menu();
                    }
                });
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.label(&self.status_message);
        });

        egui::SidePanel::left("tools")
            .default_width(220.0)
            .show(ctx, |ui| {
                ui.heading("Tools");
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.tool, ToolMode::FloorBrush, "Floor");
                    ui.selectable_value(&mut self.tool, ToolMode::Wall, "Wall");
                    ui.selectable_value(&mut self.tool, ToolMode::Door, "Door");
                    ui.selectable_value(&mut self.tool, ToolMode::Object, "Object");
                    ui.selectable_value(&mut self.tool, ToolMode::Light, "Light");
                    ui.selectable_value(&mut self.tool, ToolMode::Select, "Select");
                    ui.selectable_value(&mut self.tool, ToolMode::Erase, "Erase");
                });

                if self.tool == ToolMode::Wall && ui.button("Finish wall chain").clicked() {
                    self.wall_chain.clear();
                }

                ui.separator();
                ui.heading("Layers");
                ui.checkbox(&mut self.layers.floor, "Floor");
                ui.checkbox(&mut self.layers.walls, "Walls");
                ui.checkbox(&mut self.layers.objects, "Objects");
                ui.checkbox(&mut self.layers.lights, "Lights");
                ui.checkbox(&mut self.layers.grid, "Grid overlay");
                ui.checkbox(&mut self.doc.show_grid_overlay, "Grid in export");

                ui.separator();
                ui.heading("Assets");
                if self.tool == ToolMode::FloorBrush {
                    egui::ComboBox::from_label("Floor texture")
                        .selected_text(&self.selected_floor_texture)
                        .show_ui(ui, |ui| {
                            for entry in self.assets.floors().collect::<Vec<_>>() {
                                ui.selectable_value(
                                    &mut self.selected_floor_texture,
                                    entry.id.clone(),
                                    &entry.name,
                                );
                            }
                        });
                }
                if self.tool == ToolMode::Object || self.tool == ToolMode::Select {
                    egui::ComboBox::from_label("Object sprite")
                        .selected_text(&self.selected_object_asset)
                        .show_ui(ui, |ui| {
                            for entry in self.assets.objects().collect::<Vec<_>>() {
                                ui.selectable_value(
                                    &mut self.selected_object_asset,
                                    entry.id.clone(),
                                    &entry.name,
                                );
                            }
                        });
                }
                if ui.button("Import user PNG…").clicked() {
                    self.import_user_png();
                }

                if self.tool == ToolMode::Door {
                    ui.checkbox(&mut self.door_closed, "Door closed");
                }
                if self.tool == ToolMode::Light {
                    ui.add(
                        egui::Slider::new(&mut self.light_radius, 0.5..=12.0).text("Radius"),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.light_intensity, 0.2..=2.0).text("Intensity"),
                    );
                }

                if self.tool == ToolMode::Select {
                    ui.label("Drag to move. R rotate, Del delete.");
                    if ui.button("Rotate +15°").clicked() {
                        if let Some(id) = self.selected_object {
                            self.handle_canvas_action(CanvasAction::RotateObject {
                                id,
                                delta: 15.0_f32.to_radians(),
                            });
                        }
                    }
                    if ui.button("Delete selection").clicked() {
                        self.handle_canvas_action(CanvasAction::DeleteSelection);
                    }
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let input = CanvasInput {
                tool: self.tool,
                layers: self.layers,
                wall_chain: &self.wall_chain,
                selected_object: self.selected_object,
                selected_light: self.selected_light,
            };
            if let Some(action) = canvas::show_map_canvas(ui, &mut self.canvas, &self.doc, &mut self.assets, &input) {
                self.handle_canvas_action(action);
            }
        });

        if ctx.input(|i| i.key_pressed(egui::Key::Z) && i.modifiers.command) {
            self.history.undo(&mut self.doc);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Y) && i.modifiers.command)
            || ctx.input(|i| i.key_pressed(egui::Key::Z) && i.modifiers.command && i.modifiers.shift)
        {
            self.history.redo(&mut self.doc);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            self.handle_canvas_action(CanvasAction::DeleteSelection);
        }
    }
}
