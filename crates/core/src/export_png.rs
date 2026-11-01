use std::collections::HashMap;

use image::{ImageBuffer, Rgba, RgbaImage};
use image::imageops::{overlay, resize, FilterType};

use crate::assets::AssetCatalog;
use crate::map::{GridPoint, MapDocument, MapObject};

#[derive(Debug, Clone)]
pub struct PngExportOptions {
    pub draw_grid: bool,
    pub grid_color: [u8; 4],
}

impl Default for PngExportOptions {
    fn default() -> Self {
        Self {
            draw_grid: true,
            grid_color: [255, 255, 255, 80],
        }
    }
}

pub fn export_png(
    doc: &MapDocument,
    assets: &AssetCatalog,
    options: &PngExportOptions,
) -> Result<Vec<u8>, ExportPngError> {
    let ppg = doc.pixels_per_grid;
    let w = doc.width.saturating_mul(ppg);
    let h = doc.height.saturating_mul(ppg);
    let mut img: RgbaImage = ImageBuffer::from_pixel(w, h, Rgba([20, 22, 28, 255]));

    if let Some(bg) = &doc.background {
        draw_background(&mut img, bg, assets);
    }

    for y in 0..doc.height {
        for x in 0..doc.width {
            let gp = GridPoint::new(x as i32, y as i32);
            let px = x * ppg;
            let py = y * ppg;
            if let Some(cell) = doc.floor_cell(gp) {
                if let Some(tex) = &cell.texture_asset {
                    if let Some(asset) = assets.get(tex) {
                        if let Some(tile) = assets.load_rgba(asset) {
                            overlay(&mut img, &tile, px as i64, py as i64);
                            continue;
                        }
                    }
                }
                fill_rect(&mut img, px, py, ppg, ppg, cell.color_rgb);
            } else {
                fill_rect(&mut img, px, py, ppg, ppg, [30, 34, 42]);
            }
        }
    }

    for obj in &doc.objects {
        draw_object(&mut img, doc, assets, obj);
    }

    for light in &doc.lights {
        draw_light_glow(&mut img, doc, light);
    }

    if options.draw_grid {
        draw_grid_lines(&mut img, doc, options.grid_color);
    }

    draw_walls_and_doors(&mut img, doc);

    let mut bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);
    img.write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| ExportPngError::Image(e.to_string()))?;
    Ok(bytes)
}

fn fill_rect(img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, rgb: [u8; 3]) {
    for py in y..y.saturating_add(h).min(img.height()) {
        for px in x..x.saturating_add(w).min(img.width()) {
            img.put_pixel(px, py, Rgba([rgb[0], rgb[1], rgb[2], 255]));
        }
    }
}

fn draw_grid_lines(img: &mut RgbaImage, doc: &MapDocument, color: [u8; 4]) {
    let ppg = doc.pixels_per_grid;
    for gx in 0..=doc.width {
        let x = gx * ppg;
        for y in 0..img.height() {
            if x < img.width() {
                blend_pixel(img, x, y, color);
            }
        }
    }
    for gy in 0..=doc.height {
        let y = gy * ppg;
        for x in 0..img.width() {
            if y < img.height() {
                blend_pixel(img, x, y, color);
            }
        }
    }
}

fn blend_pixel(img: &mut RgbaImage, x: u32, y: u32, color: [u8; 4]) {
    let p = img.get_pixel(x, y);
    let a = color[3] as f32 / 255.0;
    let inv = 1.0 - a;
    let r = (p[0] as f32 * inv + color[0] as f32 * a) as u8;
    let g = (p[1] as f32 * inv + color[1] as f32 * a) as u8;
    let b = (p[2] as f32 * inv + color[2] as f32 * a) as u8;
    img.put_pixel(x, y, Rgba([r, g, b, 255]));
}

fn draw_walls_and_doors(img: &mut RgbaImage, doc: &MapDocument) {
    let ppg = doc.pixels_per_grid;
    let wall_color = Rgba([220, 220, 230, 255]);
    let door_open = Rgba([120, 200, 120, 255]);
    let door_closed = Rgba([180, 140, 80, 255]);

    let door_map: HashMap<_, _> = doc
        .doors
        .iter()
        .map(|d| (d.segment.normalized(), d.closed))
        .collect();

    for wall in &doc.walls {
        let seg = wall.normalized();
        let (x1, y1) = corner_to_px(seg.a, ppg);
        let (x2, y2) = corner_to_px(seg.b, ppg);
        let color = if let Some(closed) = door_map.get(&seg) {
            if *closed {
                door_closed
            } else {
                door_open
            }
        } else {
            wall_color
        };
        draw_thick_line(img, x1, y1, x2, y2, color, 3);
    }
}

