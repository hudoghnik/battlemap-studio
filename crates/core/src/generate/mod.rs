//! Procedural battlemap generation (Heroes III RMG–inspired zone graph + themed fills).
//!
//! Presets: RandomRooms, Tavern, Cemetery, Clearing, Dungeon, House, Castle, Arena.
//! Same `seed` string yields identical layout and object counts (see unit tests).

mod connect;
mod fill;
mod layout;
mod presets;
mod rng;

pub use connect::{CarvedMap, ConnectionKind};
pub use fill::{pick_floor, pick_object, ThemeAssets};
pub use layout::{LayoutKind, RoomGraph, RoomRole};
pub use presets::{
    ArenaParams, CastleParams, CemeteryParams, ClearingParams, Density, DungeonParams,
    GenerateParams, GeneratePreset, HouseParams, TavernParams,
};
pub use rng::Rng;

use std::collections::HashSet;

use crate::assets::AssetCatalog;
use crate::map::{validate_dimensions, GridPoint, MapDocument, MapError};

use connect::{
    apply_perimeter_walls, carve_graph, central_path_cells, fence_yard, place_doors_on_connections,
};
use fill::{
    density_multiplier, ensure_passable, fill_floors, fill_floors_wang, fill_outdoor_floor,
    paint_path, place_object_at, place_object_at_origin, place_torch_lights, prefer_asset,
    reserve_corridor_center, role_object_budget, scatter_in_room, scatter_outdoor,
    can_place_footprint_at,
};
use layout::{build_layout, open_yard};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GenerateError {
    #[error(transparent)]
    Map(#[from] MapError),
    #[error("generation produced no walkable area")]
    EmptyMap,
}

/// Replace map content in `doc` according to `params`. Resizes grid when width/height differ.
pub fn generate_into_document(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
) -> Result<(), GenerateError> {
    validate_dimensions(params.width, params.height)?;
    if doc.width != params.width || doc.height != params.height {
        doc.width = params.width;
        doc.height = params.height;
    }
    doc.walls.clear();
    doc.doors.clear();
    doc.floor.clear();
    doc.objects.clear();
    doc.lights.clear();

    let mut rng = Rng::from_seed_string(&format!("{}:{}", params.seed, params.preset.label()));
    let layout = params.effective_layout();

    match params.preset {
        GeneratePreset::RandomRooms => generate_indoor_skeleton(doc, params, catalog, &mut rng, layout, 6),
        GeneratePreset::Tavern => generate_tavern(doc, params, catalog, &mut rng),
        GeneratePreset::Cemetery => generate_cemetery(doc, params, catalog, &mut rng),
        GeneratePreset::Clearing => generate_clearing(doc, params, catalog, &mut rng),
        GeneratePreset::Dungeon => generate_dungeon(doc, params, catalog, &mut rng),
        GeneratePreset::House => generate_house(doc, params, catalog, &mut rng),
        GeneratePreset::Castle => generate_castle(doc, params, catalog, &mut rng),
        GeneratePreset::Arena => generate_arena(doc, params, catalog, &mut rng),
    }
}

fn generate_indoor_skeleton(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
    layout: layout::LayoutKind,
    room_target: usize,
) -> Result<(), GenerateError> {
    let graph = build_layout(layout, doc.width, doc.height, room_target, rng);
    let carved = carve_graph(doc, &graph, rng, false);
    if carved.walkable.is_empty() {
        return Err(GenerateError::EmptyMap);
    }
    let floor = pick_floor(catalog, "Dungeon", &["floor", "stone", "tile"], "floor_stone");
    fill_floors(doc, &carved, &floor, None, rng);
    apply_perimeter_walls(doc, &carved.walkable);
    place_doors_on_connections(doc, &graph, &carved.walkable, rng, 0);
    scatter_role_props(doc, &graph, &carved, params, catalog, rng);
    ensure_passable(doc, &carved, catalog);
    Ok(())
}

fn generate_tavern(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
) -> Result<(), GenerateError> {
    let layout = layout::LayoutKind::Bsp;
    let graph = build_layout(layout, doc.width, doc.height, 5, rng);
    let carved = carve_graph(doc, &graph, rng, false);
    if carved.walkable.is_empty() {
        return Err(GenerateError::EmptyMap);
    }
    if !fill_floors_wang(doc, &carved, catalog, "wood", rng) {
        let floor = pick_floor(
            catalog,
            "Tavern",
            &["wood", "plank"],
            "sample_floor_wood",
        );
        fill_floors(doc, &carved, &floor, None, rng);
    }
    apply_perimeter_walls(doc, &carved.walkable);
    place_doors_on_connections(doc, &graph, &carved.walkable, rng, 0);

    let reserved = reserve_corridor_center(&carved.walkable, &graph);
    let tp = &params.tavern;
    let tables = tp.tables.clamp(2, 24) as usize;
    let catalog_ref = catalog;
    scatter_in_room(
        doc,
        catalog,
        &graph,
        &carved,
        graph.rooms.len().saturating_sub(1).min(1),
        tables,
        &|_| prefer_asset(catalog_ref, "tavern_table_2x1", "Tavern", &["table"]),
        &reserved,
        rng,
    );
    for _ in 0..tables * tp.chairs_per_table.min(4) as usize {
        if let Some(id) = prefer_asset(catalog, "tavern_chair_1x1", "Tavern", &["chair", "stool"]) {
            let room = graph.rooms.first().map(|r| r.center()).unwrap_or(GridPoint::new(2, 2));
            place_object_at(
                doc,
                catalog,
                &id,
                room.x as f32 + rng.gen_range_i32(0..=2) as f32 + 0.5,
                room.y as f32 + rng.gen_range_i32(0..=2) as f32 + 0.5,
                rng,
            );
        }
    }
    if tp.bar {
        if let Some(id) =
            prefer_asset(catalog, "tavern_table_2x1", "Tavern", &["counter", "bar", "table"])
        {
            let hub = graph.rooms.first().map(|r| r.center()).unwrap_or(GridPoint::new(1, 1));
            let ox = hub.x - 1;
            let oy = hub.y - 1;
            if can_place_footprint_at(doc, &carved, &reserved, &HashSet::new(), ox, oy, 2, 1) {
                place_object_at_origin(doc, catalog, &id, ox, oy, rng);
            }
        }
    }
    if tp.hearth {
        if let Some(id) =
            prefer_asset(catalog, "tavern_hearth_2x2", "Tavern", &["fire", "fireplace", "hearth"])
        {
            let c = graph.rooms[0].center();
            let ox = c.x - 1;
            let oy = c.y - 1;
            if can_place_footprint_at(doc, &carved, &reserved, &HashSet::new(), ox, oy, 2, 2) {
                place_object_at_origin(doc, catalog, &id, ox, oy, rng);
                doc.lights.push(crate::map::LightSource {
                    id: crate::map::ObjectId::new_v4(),
                    x: ox as f32 + 1.0,
                    y: oy as f32 + 1.0,
                    radius: 4.0,
                    color_rgb: [255, 180, 80],
                    intensity: 1.0,
                });
            }
        }
    }
    scatter_in_room(
        doc,
        catalog,
        &graph,
        &carved,
        0,
        4,
        &|_| prefer_asset(catalog_ref, "tavern_barrel_1x1", "Tavern", &["barrel"]),
        &reserved,
        rng,
    );
    ensure_passable(doc, &carved, catalog);
    Ok(())
}

fn generate_cemetery(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
) -> Result<(), GenerateError> {
    let graph = open_yard(doc.width, doc.height);
    let carved = carve_graph(doc, &graph, rng, false);
    let grass = pick_floor(catalog, "Field", &["grass"], "floor_grass");
    fill_outdoor_floor(doc, &grass);
    if params.cemetery.fence {
        fence_yard(doc);
    }
    let cp = &params.cemetery;
    let catalog_ref = catalog;
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        cp.gravestones.clamp(4, 80) as usize,
        &|_| pick_object(catalog_ref, "Cemetery", &["stone", "grave", "tomb", "cross"]),
        &HashSet::new(),
        rng,
    );
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        cp.mausoleums.clamp(0, 4) as usize,
        &|_| pick_object(catalog_ref, "Cemetery", &["mausoleum", "crypt", "altar", "statue"]),
        &HashSet::new(),
        rng,
    );
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        cp.trees.clamp(0, 20) as usize,
        &|_| pick_object(catalog_ref, "Nature/Trees", &["tree"]),
        &HashSet::new(),
        rng,
    );
    ensure_passable(doc, &carved, catalog);
    Ok(())
}

