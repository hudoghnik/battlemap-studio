use std::path::PathBuf;

use battlemap_core::{
    assets::PlaceholderAssets,
    cmd_add_wall, cmd_remove_wall, load_project, save_project, AssetCatalog, CommandHistory,
    FloorCell, GridPoint, LightSource, MapCommand, MapDocument, MapObject, ObjectId, WallSegment,
    export_png, export_uvtt_json, PngExportOptions, UvttExportOptions,
};
use eframe::egui;

use crate::canvas::{self, CanvasAction, CanvasInput, LayerVisibility, ToolMode};
use crate::theme::{self, AppTheme};
use crate::ui::{self, LayerLocks};

pub struct BattlemapApp {
    pub doc: MapDocument,
    pub history: CommandHistory,
    pub assets: AssetCatalog,
    pub project_path: Option<PathBuf>,
    pub tool: ToolMode,
    pub layers: LayerVisibility,
    pub layer_locks: LayerLocks,
    pub theme: AppTheme,
    pub selected_floor_texture: String,
    pub selected_object_asset: String,
    pub light_radius: f32,
    pub light_intensity: f32,
    pub light_color_rgb: [u8; 3],
    pub object_blocks_light: bool,
    pub door_closed: bool,
    pub status_message: String,
    pub wall_chain: Vec<GridPoint>,
    pub selected_object: Option<ObjectId>,
    pub selected_light: Option<ObjectId>,
    pub canvas: canvas::CanvasState,
}

impl BattlemapApp {
    pub fn new(cc: &eframe::CreationContext<'_>, assets_root: PathBuf) -> Self {
        theme::apply_theme(&cc.egui_ctx, AppTheme::Dark);
        let assets = AssetCatalog::with_placeholders(&assets_root);
        let ph = assets_root.join("assets/placeholders");
        if ph.exists() {
            let _ = PlaceholderAssets::write_all(&ph);
        }
        let doc = MapDocument::new("Untitled", 20, 15).expect("default map");
        Self {
            doc,
            history: CommandHistory::new(200),
            assets,
            project_path: None,
            tool: ToolMode::FloorBrush,
            layers: LayerVisibility::default(),
            layer_locks: LayerLocks::default(),
            theme: AppTheme::Dark,
            selected_floor_texture: "floor_stone".into(),
            selected_object_asset: "obj_crate".into(),
            light_radius: 3.0,
            light_intensity: 1.0,
            light_color_rgb: [255, 220, 140],
            object_blocks_light: false,
            door_closed: true,
            status_message: "Ready — use the toolbar or menus to start.".into(),
            wall_chain: Vec::new(),
            selected_object: None,
            selected_light: None,
            canvas: canvas::CanvasState::default(),
        }
    }

    pub(crate) fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
    }

    pub(crate) fn new_map(&mut self, w: u32, h: u32) {
        match MapDocument::new("Untitled", w, h) {
            Ok(doc) => {
                self.doc = doc;
                self.history.clear();
                self.project_path = None;
                self.wall_chain.clear();
                self.selected_object = None;
                self.selected_light = None;
                self.set_status(format!("New map {w}×{h}"));
            }
            Err(e) => self.set_status(format!("{e}")),
        }
    }

    pub(crate) fn save_project_dialog(&mut self) {
        if let Some(path) = &self.project_path {
            self.save_to_path(path.clone());
            return;
        }
        self.save_as_project();
    }

    pub(crate) fn save_as_project(&mut self) {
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

    pub(crate) fn open_project(&mut self) {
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

    pub(crate) fn export_png(&mut self) {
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

    pub(crate) fn export_uvtt(&mut self) {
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

    pub(crate) fn import_user_png(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("PNG", &["png"]).pick_file() {
            let id = format!(
                "user_{}",
                path.file_stem().and_then(|s| s.to_str()).unwrap_or("png")
            );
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

    pub(crate) fn handle_canvas_action(&mut self, action: CanvasAction) {
        match action {
            CanvasAction::PaintFloor(cell) => {
                if self.layer_locks.floor {
                    return;
                }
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
                if self.layer_locks.walls {
                    return;
                }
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
            CanvasAction::FinishWallChain => self.wall_chain.clear(),
            CanvasAction::ToggleDoor(segment) => {
                if self.layer_locks.walls {
                    return;
                }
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
                if self.layer_locks.objects {
                    return;
                }
                let obj = MapObject {
                    id: ObjectId::new_v4(),
                    asset_id: self.selected_object_asset.clone(),
                    x,
                    y,
                    rotation: 0.0,
                    blocks_light: self.object_blocks_light,
                };
                self.history
                    .execute(&mut self.doc, MapCommand::AddObject { object: obj });
            }
            CanvasAction::PlaceLight { x, y } => {
                if self.layer_locks.lights {
                    return;
                }
                let light = LightSource {
                    id: ObjectId::new_v4(),
                    x,
                    y,
                    radius: self.light_radius,
                    color_rgb: self.light_color_rgb,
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
                if self.layer_locks.objects {
                    return;
                }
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
                if self.layer_locks.walls {
                    return;
                }
                if let Some(cmd) = cmd_remove_wall(&self.doc, segment) {
                    self.history.execute(&mut self.doc, cmd);
                }
            }
        }
    }
}

impl eframe::App for BattlemapApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::show_menu_bar(self, ctx);
        ui::handle_menu_shortcuts(self, ctx);

        egui::TopBottomPanel::top("toolbar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(34, 36, 46))
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0)),
            )
            .show(ctx, |ui| ui::show_toolbar(self, ui));

        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(24, 26, 32))
                    .inner_margin(egui::Margin::symmetric(12.0, 6.0)),
            )
            .show(ctx, |ui| ui::show_status_bar(self, ui));

        egui::SidePanel::left("tools_palette")
            .resizable(true)
            .default_width(148.0)
            .frame(theme::panel_frame(self.theme))
            .show(ctx, |ui| {
                ui::show_tools_palette(self, ui);
                ui.add_space(12.0);
                ui::show_layers_panel(self, ui);
            });

        egui::SidePanel::right("inspector")
            .resizable(true)
            .default_width(260.0)
            .frame(theme::panel_frame(self.theme))
            .show(ctx, |ui| ui::show_inspector(self, ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(4.0))
            .show(ctx, |ui| {
                let input = CanvasInput {
                    tool: self.tool,
                    layers: self.layers,
                    wall_chain: &self.wall_chain,
                    selected_object: self.selected_object,
                    selected_light: self.selected_light,
                };
                if let Some(action) =
                    canvas::show_map_canvas(ui, &mut self.canvas, &self.doc, &mut self.assets, &input)
                {
                    self.handle_canvas_action(action);
                }
            });

    }
}
