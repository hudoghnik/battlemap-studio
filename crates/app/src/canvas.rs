use battlemap_core::{AssetCatalog, GridPoint, MapDocument, ObjectId, WallSegment};
use eframe::egui;
use image::RgbaImage;

const TEXTURE_MAX_SIDE: u32 = 128;

fn color_image_capped(img: &RgbaImage) -> egui::ColorImage {
    let w = img.width();
    let h = img.height();
    let max_side = w.max(h);
    if max_side <= TEXTURE_MAX_SIDE {
        return egui::ColorImage::from_rgba_unmultiplied(
            [w as usize, h as usize],
            img.as_raw(),
        );
    }
    let scale = TEXTURE_MAX_SIDE as f32 / max_side as f32;
    let nw = ((w as f32 * scale).round() as u32).max(1);
    let nh = ((h as f32 * scale).round() as u32).max(1);
    let thumb = image::imageops::resize(img, nw, nh, image::imageops::FilterType::Triangle);
    egui::ColorImage::from_rgba_unmultiplied([nw as usize, nh as usize], thumb.as_raw())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolMode {
    #[default]
    FloorBrush,
    Wall,
    Door,
    Object,
    Light,
    Select,
    Pan,
    Erase,
}

#[derive(Debug, Clone, Copy)]
pub struct LayerVisibility {
    pub floor: bool,
    pub walls: bool,
    pub objects: bool,
    pub lights: bool,
    pub grid: bool,
    pub background: bool,
}

impl Default for LayerVisibility {
    fn default() -> Self {
        Self {
            floor: true,
            walls: true,
            objects: true,
            lights: true,
            grid: true,
            background: true,
        }
    }
}

#[derive(Debug, Clone)]
pub enum CanvasAction {
    PaintFloor(GridPoint),
    WallCorner(GridPoint),
    FinishWallChain,
    ToggleDoor(WallSegment),
    PlaceObject { x: f32, y: f32 },
    PlaceLight { x: f32, y: f32 },
    SelectObject(ObjectId),
    SelectLight(ObjectId),
    DeleteSelection,
    MoveObject { id: ObjectId, x: f32, y: f32 },
    RotateObject { id: ObjectId, delta: f32 },
    EraseWall(WallSegment),
}

pub struct CanvasState {
    pub zoom: f32,
    pub pan: egui::Vec2,
    pub hover_grid: Option<(f32, f32)>,
    drag_object: Option<(ObjectId, egui::Pos2)>,
}

impl Default for CanvasState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
            hover_grid: None,
            drag_object: None,
        }
    }
}

pub struct CanvasInput<'a> {
    pub tool: ToolMode,
    pub layers: LayerVisibility,
    pub wall_chain: &'a [GridPoint],
    pub selected_object: Option<ObjectId>,
    pub selected_light: Option<ObjectId>,
}

