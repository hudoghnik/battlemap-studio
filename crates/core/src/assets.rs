use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use image::RgbaImage;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetKind {
    Floor,
    Object,
    Icon,
    Background,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetEntry {
    pub id: String,
    pub name: String,
    pub kind: AssetKind,
    pub path: PathBuf,
}

#[derive(Debug, Default)]
pub struct AssetCatalog {
    entries: HashMap<String, AssetEntry>,
    cache: RefCell<HashMap<String, RgbaImage>>,
}

impl AssetCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_placeholders(assets_root: &Path) -> Self {
        let mut cat = Self::new();
        cat.register_placeholders(assets_root);
        cat.register_test_pack(assets_root);
        cat
    }

    pub fn with_all(assets_root: &Path) -> Self {
        let mut cat = Self::with_placeholders(assets_root);
        crate::third_party::register_third_party(&mut cat, assets_root);
        crate::user_assets::scan_user_assets(&mut cat, assets_root);
        cat
    }

    pub fn register_path(&mut self, id: String, name: String, kind: AssetKind, path: PathBuf) {
        if !path.is_file() {
            return;
        }
        self.entries.insert(
            id.clone(),
            AssetEntry {
                id,
                name,
                kind,
                path,
            },
        );
    }

    pub fn register_placeholders(&mut self, assets_root: &Path) {
        let placeholders = [
            ("floor_stone", "Stone floor", AssetKind::Floor, "floor_stone.png"),
            ("floor_grass", "Grass floor", AssetKind::Floor, "floor_grass.png"),
            ("obj_crate", "Crate", AssetKind::Object, "obj_crate.png"),
            ("obj_table", "Table", AssetKind::Object, "obj_table.png"),
            ("obj_chair", "Chair", AssetKind::Object, "obj_chair.png"),
            ("obj_barrel", "Barrel", AssetKind::Object, "obj_barrel.png"),
            ("icon_light", "Light icon", AssetKind::Icon, "icon_light.png"),
        ];
        for (id, name, kind, file) in placeholders {
            let path = assets_root.join("assets/placeholders").join(file);
            self.entries.insert(
                id.to_string(),
                AssetEntry {
                    id: id.to_string(),
                    name: name.to_string(),
                    kind,
                    path,
                },
            );
        }
    }

    /// Optional SYNTX smoke-test pack under `assets/test-pack/` (does not replace CC0 placeholders).
    pub fn register_test_pack(&mut self, assets_root: &Path) {
        let base = assets_root.join("assets/test-pack");
        if !base.is_dir() {
            return;
        }

        let floors = [
            (
                "sample_floor_stone",
                "Sample: stone floor",
                "tiles/floor-stone.jpg",
            ),
            (
                "sample_floor_wood",
                "Sample: wood floor",
                "tiles/floor-wood.jpg",
            ),
            (
                "sample_floor_dirt",
                "Sample: dirt floor",
                "tiles/floor-dirt.jpg",
            ),
        ];
        for (id, name, rel) in floors {
            self.try_register(base.join(rel), id, name, AssetKind::Floor);
        }

        let objects = [
            ("sample_chest", "Sample: chest", "objects/transparent/chest.png"),
            ("sample_barrel", "Sample: barrel", "objects/transparent/barrel.png"),
            ("sample_table", "Sample: table", "objects/transparent/table.png"),
            ("sample_bed", "Sample: bed", "objects/transparent/bed.png"),
            ("sample_column", "Sample: column", "objects/transparent/column.png"),
            (
                "sample_campfire",
                "Sample: campfire",
                "objects/transparent/campfire.png",
            ),
            ("sample_bush", "Sample: bush", "objects/transparent/bush.png"),
            ("sample_rock", "Sample: rock", "objects/transparent/rock.png"),
        ];
        for (id, name, rel) in objects {
            self.try_register(base.join(rel), id, name, AssetKind::Object);
        }

        let maps = [
            ("sample_map_crypt", "Map: crypt", "maps/crypt.jpg"),
            ("sample_map_tavern", "Map: tavern", "maps/tavern.jpg"),
            ("sample_map_forest", "Map: forest", "maps/forest.jpg"),
            ("sample_map_ruins", "Map: ruins", "maps/ruins.jpg"),
        ];
        for (id, name, rel) in maps {
            self.try_register(base.join(rel), id, name, AssetKind::Background);
        }

        let fields = [
            ("sample_field_grass", "Field: grass", "maps/fields/grass.jpg"),
            ("sample_field_desert", "Field: desert", "maps/fields/desert.jpg"),
            ("sample_field_steppe", "Field: steppe", "maps/fields/steppe.jpg"),
            (
                "sample_field_dark_earth",
                "Field: dark earth",
                "maps/fields/dark-earth.jpg",
            ),
            (
                "sample_field_shallow_sea",
                "Field: shallow sea",
                "maps/fields/shallow-sea.jpg",
            ),
            ("sample_field_snow", "Field: snow", "maps/fields/snow.jpg"),
            ("sample_field_swamp", "Field: swamp", "maps/fields/swamp.jpg"),
            (
                "sample_field_flagstone",
                "Field: flagstone",
                "maps/fields/flagstone.jpg",
            ),
        ];
        for (id, name, rel) in fields {
            self.try_register(base.join(rel), id, name, AssetKind::Background);
        }
    }

    fn try_register(&mut self, path: PathBuf, id: &str, name: &str, kind: AssetKind) {
        if !path.is_file() {
            return;
        }
        self.entries.insert(
            id.to_string(),
            AssetEntry {
                id: id.to_string(),
                name: name.to_string(),
                kind,
                path,
            },
        );
    }

    pub fn register_user_png(
        &mut self,
        id: String,
        name: String,
        kind: AssetKind,
        path: PathBuf,
    ) -> Result<(), AssetError> {
        if !path.exists() {
            return Err(AssetError::NotFound(path));
        }
        self.register_path(id, name, kind, path);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&AssetEntry> {
        self.entries.get(id)
    }

    pub fn entries(&self) -> impl Iterator<Item = &AssetEntry> {
        self.entries.values()
    }

    pub fn floors(&self) -> impl Iterator<Item = &AssetEntry> {
        self.entries.values().filter(|e| e.kind == AssetKind::Floor)
    }

    pub fn objects(&self) -> impl Iterator<Item = &AssetEntry> {
        self.entries
            .values()
            .filter(|e| e.kind == AssetKind::Object)
    }

    pub fn backgrounds(&self) -> impl Iterator<Item = &AssetEntry> {
        self.entries
            .values()
            .filter(|e| e.kind == AssetKind::Background)
    }

    pub fn load_rgba(&self, entry: &AssetEntry) -> Option<RgbaImage> {
        if let Some(img) = self.cache.borrow().get(&entry.id) {
            return Some(img.clone());
        }
        let img = image::open(&entry.path).ok()?.to_rgba8();
        self.cache.borrow_mut().insert(entry.id.clone(), img.clone());
        Some(img)
    }
}

pub struct PlaceholderAssets;

impl PlaceholderAssets {
    /// Write CC0 placeholder PNGs into `dir`.
    pub fn write_all(dir: &Path) -> Result<(), AssetError> {
        fs::create_dir_all(dir)?;
        write_checker(dir.join("floor_stone.png"), [90, 95, 105], [70, 75, 85], 64)?;
        write_checker(dir.join("floor_grass.png"), [60, 110, 55], [45, 90, 40], 64)?;
        write_box(dir.join("obj_crate.png"), [140, 90, 50], 48)?;
        write_box(dir.join("obj_table.png"), [100, 70, 45], 56)?;
        write_box(dir.join("obj_chair.png"), [80, 60, 40], 40)?;
        write_box(dir.join("obj_barrel.png"), [110, 75, 35], 44)?;
        write_glow_icon(dir.join("icon_light.png"), 32)?;
        Ok(())
    }
}

fn write_checker(path: PathBuf, c1: [u8; 3], c2: [u8; 3], size: u32) -> Result<(), AssetError> {
    let mut img = RgbaImage::new(size, size);
    let tile = size / 8;
    for y in 0..size {
        for x in 0..size {
            let pick = ((x / tile) + (y / tile)) % 2 == 0;
            let c = if pick { c1 } else { c2 };
            img.put_pixel(x, y, image::Rgba([c[0], c[1], c[2], 255]));
        }
    }
    img.save(&path).map_err(|e| AssetError::Image(e.to_string()))?;
    Ok(())
}

fn write_box(path: PathBuf, rgb: [u8; 3], size: u32) -> Result<(), AssetError> {
    let mut img = RgbaImage::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let border = x < 2 || y < 2 || x >= size - 2 || y >= size - 2;
            let alpha = if border { 255 } else { 200 };
            img.put_pixel(x, y, image::Rgba([rgb[0], rgb[1], rgb[2], alpha]));
        }
    }
    img.save(&path).map_err(|e| AssetError::Image(e.to_string()))?;
    Ok(())
}