fn corner_to_px(p: GridPoint, ppg: u32) -> (i32, i32) {
    (p.x * ppg as i32, p.y * ppg as i32)
}

fn draw_thick_line(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32, color: Rgba<u8>, thickness: i32) {
    let steps = ((x2 - x1).abs()).max((y2 - y1).abs()).max(1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x1 as f32 + (x2 - x1) as f32 * t) as i32;
        let y = (y1 as f32 + (y2 - y1) as f32 * t) as i32;
        for dy in -thickness / 2..=thickness / 2 {
            for dx in -thickness / 2..=thickness / 2 {
                let px = x + dx;
                let py = y + dy;
                if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                    img.put_pixel(px as u32, py as u32, color);
                }
            }
        }
    }
}

fn draw_background(img: &mut RgbaImage, bg: &crate::map::MapBackground, assets: &AssetCatalog) {
    let Some(asset) = assets.get(&bg.asset_id) else {
        return;
    };
    let Some(source) = assets.load_rgba(asset) else {
        return;
    };
    let resized = resize(
        &source,
        img.width(),
        img.height(),
        FilterType::Triangle,
    );
    let alpha = bg.opacity.clamp(0.0, 1.0);
    for y in 0..img.height() {
        for x in 0..img.width() {
            let p = resized.get_pixel(x, y);
            let dst = img.get_pixel(x, y);
            let a = (p[3] as f32 / 255.0) * alpha;
            let inv = 1.0 - a;
            let r = (dst[0] as f32 * inv + p[0] as f32 * a) as u8;
            let g = (dst[1] as f32 * inv + p[1] as f32 * a) as u8;
            let b = (dst[2] as f32 * inv + p[2] as f32 * a) as u8;
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }
}

fn draw_object(img: &mut RgbaImage, doc: &MapDocument, assets: &AssetCatalog, obj: &MapObject) {
    let ppg = doc.pixels_per_grid;
    if let Some(asset) = assets.get(&obj.asset_id) {
        if let Some(sprite) = assets.load_rgba(asset) {
            let (fw, fh) = asset.footprint_wh();
            let target_w = ((fw as f32 * ppg as f32 * obj.scale.max(0.1)).round() as u32).max(1);
            let target_h = ((fh as f32 * ppg as f32 * obj.scale.max(0.1)).round() as u32).max(1);
            let scaled = resize(&sprite, target_w, target_h, FilterType::Triangle);
            let cx = (obj.x * ppg as f32) as i32;
            let cy = (obj.y * ppg as f32) as i32;
            let ox = cx - scaled.width() as i32 / 2;
            let oy = cy - scaled.height() as i32 / 2;
            overlay(img, &scaled, ox as i64, oy as i64);
            return;
        }
    }
    let cx = (obj.x * ppg as f32) as i32;
    let cy = (obj.y * ppg as f32) as i32;
    draw_thick_line(
        img,
        cx - 8,
        cy - 8,
        cx + 8,
        cy + 8,
        Rgba([200, 100, 100, 255]),
        2,
    );
}

fn draw_light_glow(img: &mut RgbaImage, doc: &MapDocument, light: &crate::map::LightSource) {
    let ppg = doc.pixels_per_grid;
    let cx = (light.x * ppg as f32) as i32;
    let cy = (light.y * ppg as f32) as i32;
    let radius_px = (light.radius * ppg as f32) as i32;
    let color = [
        light.color_rgb[0],
        light.color_rgb[1],
        light.color_rgb[2],
        (120.0 * light.intensity.clamp(0.0, 2.0)) as u8,
    ];
    for dy in -radius_px..=radius_px {
        for dx in -radius_px..=radius_px {
            if dx * dx + dy * dy <= radius_px * radius_px {
                let px = cx + dx;
                let py = cy + dy;
                if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                    blend_pixel(img, px as u32, py as u32, color);
                }
            }
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ExportPngError {
    #[error("image error: {0}")]
    Image(String),
}