fn generate_clearing(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
) -> Result<(), GenerateError> {
    let graph = open_yard(doc.width, doc.height);
    let carved = carve_graph(doc, &graph, rng, false);
    let grass = pick_floor(catalog, "Field", &["grass"], "floor_grass");
    fill_outdoor_floor(doc, &grass);
    let cp = &params.clearing;
    if cp.path {
        let dirt = pick_floor(catalog, "Field", &["dirt", "path", "earth"], "sample_floor_dirt");
        let path = central_path_cells(doc.width as i32, doc.height as i32);
        paint_path(doc, &path, &dirt);
    }
    let catalog_ref = catalog;
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        cp.bushes.clamp(0, 60) as usize,
        &|_| pick_object(catalog_ref, "Nature/Plants", &["bush", "fern", "plant"]),
        &HashSet::new(),
        rng,
    );
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        cp.trees.clamp(0, 40) as usize,
        &|_| pick_object(catalog_ref, "Nature/Trees", &["tree"]),
        &HashSet::new(),
        rng,
    );
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        cp.rocks.clamp(0, 20) as usize,
        &|_| pick_object(catalog_ref, "Nature/Rocks", &["rock", "stone", "boulder"]),
        &HashSet::new(),
        rng,
    );
    ensure_passable(doc, &carved, catalog);
    Ok(())
}