pub fn show_map_canvas(
    ui: &mut egui::Ui,
    state: &mut CanvasState,
    doc: &MapDocument,
    assets: &mut AssetCatalog,
    input: &CanvasInput<'_>,
) -> Option<CanvasAction> {
    let ppg = doc.pixels_per_grid as f32;
    let map_w = doc.width as f32 * ppg;
    let map_h = doc.height as f32 * ppg;

    let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
    let rect = response.rect;
    painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(18, 20, 26));

    if response.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll != 0.0 {
            state.zoom = (state.zoom * (1.0 + scroll * 0.001)).clamp(0.25, 4.0);
        }
    }

    let panning = response.dragged()
        && (input.tool == ToolMode::Pan || response.dragged_by(egui::PointerButton::Middle));
    if panning {
        state.pan += response.drag_delta();
    }

    let zoom = state.zoom;
    let origin = rect.min + state.pan + egui::vec2(16.0, 16.0);
    let to_screen = |gx: f32, gy: f32| -> egui::Pos2 {
        origin + egui::vec2(gx * ppg * zoom, gy * ppg * zoom)
    };
    let from_screen = |pos: egui::Pos2| -> (f32, f32) {
        let p = (pos - origin) / (ppg * zoom);
        (p.x, p.y)
    };

    if response.hovered() {
        if let Some(pos) = response.hover_pos() {
            state.hover_grid = Some(from_screen(pos));
        }
    }

    if input.layers.background {
        if let Some(bg) = &doc.background {
            if let Some(entry) = assets.get(&bg.asset_id) {
                if let Some(img) = assets.load_rgba(entry) {
                    let tl = to_screen(0.0, 0.0);
                    let br = to_screen(doc.width as f32, doc.height as f32);
                    let rect = egui::Rect::from_min_max(tl, br);
                    let tex_id = ui.ctx().load_texture(
                        format!("asset_bg_{}", bg.asset_id),
                        color_image_capped(&img),
                        egui::TextureOptions::LINEAR,
                    );
                    let alpha = (bg.opacity.clamp(0.0, 1.0) * 255.0) as u8;
                    painter.image(
                        tex_id.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::from_white_alpha(alpha),
                    );
                }
            }
        }
    }

    if input.layers.floor {
        for y in 0..doc.height {
            for x in 0..doc.width {
                let gp = GridPoint::new(x as i32, y as i32);
                let tl = to_screen(x as f32, y as f32);
                let br = to_screen(x as f32 + 1.0, y as f32 + 1.0);
                let cell_rect = egui::Rect::from_min_max(tl, br);
                if let Some(cell) = doc.floor_cell(gp) {
                    if let Some(tex) = &cell.texture_asset {
                        if let Some(entry) = assets.get(tex) {
                            if let Some(img) = assets.load_rgba(entry) {
                                let tex_id = ui.ctx().load_texture(
                                    format!("asset_floor_{tex}"),
                                    color_image_capped(&img),
                                    egui::TextureOptions::NEAREST,
                                );
                                painter.image(
                                    tex_id.id(),
                                    cell_rect,
                                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                    egui::Color32::WHITE,
                                );
                                continue;
                            }
                        }
                    }
                    painter.rect_filled(
                        cell_rect,
                        0.0,
                        egui::Color32::from_rgb(cell.color_rgb[0], cell.color_rgb[1], cell.color_rgb[2]),
                    );
                } else {
                    painter.rect_filled(cell_rect, 0.0, egui::Color32::from_rgb(32, 36, 44));
                }
            }
        }
    }

    if input.layers.walls {
        for wall in &doc.walls {
            let seg = wall.normalized();
            let a = to_screen(seg.a.x as f32, seg.a.y as f32);
            let b = to_screen(seg.b.x as f32, seg.b.y as f32);
            let is_door = doc.doors.iter().any(|d| d.segment.normalized() == seg);
            let color = if is_door {
                egui::Color32::from_rgb(180, 140, 70)
            } else {
                egui::Color32::from_rgb(210, 210, 220)
            };
            painter.line_segment([a, b], egui::Stroke::new(3.0 * zoom, color));
        }
        for p in input.wall_chain {
            let c = to_screen(p.x as f32, p.y as f32);
            painter.circle_filled(c, 4.0 * zoom, egui::Color32::YELLOW);
        }
    }

    if input.layers.objects {
        for obj in &doc.objects {
            let (fw, fh) = assets
                .get(&obj.asset_id)
                .map(|e| e.footprint_wh())
                .unwrap_or((1, 1));
            let tl = to_screen(obj.x - fw as f32 / 2.0, obj.y - fh as f32 / 2.0);
            let br = to_screen(obj.x + fw as f32 / 2.0, obj.y + fh as f32 / 2.0);
            let obj_rect = egui::Rect::from_min_max(tl, br);
            if let Some(entry) = assets.get(&obj.asset_id) {
                if let Some(img) = assets.load_rgba(entry) {
                    let tex_id = ui.ctx().load_texture(
                        format!("asset_obj_{}", obj.asset_id),
                        color_image_capped(&img),
                        egui::TextureOptions::LINEAR,
                    );
                    painter.image(
                        tex_id.id(),
                        obj_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }
            }
            if input.selected_object == Some(obj.id) {
                painter.rect_stroke(
                    obj_rect.expand(4.0),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::LIGHT_BLUE),
                );
            }
        }
    }

    if input.layers.lights {
        for light in &doc.lights {
            let c = to_screen(light.x, light.y);
            let r = light.radius * ppg * zoom;
            painter.circle_filled(
                c,
                r,
                egui::Color32::from_rgba_premultiplied(
                    light.color_rgb[0],
                    light.color_rgb[1],
                    light.color_rgb[2],
                    40,
                ),
            );
            painter.circle_filled(c, 6.0 * zoom, egui::Color32::from_rgb(255, 230, 120));
            if input.selected_light == Some(light.id) {
                painter.circle_stroke(c, r, egui::Stroke::new(1.5, egui::Color32::LIGHT_YELLOW));
            }
        }
    }

    if input.layers.grid {
        for gx in 0..=doc.width {
            let x = to_screen(gx as f32, 0.0).x;
            painter.line_segment(
                [
                    egui::pos2(x, to_screen(0.0, 0.0).y),
                    egui::pos2(x, to_screen(0.0, doc.height as f32).y),
                ],
                egui::Stroke::new(1.0, egui::Color32::from_white_alpha(30)),
            );
        }
        for gy in 0..=doc.height {
            let y = to_screen(0.0, gy as f32).y;
            painter.line_segment(
                [
                    egui::pos2(to_screen(0.0, 0.0).x, y),
                    egui::pos2(to_screen(doc.width as f32, 0.0).x, y),
                ],
                egui::Stroke::new(1.0, egui::Color32::from_white_alpha(30)),
            );
        }
    }

    painter.rect_stroke(
        egui::Rect::from_min_max(
            to_screen(0.0, 0.0),
            to_screen(doc.width as f32, doc.height as f32),
        ),
        0.0,
        egui::Stroke::new(2.0, egui::Color32::GRAY),
    );

    let mut action = None;
    if !panning && (response.clicked() || response.dragged()) {
        if let Some(pos) = response.interact_pointer_pos() {
            action = pick_action(
                doc,
                input,
                state,
                pos,
                &from_screen,
                &to_screen,
                response.dragged(),
            );
        }
    }

    if response.drag_stopped() {
        state.drag_object = None;
    }

    let _ = (map_w, map_h);
    action
}

