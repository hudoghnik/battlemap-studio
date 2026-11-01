//! Register CC0 / CC-BY third-party packs under `assets/third-party/`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::assets::{AssetCatalog, AssetKind};

const LEGACY_SKIP_IN_BATCH: &[&str] = &[
    "kenney-furniture-topdown",
    "kenney-scribble-dungeons",
    "sbs-top-down-dungeon",
    "ever-rogue",
];

/// Browser section label (before `:` in display name).
const PACK_BROWSER_GROUP: &[(&str, &str)] = &[
    ("0x72-dungeon-tileset-ii", "Dungeon"),
    ("angrysnail-graveyard", "Cemetery"),
    ("ansimuz-rpg-town", "Outdoor"),
    ("ansimuz-trees-bushes", "Nature/Trees"),
    ("biodegradableguy-haunted-graveyard", "Cemetery"),
    ("butterhands-doomland", "Outdoor"),
    ("chasersgaming-cemetery-nes", "Cemetery"),
    ("davididev-pine", "Nature/Trees"),
    ("dcss-dungeon", "Dungeon"),
    ("destron-blue-castle", "Castle"),
    ("destron-dungeon-64", "Dungeon"),
    ("erukolindo-tiny-top-down", "Outdoor"),
    ("ettingrinder-dark-fantasy-scenery", "Nature/Plants"),
    ("ettingrinder-haunted-trees", "Nature/Trees"),
    ("favabeans-1bit-graveyard", "Cemetery"),
    ("ferrin-cavern-battlemap", "Dungeon"),
    ("freegamesprites-forest", "Nature/Trees"),
    ("hapiel-opp-castle", "Castle"),
    ("hapiel-opp-village", "Outdoor"),
    ("ida-cute-forest", "Nature/Plants"),
    ("idylwild-foliage", "Nature/Trees"),
    ("ignasd-rocks", "Nature/Rocks"),
    ("isaiah658-pixel-pack-1", "Outdoor"),
    ("jaredchansen-big-trees", "Nature/Trees"),
    ("karsiori-tree-pack", "Nature/Trees"),
    ("kenney-foliage-pack", "Nature/Trees"),
    ("kenney-foliage-sprites", "Nature/Trees"),
    ("kenney-medieval-rts", "Outdoor"),
    ("kenney-roguelike-caves-dungeons", "Dungeon"),
    ("kenney-roguelike-indoor", "Dungeon"),
    ("kenney-roguelike-rpg", "Outdoor"),
    ("kenney-rpg-urban", "Outdoor"),
    ("kenney-tiny-battle", "Outdoor"),
    ("kenney-tiny-dungeon", "Dungeon"),
    ("kenney-tiny-farm", "Outdoor"),
    ("kenney-tiny-town", "Outdoor"),
    ("lumiolab-dark-woods", "Nature/Trees"),
    ("madameberry-crystals", "Nature/Plants"),
    ("marionline-forest-graveyard", "Cemetery"),
    ("mushra-brown-rock", "Nature/Rocks"),
    ("mutantleg-cemetery", "Cemetery"),
    ("ninja-adventure-tilesets", "Outdoor"),
    ("omniclause-1bit-cemetery", "Cemetery"),
    ("pav-forest-16", "Nature/Trees"),
    ("peterfield-mushrooms", "Nature/Plants"),
    ("prime8-simple-stones", "Nature/Rocks"),
    ("prime8-trees-topdown", "Nature/Trees"),
    ("prushik-rocks", "Nature/Rocks"),
    ("reactorcore-nature-surface", "Nature/Plants"),
    ("redvoxel-rocks", "Nature/Rocks"),
    ("sbs-tiny-top-down", "Outdoor"),
    ("shade-puny-dungeon", "Dungeon"),
    ("shade-puny-world", "Outdoor"),
    ("spiderdave-tombstones", "Cemetery"),
    ("spriteshift-hummingbird-forest", "Nature/Trees"),
    ("utilizator-magic-forest", "Nature/Trees"),
    ("warlock-tree-trunks-bushes", "Nature/Trees"),
    ("zanin-plant-clutter", "Nature/Plants"),
];

pub fn register_third_party(catalog: &mut AssetCatalog, assets_root: &Path) {
    let base = assets_root.join("assets/third-party");
    if !base.is_dir() {
        return;
    }

    register_kenney_furniture(catalog, &base.join("kenney-furniture-topdown"));
    register_kenney_scribble(catalog, &base.join("kenney-scribble-dungeons/Default (64px)"));
    register_sbs_tiles(catalog, &base.join("sbs-top-down-dungeon"));
    register_ever_rogue_reference(catalog, &base.join("ever-rogue"));

    register_batch2_packs(catalog, &base);
}

