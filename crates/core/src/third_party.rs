//! Register CC0 third-party packs under `assets/third-party/`.

use std::fs;
use std::path::Path;

use crate::assets::{AssetCatalog, AssetKind};

pub fn register_third_party(catalog: &mut AssetCatalog, assets_root: &Path) {
    let base = assets_root.join("assets/third-party");
    if !base.is_dir() {
        return;
    }

    register_kenney_furniture(catalog, &base.join("kenney-furniture-topdown"));
    register_kenney_scribble(catalog, &base.join("kenney-scribble-dungeons/Default (64px)"));
    register_sbs_tiles(catalog, &base.join("sbs-top-down-dungeon"));
    register_ever_rogue_reference(catalog, &base.join("ever-rogue"));
}

fn register_kenney_furniture(catalog: &mut AssetCatalog, dir: &Path) {
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("png") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("item");
        let lower = stem.to_ascii_lowercase();
        let kind = if lower.starts_with("floor") {
            AssetKind::Floor
        } else if lower.starts_with("wall") || lower.starts_with("doorway") || lower == "door" {
            continue;
        } else {
            AssetKind::Object
        };
        let id = format!("kenney_furn_{}", sanitize_id(stem));
        let name = format!("Kenney: {stem}");
        catalog.register_path(id, name, kind, path);
    }
}

fn register_kenney_scribble(catalog: &mut AssetCatalog, dir: &Path) {
    if !dir.is_dir() {
        return;
    }
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("png") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("item");
        let lower = stem.to_ascii_lowercase();
        if lower == "tiles" || lower.starts_with("tiles_") {
            continue;
        }
        if lower.starts_with("wall") || lower.starts_with("door") || lower.contains("arrow") {
            continue;
        }
        let kind = if lower.starts_with("floor") || lower.starts_with("track") {
            AssetKind::Floor
        } else {
            AssetKind::Object
        };
        let id = format!("kenney_scribble_{}", sanitize_id(stem));
        let name = format!("Kenney SD: {stem}");
        catalog.register_path(id, name, kind, path);
    }
}

fn register_sbs_tiles(catalog: &mut AssetCatalog, dir: &Path) {
    for sub in ["floors", "walls"] {
        let folder = dir.join(sub);
        let Ok(read) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("tile");
            let id = format!("sbs_{sub}_{}", sanitize_id(stem));
            let name = format!("SBS {sub}: {stem}");
            catalog.register_path(id, name, AssetKind::Floor, path);
        }
    }
}

fn register_ever_rogue_reference(catalog: &mut AssetCatalog, dir: &Path) {
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("png") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("sheet");
        let id = format!("ever_rogue_{}", sanitize_id(stem));
        let name = format!("Efilheim sheet: {stem}");
        catalog.register_path(id, name, AssetKind::Background, path);
    }
}

fn sanitize_id(stem: &str) -> String {
    stem.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .chars()
        .take(48)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn registers_kenney_table_and_sbs_floor_when_present() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace");
        let mut cat = AssetCatalog::new();
        register_third_party(&mut cat, root);
        let tp = root.join("assets/third-party");
        if !tp.is_dir() {
            return;
        }
        assert!(cat.get("kenney_furn_tableround").is_some());
        assert!(cat.get("kenney_scribble_crate").is_some());
        assert!(cat.floors().any(|e| e.id.starts_with("sbs_floors_")));
    }
}
