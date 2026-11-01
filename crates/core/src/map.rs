use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MAX_GRID_DIMENSION: u32 = 100;
pub const DEFAULT_PIXELS_PER_GRID: u32 = 70;
pub const PROJECT_SCHEMA_VERSION: u32 = 1;

/// Integer grid corner / cell coordinate (cells: 0..width-1, corners: 0..width).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GridPoint {
    pub x: i32,
    pub y: i32,
}

impl GridPoint {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FloorCell {
    /// Index into project asset list, or None for flat color fill.
    pub texture_asset: Option<String>,
    pub color_rgb: [u8; 3],
}

impl Default for FloorCell {
    fn default() -> Self {
        Self {
            texture_asset: None,
            color_rgb: [40, 44, 52],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WallSegment {
    pub a: GridPoint,
    pub b: GridPoint,
}

impl WallSegment {
    pub fn normalized(&self) -> Self {
        if (self.a.x, self.a.y) <= (self.b.x, self.b.y) {
            *self
        } else {
            Self {
                a: self.b,
                b: self.a,
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Door {
    pub segment: WallSegment,
    pub closed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ObjectId(pub Uuid);

impl ObjectId {
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapBackground {
    pub asset_id: String,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    #[serde(default = "default_true")]
    pub locked: bool,
}

fn default_opacity() -> f32 {
    0.85
}

fn default_true() -> bool {
    true
}

fn default_scale() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapObject {
    pub id: ObjectId,
    pub asset_id: String,
    /// Center position in grid units (fractional allowed).
    pub x: f32,
    pub y: f32,
    /// Radians.
    pub rotation: f32,
    #[serde(default = "default_scale")]
    pub scale: f32,
    pub blocks_light: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LightSource {
    pub id: ObjectId,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub color_rgb: [u8; 3],
    pub intensity: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapDocument {
    pub schema_version: u32,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub pixels_per_grid: u32,
    pub show_grid_overlay: bool,
    pub floor: Vec<(GridPoint, FloorCell)>,
    pub walls: Vec<WallSegment>,
    pub doors: Vec<Door>,
    pub objects: Vec<MapObject>,
    pub lights: Vec<LightSource>,
    #[serde(default)]
    pub background: Option<MapBackground>,
}

impl MapDocument {
    pub fn new(name: impl Into<String>, width: u32, height: u32) -> Result<Self, MapError> {
        validate_dimensions(width, height)?;
        Ok(Self {
            schema_version: PROJECT_SCHEMA_VERSION,
            name: name.into(),
            width,
            height,
            pixels_per_grid: DEFAULT_PIXELS_PER_GRID,
            show_grid_overlay: true,
            floor: Vec::new(),
            walls: Vec::new(),
            doors: Vec::new(),
            objects: Vec::new(),
            lights: Vec::new(),
            background: None,
        })
    }

    pub fn floor_cell(&self, p: GridPoint) -> Option<&FloorCell> {
        self.floor.iter().find(|(gp, _)| *gp == p).map(|(_, c)| c)
    }

    pub fn set_floor_cell(&mut self, p: GridPoint, cell: FloorCell) {
        if let Some(entry) = self.floor.iter_mut().find(|(gp, _)| *gp == p) {
            entry.1 = cell;
        } else {
            self.floor.push((p, cell));
        }
    }

    pub fn remove_floor_cell(&mut self, p: GridPoint) {
        self.floor.retain(|(gp, _)| *gp != p);
    }

    pub fn add_wall(&mut self, segment: WallSegment) -> bool {
        let segment = segment.normalized();
        if segment.a == segment.b {
            return false;
        }
        if !self.segment_on_grid(&segment) {
            return false;
        }
        if self.walls.contains(&segment) {
            return false;
        }
        self.walls.push(segment);
        true
    }

    pub fn remove_wall(&mut self, segment: &WallSegment) -> bool {
        let n = segment.normalized();
        let before = self.walls.len();
        self.walls.retain(|w| w.normalized() != n);
        self.doors.retain(|d| d.segment.normalized() != n);
        self.walls.len() < before
    }

    pub fn upsert_door(&mut self, door: Door) -> Result<(), MapError> {
        let seg = door.segment.normalized();
        if !self.walls.contains(&seg) {
            return Err(MapError::DoorWithoutWall);
        }
        self.doors.retain(|d| d.segment.normalized() != seg);
        self.doors.push(Door {
            segment: seg,
            closed: door.closed,
        });
        Ok(())
    }

    pub fn remove_door(&mut self, segment: &WallSegment) -> bool {
        let n = segment.normalized();
        let before = self.doors.len();
        self.doors.retain(|d| d.segment.normalized() != n);
        self.doors.len() < before
    }

    pub fn segment_on_grid(&self, segment: &WallSegment) -> bool {
        let a_ok = self.corner_in_bounds(segment.a);
        let b_ok = self.corner_in_bounds(segment.b);
        if !(a_ok && b_ok) {
            return false;
        }
        let dx = (segment.a.x - segment.b.x).abs();
        let dy = (segment.a.y - segment.b.y).abs();
        (dx + dy) == 1
    }

    pub fn corner_in_bounds(&self, p: GridPoint) -> bool {
        p.x >= 0
            && p.y >= 0
            && p.x <= self.width as i32
            && p.y <= self.height as i32
    }

    pub fn cell_in_bounds(&self, p: GridPoint) -> bool {
        p.x >= 0
            && p.y >= 0
            && p.x < self.width as i32
            && p.y < self.height as i32
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MapError {
    #[error("grid dimensions must be 1..={MAX_GRID_DIMENSION}")]
    InvalidDimensions,
    #[error("door must be placed on an existing wall segment")]
    DoorWithoutWall,
    #[error("unsupported project schema version")]
    UnsupportedSchema,
}

pub fn validate_dimensions(width: u32, height: u32) -> Result<(), MapError> {
    if width == 0 || height == 0 || width > MAX_GRID_DIMENSION || height > MAX_GRID_DIMENSION {
        return Err(MapError::InvalidDimensions);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_segment_normalization() {
        let s = WallSegment {
            a: GridPoint::new(2, 1),
            b: GridPoint::new(1, 1),
        };
        let n = s.normalized();
        assert_eq!(n.a, GridPoint::new(1, 1));
        assert_eq!(n.b, GridPoint::new(2, 1));
    }

    #[test]
    fn add_wall_and_door() {
        let mut map = MapDocument::new("test", 10, 10).unwrap();
        let seg = WallSegment {
            a: GridPoint::new(0, 0),
            b: GridPoint::new(1, 0),
        };
        assert!(map.add_wall(seg));
        assert!(map.upsert_door(Door {
            segment: seg,
            closed: true,
        })
        .is_ok());
    }
}