fn register_batch2_packs(catalog: &mut AssetCatalog, base: &Path) {
    let Ok(slugs) = fs::read_dir(base) else {
        return;
    };

    for entry in slugs.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let slug = entry.file_name().to_string_lossy().into_owned();
        if LEGACY_SKIP_IN_BATCH.iter().any(|s| *s == slug) {
            continue;
        }

        match slug.as_str() {
            "dcss-dungeon" => register_dcss_catalog_subset(catalog, &path),
            "0x72-dungeon-tileset-ii" => register_0x72_catalog_subset(catalog, &path),
            "isaiah658-pixel-pack-1" => register_isaiah658_catalog_subset(catalog, &path),
            _ => register_pack_pngs(catalog, &path, &slug),
        }
    }
}

fn browser_group(slug: &str) -> &str {
    PACK_BROWSER_GROUP
        .iter()
        .find(|(s, _)| *s == slug)
        .map(|(_, g)| *g)
        .unwrap_or("Outdoor")
}

fn register_pack_pngs(catalog: &mut AssetCatalog, pack_dir: &Path, slug: &str) {
    let group = browser_group(slug);
    let mut seen = HashMap::<String, u32>::new();
    walk_pngs(pack_dir, PathBuf::new(), &mut |path, rel| {
        if should_skip_generic_file(rel, path) {
            return;
        }
        let Some(kind) = classify_generic(rel, path) else {
            return;
        };
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("item");
        let label = if rel.as_os_str().is_empty() {
            stem.to_string()
        } else {
            format!("{}/{}", rel.display(), stem)
        };
        let id = unique_id(slug, rel, stem, &mut seen);
        let name = format!("{group}: {label}");
        catalog.register_path(id, name, kind, path.to_path_buf());
    });
}

/// DCSS: catalog grass/sigils floors, doors, altars, statues, trees, traps, root props.
/// Skips `wall/`, `vaults/`, `water/`, and bulk `floor/*.png` (still on disk for Import).
fn register_dcss_catalog_subset(catalog: &mut AssetCatalog, pack_dir: &Path) {
    let slug = "dcss-dungeon";
    let group = "Dungeon/DCSS";
    let mut seen = HashMap::<String, u32>::new();
    walk_pngs(pack_dir, PathBuf::new(), &mut |path, rel| {
        if !dcss_include_in_catalog(rel) {
            return;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("item");
        let kind = classify_dcss(rel, stem);
        let label = format!("{}/{}", rel.display(), stem);
        let id = unique_id(slug, rel, stem, &mut seen);
        let name = format!("{group}: {label}");
        catalog.register_path(id, name, kind, path.to_path_buf());
    });
}

fn dcss_include_in_catalog(rel: &Path) -> bool {
    let s = rel.to_string_lossy().replace('\\', "/");
    if s.starts_with("wall/")
        || s.starts_with("vaults/")
        || s.starts_with("water/")
    {
        return false;
    }
    if s.starts_with("floor/grass/") || s.starts_with("floor/sigils/") {
        return true;
    }
    if s.starts_with("floor/") {
        return false;
    }
    s.starts_with("doors/")
        || s.starts_with("altars/")
        || s.starts_with("statues/")
        || s.starts_with("trees/")
        || s.starts_with("traps/")
        || !s.contains('/')
}

fn classify_dcss(rel: &Path, stem: &str) -> AssetKind {
    let s = rel.to_string_lossy().replace('\\', "/");
    if s.starts_with("floor/") || stem.contains("floor") {
        return AssetKind::Floor;
    }
    AssetKind::Object
}

/// 0x72: full atlas sheets as Maps; sliced `frames/` floors + walls only (rest on disk).
fn register_0x72_catalog_subset(catalog: &mut AssetCatalog, pack_dir: &Path) {
    let slug = "0x72-dungeon-tileset-ii";
    let group = "Dungeon/0x72";
    let mut seen = HashMap::<String, u32>::new();

    if let Ok(read) = fs::read_dir(pack_dir) {
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            let lower = stem.to_ascii_lowercase();
            if lower.contains("atlas") || lower.contains("tileset") {
                let id = unique_id(slug, Path::new(""), stem, &mut seen);
                let name = format!("{group}: sheet {stem}");
                catalog.register_path(id, name, AssetKind::Background, path);
            }
        }
    }

    let frames = pack_dir.join("frames");
    walk_pngs(&frames, PathBuf::from("frames"), &mut |path, rel| {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("frame");
        let lower = stem.to_ascii_lowercase();
        let kind = if lower.starts_with("floor_") {
            AssetKind::Floor
        } else if lower.starts_with("wall_") {
            AssetKind::Floor
        } else {
            return;
        };
        let label = format!("{}/{}", rel.display(), stem);
        let id = unique_id(slug, rel, stem, &mut seen);
        let name = format!("{group}: {label}");
        catalog.register_path(id, name, kind, path.to_path_buf());
    });
}