fn generate_dungeon(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
) -> Result<(), GenerateError> {
    let rooms = params.dungeon.rooms.clamp(3, 20) as usize;
    let layout = layout::LayoutKind::Branch;
    let graph = build_layout(layout, doc.width, doc.height, rooms, rng);
    let carved = carve_graph(doc, &graph, rng, false);
    if carved.walkable.is_empty() {
        return Err(GenerateError::EmptyMap);
    }
    let floor = pick_floor(catalog, "Dungeon", &["floor", "stone"], "floor_stone");
    fill_floors(doc, &carved, &floor, None, rng);
    apply_perimeter_walls(doc, &carved.walkable);
    place_doors_on_connections(
        doc,
        &graph,
        &carved.walkable,
        rng,
        params.dungeon.secret_doors.min(5) as usize,
    );
    if params.dungeon.torches {
        place_torch_lights(doc, &graph, rng);
    }
    let catalog_ref = catalog;
    for (i, room) in graph.rooms.iter().enumerate() {
        let budget = role_object_budget(room.role, params.density);
        let chests = if room.role == layout::RoomRole::Loot {
            params.dungeon.chests.min(12) as usize
        } else {
            0
        };
        scatter_in_room(
            doc,
            catalog,
            &graph,
            &carved,
            i,
            chests.max(budget / 2),
            &|_| pick_object(catalog_ref, "Dungeon", &["chest", "crate"]),
            &HashSet::new(),
            rng,
        );
    }
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        params.dungeon.pillars.min(16) as usize,
        &|_| pick_object(catalog_ref, "Dungeon", &["pillar", "column"]),
        &HashSet::new(),
        rng,
    );
    ensure_passable(doc, &carved, catalog);
    Ok(())
}

fn generate_house(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
) -> Result<(), GenerateError> {
    let rooms = params.house.rooms.clamp(2, 6) as usize;
    let graph = build_layout(layout::LayoutKind::Bsp, doc.width, doc.height, rooms, rng);
    let carved = carve_graph(doc, &graph, rng, false);
    let floor = pick_floor(catalog, "Dungeon", &["wood", "floor"], "sample_floor_wood");
    fill_floors(doc, &carved, &floor, None, rng);
    apply_perimeter_walls(doc, &carved.walkable);
    place_doors_on_connections(doc, &graph, &carved.walkable, rng, 0);
    let catalog_ref = catalog;
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        params.house.beds.min(4) as usize,
        &|_| pick_object(catalog_ref, "Dungeon", &["bed"]),
        &HashSet::new(),
        rng,
    );
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        params.house.tables.min(4) as usize,
        &|_| pick_object(catalog_ref, "Dungeon", &["table"]),
        &HashSet::new(),
        rng,
    );
    if params.house.garden {
        let yard = open_yard(doc.width, doc.height);
        scatter_outdoor(
            doc,
            catalog,
            &carved,
            6,
            &|_| pick_object(catalog_ref, "Nature/Plants", &["bush", "plant"]),
            &HashSet::new(),
            rng,
        );
        let _ = yard;
    }
    ensure_passable(doc, &carved, catalog);
    Ok(())
}

