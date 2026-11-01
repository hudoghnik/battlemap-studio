use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::{json, Value};

use crate::assets::AssetCatalog;
use crate::export_png::{export_png, PngExportOptions};
use crate::map::{Door, GridPoint, MapDocument, WallSegment};

#[derive(Debug, Clone)]
pub struct UvttExportOptions {
    pub include_image: bool,
    pub draw_grid_in_image: bool,
}

impl Default for UvttExportOptions {
    fn default() -> Self {
        Self {
            include_image: true,
            draw_grid_in_image: false,
        }
    }
}

pub fn export_uvtt_json(
    doc: &MapDocument,
    assets: &AssetCatalog,
    options: &UvttExportOptions,
) -> Result<String, ExportUvttError> {
    let mut root = json!({
        "format": 0.2,
        "resolution": {
            "map_origin": { "x": 0.0, "y": 0.0 },
            "map_size": { "x": doc.width as f64, "y": doc.height as f64 },
            "pixels_per_grid": doc.pixels_per_grid,
        },
        "line_of_sight": walls_to_polylines(&doc.walls, &doc.doors),
        "objects_line_of_sight": objects_los(doc),
        "portals": doors_to_portals(&doc.doors),
        "environment": {
            "baked_lighting": false,
            "ambient_light": "#404050"
        },
        "lights": lights_to_uvtt(doc),
    });

    if options.include_image {
        let png_opts = PngExportOptions {
            draw_grid: options.draw_grid_in_image,
            ..Default::default()
        };
        let png = export_png(doc, assets, &png_opts)?;
        let b64 = STANDARD.encode(png);
        root["image"] = Value::String(b64);
    }

    serde_json::to_string_pretty(&root).map_err(|e| ExportUvttError::Json(e.to_string()))
}

fn grid_point_uvtt(p: GridPoint) -> Value {
    json!({ "x": p.x as f64, "y": p.y as f64 })
}

/// Each wall segment becomes a 2-point polyline in grid square units.
fn walls_to_polylines(walls: &[WallSegment], doors: &[Door]) -> Value {
    let door_segments: std::collections::HashSet<_> =
        doors.iter().map(|d| d.segment.normalized()).collect();

    let mut lines = Vec::new();
    for wall in walls {
        let seg = wall.normalized();
        if door_segments.contains(&seg) {
            continue;
        }
        lines.push(json!([
            grid_point_uvtt(seg.a),
            grid_point_uvtt(seg.b),
        ]));
    }
    Value::Array(lines)
}

fn doors_to_portals(doors: &[Door]) -> Value {
    let mut portals = Vec::new();
    for door in doors {
        let seg = door.segment.normalized();
        let mid_x = (seg.a.x + seg.b.x) as f64 / 2.0;
        let mid_y = (seg.a.y + seg.b.y) as f64 / 2.0;
        portals.push(json!({
            "position": { "x": mid_x, "y": mid_y },
            "bounds": [grid_point_uvtt(seg.a), grid_point_uvtt(seg.b)],
            "rotation": 0.0,
            "closed": door.closed,
            "freestanding": false,
        }));
    }
    Value::Array(portals)
}

fn lights_to_uvtt(doc: &MapDocument) -> Value {
    let mut arr = Vec::new();
    for light in &doc.lights {
        let hex = format!(
            "#{:02x}{:02x}{:02x}",
            light.color_rgb[0], light.color_rgb[1], light.color_rgb[2]
        );
        arr.push(json!({
            "position": { "x": light.x as f64, "y": light.y as f64 },
            "range": light.radius as f64,
            "intensity": light.intensity as f64,
            "color": hex,
            "shadows": true,
        }));
    }
    Value::Array(arr)
}

fn objects_los(doc: &MapDocument) -> Value {
    let mut lines = Vec::new();
    for obj in &doc.objects {
        if !obj.blocks_light {
            continue;
        }
        let r = 0.35;
        let cx = obj.x as f64;
        let cy = obj.y as f64;
        lines.push(json!([
            { "x": cx - r, "y": cy - r },
            { "x": cx + r, "y": cy - r },
            { "x": cx + r, "y": cy + r },
            { "x": cx - r, "y": cy + r },
            { "x": cx - r, "y": cy - r },
        ]));
    }
    Value::Array(lines)
}

#[derive(Debug, thiserror::Error)]
pub enum ExportUvttError {
    #[error("json: {0}")]
    Json(String),
    #[error(transparent)]
    Png(#[from] crate::export_png::ExportPngError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{GridPoint, MapDocument};

    #[test]
    fn minimal_uvtt_has_required_fields() {
        let mut doc = MapDocument::new("uvtt", 4, 4).unwrap();
        doc.add_wall(WallSegment {
            a: GridPoint::new(0, 0),
            b: GridPoint::new(1, 0),
        });
        let assets = AssetCatalog::with_placeholders(std::path::Path::new("."));
        let json = export_uvtt_json(
            &doc,
            &assets,
            &UvttExportOptions {
                include_image: false,
                ..Default::default()
            },
        )
        .unwrap();
        let v: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["format"], 0.2);
        assert!(v["resolution"]["pixels_per_grid"].is_number());
        assert!(v["line_of_sight"].is_array());
        assert!(v["portals"].is_array());
        assert!(v["lights"].is_array());
    }
}