fn write_glow_icon(path: PathBuf, size: u32) -> Result<(), AssetError> {
    let mut img = RgbaImage::new(size, size);
    let cx = size as i32 / 2;
    let cy = size as i32 / 2;
    for y in 0..size {
        for x in 0..size {
            let dx = x as i32 - cx;
            let dy = y as i32 - cy;
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < size as f32 / 2.0 {
                let t = 1.0 - d / (size as f32 / 2.0);
                let a = (255.0 * t) as u8;
                img.put_pixel(x, y, image::Rgba([255, 230, 120, a]));
            }
        }
    }
    img.save(&path).map_err(|e| AssetError::Image(e.to_string()))?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    #[error("file not found: {0:?}")]
    NotFound(PathBuf),
    #[error("image: {0}")]
    Image(String),
    #[error("unsupported image format: {0}")]
    UnsupportedFormat(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_placeholder_pngs() {
        let dir = tempfile::tempdir().unwrap();
        PlaceholderAssets::write_all(dir.path()).unwrap();
        assert!(dir.path().join("floor_stone.png").exists());
    }

    #[test]
    fn registers_test_pack_when_present() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root");
        let cat = AssetCatalog::with_placeholders(root);
        assert!(cat.get("floor_stone").is_some());
        if root.join("assets/test-pack/tiles/floor-stone.jpg").is_file() {
            assert!(cat.get("sample_floor_stone").is_some());
            assert!(cat.get("sample_chest").is_some());
            assert!(cat.get("sample_field_grass").is_some());
        }
    }
}