fn pick_action(
    doc: &MapDocument,
    input: &CanvasInput<'_>,
    state: &mut CanvasState,
    pos: egui::Pos2,
    from_screen: &impl Fn(egui::Pos2) -> (f32, f32),
    to_screen: &impl Fn(f32, f32) -> egui::Pos2,
    dragged: bool,
) -> Option<CanvasAction> {
    let (gx, gy) = from_screen(pos);

    match input.tool {
        ToolMode::FloorBrush => {
            let cx = gx.floor() as i32;
            let cy = gy.floor() as i32;
            let gp = GridPoint::new(cx, cy);
            if doc.cell_in_bounds(gp) {
                return Some(CanvasAction::PaintFloor(gp));
            }
        }
        ToolMode::Wall => {
            if let Some(corner) = snap_corner(doc, gx, gy) {
                return Some(CanvasAction::WallCorner(corner));
            }
        }
        ToolMode::Door | ToolMode::Erase => {
            if let Some(seg) = hit_wall_segment(doc, pos, to_screen) {
                return Some(if input.tool == ToolMode::Door {
                    CanvasAction::ToggleDoor(seg)
                } else {
                    CanvasAction::EraseWall(seg)
                });
            }
        }
        ToolMode::Object => {
            return Some(CanvasAction::PlaceObject { x: gx, y: gy });
        }
        ToolMode::Light => {
            return Some(CanvasAction::PlaceLight { x: gx, y: gy });
        }
        ToolMode::Pan => {}
        ToolMode::Select => {
            if let Some(id) = hit_object(doc, gx, gy) {
                if dragged {
                    if state.drag_object.is_none() {
                        state.drag_object = Some((id, pos));
                    }
                    if let Some((id, _)) = state.drag_object {
                        return Some(CanvasAction::MoveObject { id, x: gx, y: gy });
                    }
                } else {
                    return Some(CanvasAction::SelectObject(id));
                }
            }
            if let Some(id) = hit_light(doc, gx, gy) {
                return Some(CanvasAction::SelectLight(id));
            }
        }
    }
    None
}

fn snap_corner(doc: &MapDocument, gx: f32, gy: f32) -> Option<GridPoint> {
    let cx = gx.round() as i32;
    let cy = gy.round() as i32;
    let p = GridPoint::new(cx, cy);
    if doc.corner_in_bounds(p) {
        Some(p)
    } else {
        None
    }
}

fn hit_wall_segment(
    doc: &MapDocument,
    screen_pos: egui::Pos2,
    to_screen: &impl Fn(f32, f32) -> egui::Pos2,
) -> Option<WallSegment> {
    let threshold_px = 8.0;
    let mut best: Option<(f32, WallSegment)> = None;
    for wall in &doc.walls {
        let seg = wall.normalized();
        let a = to_screen(seg.a.x as f32, seg.a.y as f32);
        let b = to_screen(seg.b.x as f32, seg.b.y as f32);
        let dist = dist_to_segment_pixels(screen_pos, a, b);
        if dist < threshold_px {
            if best.as_ref().map(|(d, _)| dist < *d).unwrap_or(true) {
                best = Some((dist, seg));
            }
        }
    }
    best.map(|(_, s)| s)
}

fn dist_to_segment_pixels(p: egui::Pos2, a: egui::Pos2, b: egui::Pos2) -> f32 {
    let ap = p - a;
    let ab = b - a;
    let ab_len2 = ab.dot(ab);
    if ab_len2 < 1e-6 {
        return ap.length();
    }
    let t = (ap.dot(ab) / ab_len2).clamp(0.0, 1.0);
    let proj = a + ab * t;
    (p - proj).length()
}

fn hit_object(doc: &MapDocument, gx: f32, gy: f32) -> Option<ObjectId> {
    doc.objects
        .iter()
        .find(|o| (o.x - gx).hypot(o.y - gy) < 0.6)
        .map(|o| o.id)
}

fn hit_light(doc: &MapDocument, gx: f32, gy: f32) -> Option<ObjectId> {
    doc.lights
        .iter()
        .find(|l| (l.x - gx).hypot(l.y - gy) < 0.5)
        .map(|l| l.id)
}