/// Isaiah658: terrain tiles + trees/shrubs objects (buildings/furniture stay on disk).
fn register_isaiah658_catalog_subset(catalog: &mut AssetCatalog, pack_dir: &Path) {
    let slug = "isaiah658-pixel-pack-1";
    let group = "Outdoor/Isaiah658";
    let mut seen = HashMap::<String, u32>::new();

    for sub in [
        "Tiles/Grass",
        "Tiles/Dirt Path",
        "Tiles/Street",
        "Tiles/Cliff",
        "Objects/Trees and Shrubs",
    ] {
        let dir = pack_dir.join(sub);
        let rel_base = PathBuf::from(sub);
        walk_pngs(&dir, rel_base, &mut |path, rel| {
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("item");
            let kind = if sub.starts_with("Tiles/") {
                AssetKind::Floor
            } else {
                AssetKind::Object
            };
            let label = format!("{}/{}", rel.display(), stem);
            let id = unique_id(slug, rel, stem, &mut seen);
            let name = format!("{group}: {label}");
            catalog.register_path(id, name, kind, path.to_path_buf());
        });
    }
}

fn should_skip_generic_file(rel: &Path, path: &Path) -> bool {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if stem == "license" {
        return true;
    }
    if stem == "tiles" || stem.starts_with("tiles_") {
        return true;
    }
    let rel_s = rel.to_string_lossy().replace('\\', "/");
    if rel_s.eq_ignore_ascii_case("license.txt") {
        return true;
    }
    false
}

fn classify_generic(rel: &Path, path: &Path) -> Option<AssetKind> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let rel_s = rel.to_string_lossy().replace('\\', "/").to_ascii_lowercase();

    if rel_s.contains("tilemap")
        || stem.contains("tilemap")
        || stem.contains("tileset")
        || stem.ends_with("_sheet")
        || stem.contains("spritesheet")
    {
        return Some(AssetKind::Background);
    }

    if rel_s.contains("/tilemap/") {
        return Some(AssetKind::Background);
    }

    if stem.starts_with("wall")
        || stem.starts_with("door")
        || stem.contains("arrow")
        || stem.starts_with("doorway")
    {
        return None;
    }

    if stem.starts_with("floor")
        || stem.starts_with("track")
        || rel_s.contains("/floors/")
        || rel_s.contains("/floor/")
        || rel_s.ends_with("/floors")
    {
        return Some(AssetKind::Floor);
    }

    if rel_s.contains("/tiles/") && (rel_s.contains("dungeon") || rel_s.contains("cave")) {
        return Some(AssetKind::Floor);
    }

    Some(AssetKind::Object)
}

fn walk_pngs(dir: &Path, rel: PathBuf, f: &mut impl FnMut(&Path, &Path)) {
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            let mut child_rel = rel.clone();
            child_rel.push(name);
            walk_pngs(&path, child_rel, f);
        } else if path.extension().and_then(|e| e.to_str()) == Some("png") {
            f(&path, &rel);
        }
    }
}

fn unique_id(slug: &str, rel: &Path, stem: &str, seen: &mut HashMap<String, u32>) -> String {
    let mut base = format!(
        "{}_{}_{}",
        slug.replace('-', "_"),
        sanitize_id(&rel.to_string_lossy()),
        sanitize_id(stem)
    );
    if base.len() > 72 {
        base.truncate(72);
    }
    let count = seen.entry(base.clone()).or_insert(0);
    *count += 1;
    if *count == 1 {
        base
    } else {
        format!("{base}_{}", *count)
    }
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

    #[test]
    fn batch2_grouped_entries_when_present() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace");
        let mut cat = AssetCatalog::new();
        register_third_party(&mut cat, root);
        let tp = root.join("assets/third-party/mushra-brown-rock");
        if !tp.is_dir() {
            return;
        }
        assert!(
            cat.objects()
                .chain(cat.floors())
                .any(|e| e.name.starts_with("Nature/Rocks:")),
            "expected Nature/Rocks grouped name"
        );
    }
}