fn generate_castle(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
) -> Result<(), GenerateError> {
    let graph = build_layout(
        layout::LayoutKind::Cross,
        doc.width,
        doc.height,
        5,
        rng,
    );
    let mut carved = carve_graph(doc, &graph, rng, false);
    if params.castle.courtyard {
        let mw = doc.width as i32;
        let mh = doc.height as i32;
        for y in mh / 3..2 * mh / 3 {
            for x in mw / 3..2 * mw / 3 {
                carved.walkable.insert(GridPoint::new(x, y));
            }
        }
    }
    let floor = pick_floor(catalog, "Castle", &["stone", "floor", "tile"], "floor_stone");
    fill_floors(doc, &carved, &floor, None, rng);
    apply_perimeter_walls(doc, &carved.walkable);
    place_doors_on_connections(doc, &graph, &carved.walkable, rng, 0);
    let catalog_ref = catalog;
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        params.castle.tables.min(6) as usize,
        &|_| pick_object(catalog_ref, "Castle", &["table"]),
        &HashSet::new(),
        rng,
    );
    scatter_outdoor(
        doc,
        catalog,
        &carved,
        params.castle.banners.min(8) as usize,
        &|_| pick_object(catalog_ref, "Castle", &["banner", "flag"]),
        &HashSet::new(),
        rng,
    );
    for t in 0..params.castle.towers.min(4) {
        let corner = match t {
            0 => GridPoint::new(2, 2),
            1 => GridPoint::new(doc.width as i32 - 3, 2),
            2 => GridPoint::new(2, doc.height as i32 - 3),
            _ => GridPoint::new(doc.width as i32 - 3, doc.height as i32 - 3),
        };
        if let Some(id) = pick_object(catalog, "Castle", &["tower", "column", "pillar"]) {
            place_object_at(doc, catalog, &id, corner.x as f32, corner.y as f32, rng);
        }
    }
    ensure_passable(doc, &carved, catalog);
    Ok(())
}

fn generate_arena(
    doc: &mut MapDocument,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
) -> Result<(), GenerateError> {
    let graph = build_layout(
        layout::LayoutKind::ArenaMirror,
        doc.width,
        doc.height,
        1,
        rng,
    );
    let carved = carve_graph(doc, &graph, rng, false);
    let floor = pick_floor(catalog, "Outdoor", &["sand", "stone", "floor"], "floor_stone");
    fill_floors(doc, &carved, &floor, None, rng);
    apply_perimeter_walls(doc, &carved.walkable);
    let pairs = params.arena.cover_pairs.clamp(2, 12) as usize;
    let mw = doc.width as f32;
    let mh = doc.height as f32;
    let cx = mw / 2.0;
    let cy = mh / 2.0;
    for i in 0..pairs {
        let angle = i as f32 / pairs as f32 * std::f32::consts::TAU;
        let rx = cx + angle.cos() * (mw * 0.32);
        let ry = cy + angle.sin() * (mh * 0.32);
        let asset = pick_object(catalog, "Outdoor", &["crate", "barrel", "rock", "bush"])
            .or_else(|| pick_object(catalog, "Nature/Rocks", &["rock"]));
        if let Some(id) = asset {
            place_object_at(doc, catalog, &id, rx, ry, rng);
            place_object_at(doc, catalog, &id, 2.0 * cx - rx, 2.0 * cy - ry, rng);
        }
    }
    if params.arena.pillars {
        for dx in [-1, 1] {
            if let Some(id) = pick_object(catalog, "Dungeon", &["pillar", "column"]) {
                place_object_at(doc, catalog, &id, cx + dx as f32 * 3.0, cy, rng);
            }
        }
    }
    ensure_passable(doc, &carved, catalog);
    Ok(())
}

fn scatter_role_props(
    doc: &mut MapDocument,
    graph: &RoomGraph,
    carved: &CarvedMap,
    params: &GenerateParams,
    catalog: &AssetCatalog,
    rng: &mut Rng,
) {
    let catalog_ref = catalog;
    for (i, room) in graph.rooms.iter().enumerate() {
        let n = role_object_budget(room.role, params.density);
        scatter_in_room(
            doc,
            catalog,
            graph,
            carved,
            i,
            n,
            &|_| pick_object(catalog_ref, "Dungeon", &["barrel", "crate", "table"]),
            &HashSet::new(),
            rng,
        );
    }
    let _ = density_multiplier;
}

/// Deterministic stats for tests.
pub fn generation_stats(doc: &MapDocument) -> (usize, usize, usize, usize) {
    (
        doc.walls.len(),
        doc.doors.len(),
        doc.floor.len(),
        doc.objects.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn catalog() -> AssetCatalog {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace");
        AssetCatalog::with_all(root)
    }

    fn gen_with_preset(preset: GeneratePreset, seed: &str) -> MapDocument {
        let mut params = GenerateParams::default();
        params.preset = preset;
        params.seed = seed.into();
        params.width = 20;
        params.height = 14;
        let mut doc = MapDocument::new("gen", params.width, params.height).unwrap();
        generate_into_document(&mut doc, &params, &catalog()).unwrap();
        doc
    }

    #[test]
    fn seed_stable_random_rooms() {
        let a = gen_with_preset(GeneratePreset::RandomRooms, "seed-a");
        let b = gen_with_preset(GeneratePreset::RandomRooms, "seed-a");
        assert_eq!(generation_stats(&a), generation_stats(&b));
    }

    #[test]
    fn seed_stable_each_preset() {
        for preset in GeneratePreset::ALL {
            let a = gen_with_preset(preset, "stable-42");
            let b = gen_with_preset(preset, "stable-42");
            assert_eq!(
                generation_stats(&a),
                generation_stats(&b),
                "preset {:?}",
                preset
            );
        }
    }

    #[test]
    fn tavern_places_tables() {
        let cat = catalog();
        let doc = gen_with_preset(GeneratePreset::Tavern, "tavern-smoke");
        assert!(
            doc.objects.len() >= 3,
            "tavern objects={}",
            doc.objects.len()
        );
        let has_pilot = cat.get("tavern_table_2x1").is_some();
        for obj in &doc.objects {
            let id = obj.asset_id.to_lowercase();
            assert!(
                !id.contains("cabinet"),
                "tavern must not use cabinet sprite: {}",
                obj.asset_id
            );
            assert!(
                !id.contains("lamp"),
                "tavern must not use lamp sprite: {}",
                obj.asset_id
            );
            assert!(
                !id.contains("scribble"),
                "tavern must not use B&W scribble sprite: {}",
                obj.asset_id
            );
            if has_pilot {
                assert!(
                    !id.contains("sample_table") && !id.contains("kenney_furn"),
                    "tavern pilot should not use legacy table: {}",
                    obj.asset_id
                );
            }
        }
        if has_pilot {
            assert!(
                doc.objects
                    .iter()
                    .any(|o| o.asset_id == "tavern_table_2x1"),
                "expected tavern_table_2x1 among {:?}",
                doc.objects.iter().map(|o| &o.asset_id).collect::<Vec<_>>()
            );
            let floor_ids: HashSet<String> = doc
                .floor
                .iter()
                .filter_map(|(_, c)| c.texture_asset.clone())
                .collect();
            assert!(
                floor_ids.len() >= 2,
                "wang wood should use multiple tiles, got {:?}",
                floor_ids
            );
            assert!(
                floor_ids.iter().all(|id| id.starts_with("wood_")),
                "expected wang wood ids, got {:?}",
                floor_ids
            );
        } else {
            const TABLE_IDS: [&str; 3] = ["sample_table", "kenney_furn_tableround", "obj_table"];
            assert!(
                doc.objects
                    .iter()
                    .any(|o| TABLE_IDS.contains(&o.asset_id.as_str())),
                "expected a table sprite among {:?}",
                doc.objects.iter().map(|o| &o.asset_id).collect::<Vec<_>>()
            );
            let floor = doc
                .floor
                .iter()
                .find_map(|(_, c)| c.texture_asset.as_deref())
                .expect("tavern floor");
            let fl = floor.to_lowercase();
            assert!(
                fl.contains("wood") || fl.contains("plank"),
                "tavern floor should be wood/plank, got {floor}"
            );
        }
    }

    #[test]
    fn cemetery_does_not_panic() {
        let doc = gen_with_preset(GeneratePreset::Cemetery, "cemetery-smoke");
        assert!(doc.objects.len() >= 4, "cemetery objects={}", doc.objects.len());
        for (_gp, cell) in &doc.floor {
            if let Some(tex) = &cell.texture_asset {
                assert!(
                    !tex.contains("field"),
                    "cemetery must not use Field JPG floor: {tex}"
                );
            }
        }
    }

    #[test]
    fn clearing_places_props() {
        let doc = gen_with_preset(GeneratePreset::Clearing, "clearing-smoke");
        assert!(
            doc.objects.len() >= 3,
            "clearing objects={}",
            doc.objects.len()
        );
    }
}
