//! Asset picking and content placement by theme / room role.

use std::cell::RefCell;
use std::collections::HashSet;

use crate::assets::{AssetCatalog, AssetEntry, AssetKind, AssetView, FloorEdges};
use crate::map::{FloorCell, GridPoint, LightSource, MapDocument, MapObject, ObjectId};

use super::connect::{room_at, CarvedMap};
use super::layout::{RoomGraph, RoomRole};
use super::presets::Density;
use super::rng::Rng;

thread_local! {
    static LOG_ONCE: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

fn log_once(key: &str, msg: &str) {
    LOG_ONCE.with(|set| {
        let mut s = set.borrow_mut();
        if s.insert(key.to_string()) {
            eprintln!("[generate] {msg}");
        }
    });
}

pub struct ThemeAssets {
    pub floor: String,
    pub floor_alt: Option<String>,
    pub wall_color: [u8; 3],
}

const FLOOR_FALLBACKS: &[&str] = &["floor_grass", "sample_floor_dirt", "floor_stone"];

pub fn pick_floor(
    catalog: &AssetCatalog,
    group_prefix: &str,
    keywords: &[&str],
    fallback: &str,
) -> String {
    if let Some(id) = pick_asset(catalog, AssetKind::Floor, group_prefix, keywords) {
        if !id.contains("field") {
            return id;
        }
    }
    if keywords
        .iter()
        .any(|k| matches!(*k, "grass" | "field" | "dirt" | "path" | "earth"))
    {
        if keywords.contains(&"dirt") || keywords.contains(&"path") || keywords.contains(&"earth") {
            if catalog.get("sample_floor_dirt").is_some() {
                return "sample_floor_dirt".into();
            }
        } else if catalog.get("floor_grass").is_some() {
            return "floor_grass".into();
        }
    }
    if catalog.get(fallback).is_some() && !fallback.contains("field") {
        return fallback.to_string();
    }
    for id in FLOOR_FALLBACKS {
        if catalog.get(id).is_some() {
            return (*id).to_string();
        }
    }
    fallback.to_string()
}

pub fn pick_object(
    catalog: &AssetCatalog,
    group_prefix: &str,
    keywords: &[&str],
) -> Option<String> {
    pick_asset(catalog, AssetKind::Object, group_prefix, keywords)
        .or_else(|| object_hard_fallback(catalog, keywords))
}

fn pick_asset(
    catalog: &AssetCatalog,
    kind: AssetKind,
    group_prefix: &str,
    keywords: &[&str],
) -> Option<String> {
    let mut scored: Vec<(&str, i32)> = Vec::new();
    for entry in catalog.entries().filter(|e| e.kind == kind) {
        let Some(score) = asset_score(entry, keywords, group_prefix, kind) else {
            continue;
        };
        scored.push((entry.id.as_str(), score));
    }
    if scored.is_empty() {
        if !keywords.is_empty() {
            log_once(
                &format!("missing:{group_prefix}:{keywords:?}"),
                &format!("no asset for group `{group_prefix}` keywords {keywords:?}"),
            );
        }
        return None;
    }
    scored.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    Some(scored[0].0.to_string())
}

/// Lowercase stem after known id prefixes (used for keyword matching quality).
fn entry_stem(entry: &AssetEntry) -> String {
    let id = entry.id.to_lowercase();
    for prefix in [
        "kenney_scribble_",
        "kenney_furn_",
        "sample_",
        "obj_",
        "kenney_sbs_",
        "tavern_",
    ] {
        if let Some(rest) = id.strip_prefix(prefix) {
            return rest.to_string();
        }
    }
    id
}

fn asset_score(
    entry: &AssetEntry,
    keywords: &[&str],
    group_prefix: &str,
    kind: AssetKind,
) -> Option<i32> {
    if kind == AssetKind::Floor && is_field_background_floor(entry) {
        return None;
    }
    if !keywords.is_empty() && !keyword_match(entry, keywords) {
        return None;
    }
    if keywords.is_empty() && !group_prefix.is_empty() && !group_hit(entry, group_prefix) {
        return None;
    }

    let stem = entry_stem(entry);
    let id = entry.id.to_lowercase();
    let name = entry.name.to_lowercase();
    let mut score = 0i32;

    if group_hit(entry, group_prefix) {
        score += 12;
    }

    if id.starts_with("sample_") {
        score += 14;
    } else if id.starts_with("tavern_") {
        score += 22;
    } else if id.starts_with("obj_") {
        score += 6;
    } else if id.starts_with("kenney_scribble_") || id.contains("scribble") {
        score -= 14;
    } else if id.starts_with("kenney_furn_") {
        score -= 2;
    }

    if entry.view == AssetView::TopDown {
        score += 18;
    } else if entry.view == AssetView::ThreeQuarter {
        score -= 8;
    }

    if entry.pack_id.as_deref() == Some("tavern-pilot") {
        score += 16;
    }

    if id.contains("tableround") || stem.contains("tableround") {
        score -= 5;
    }

    if is_tilesheet(entry) {
        score -= 10;
    }

    if stem.contains("lamp") || name.contains("lamp") {
        score -= 35;
    }
    if stem.contains("cabinet") && stem.contains("drawer") {
        score -= 40;
    }

    for kw in keywords {
        let kw = kw.to_lowercase();
        if kw.is_empty() {
            continue;
        }
        if stem == kw {
            score += 32;
        } else if stem.starts_with(&kw) && stem.len() <= kw.len() + 10 {
            score += 20;
        } else if stem.contains(&kw) || id.contains(&kw) || name.contains(&kw) {
            score += 6;
            if kw == "table" && (stem.contains("cabinet") || stem.contains("drawer")) {
                score -= 45;
            }
        }
    }

    let wants_wood = keywords.iter().any(|k| matches!(*k, "wood" | "plank"));
    if kind == AssetKind::Floor && wants_wood {
        if id.contains("wood") || id.contains("plank") || name.contains("wood") || name.contains("plank") {
            score += 28;
        }
        if id.contains("grass") || stem.contains("grass") || name.contains("grass") {
            score -= 35;
        }
        if stem.contains("floorfull")
            || stem.contains("floorcorner")
            || id.contains("floorfull")
            || id.contains("floorcorner")
        {
            score -= 30;
        }
    }

    Some(score)
}

fn is_field_background_floor(entry: &AssetEntry) -> bool {
    entry.id.contains("field") || entry.name.starts_with("Field:")
}

fn is_tilesheet(entry: &AssetEntry) -> bool {
    let hay = format!("{} {}", entry.id.to_lowercase(), entry.name.to_lowercase());
    hay.contains("sheet") || hay.contains("tileset") || hay.contains("tiles/")
}

fn group_hit(entry: &AssetEntry, group_prefix: &str) -> bool {
    if group_prefix.is_empty() {
        return true;
    }
    if entry.name.starts_with(group_prefix)
        || entry.name.starts_with(&format!("{group_prefix}:"))
    {
        return true;
    }
    let name = entry.name.to_lowercase();
    let id = entry.id.to_lowercase();
    match group_prefix {
        "Dungeon" => {
            id.starts_with("kenney")
                || id.starts_with("sample_")
                || id.starts_with("obj_")
                || id.contains("dcss")
                || name.starts_with("dungeon")
        }
        "Cemetery" => {
            name.starts_with("cemetery")
                || name.contains("grave")
                || name.contains("tomb")
                || id.contains("grave")
                || id.contains("tomb")
        }
        "Nature/Trees" => {
            name.starts_with("nature/trees") || name.contains("tree") || id.contains("tree")
        }
        "Nature/Plants" => {
            name.starts_with("nature/plants")
                || name.contains("bush")
                || name.contains("plant")
                || name.contains("fern")
        }
        "Nature/Rocks" => {
            name.starts_with("nature/rocks")
                || name.contains("rock")
                || name.contains("boulder")
                || name.contains("stone")
        }
        "Castle" => name.starts_with("castle"),
        "Field" => id == "floor_grass" || (name.contains("grass") && entry.kind == AssetKind::Floor),
        "Outdoor" => name.starts_with("outdoor"),
        "Kenney" => entry.name.starts_with("Kenney:") || id.starts_with("kenney"),
        "Tavern" => {
            id.starts_with("tavern_")
                || entry.pack_id.as_deref() == Some("tavern-pilot")
                || entry.tags.iter().any(|t| t == "tavern")
        }
        _ => id.contains(&group_prefix.to_lowercase()) || name.contains(&group_prefix.to_lowercase()),
    }
}

fn object_hard_fallback(catalog: &AssetCatalog, keywords: &[&str]) -> Option<String> {
    let keys: Vec<String> = keywords.iter().map(|k| k.to_lowercase()).collect();
    let want = |needle: &str| keys.iter().any(|k| k.contains(needle));

    let try_ids = |ids: &[&str]| -> Option<String> {
        ids.iter()
            .find(|id| catalog.get(**id).is_some())
            .map(|s| (*s).to_string())
    };

    if want("table") {
        return try_ids(&[
            "tavern_table_2x1",
            "sample_table",
            "kenney_furn_tableround",
            "obj_table",
        ]);
    }
    if want("chair") || want("stool") {
        return try_ids(&["tavern_chair_1x1", "obj_chair"]);
    }
    if want("barrel") {
        return try_ids(&["tavern_barrel_1x1", "sample_barrel", "obj_barrel"]);
    }
    if want("fire") || want("fireplace") || want("campfire") || want("hearth") {
        return try_ids(&["tavern_hearth_2x2", "sample_campfire"]);
    }
    if want("bush") || want("plant") || want("fern") {
        return try_ids(&["sample_bush"]);
    }
    if want("rock") || want("boulder") || want("stone") {
        return try_ids(&["sample_rock"]);
    }
    if want("grave") || want("tomb") || want("mausoleum") || want("cross") {
        return try_ids(&["sample_rock"]);
    }
    if want("chest") || want("crate") {
        return try_ids(&["sample_chest", "obj_crate"]);
    }
    if want("bed") {
        return try_ids(&["sample_bed"]);
    }
    if want("pillar") || want("column") {
        return try_ids(&["sample_column"]);
    }
    if want("counter") || want("bar") {
        return try_ids(&["tavern_table_2x1", "sample_table", "obj_table"]);
    }
    None
}

fn keyword_match(entry: &AssetEntry, keywords: &[&str]) -> bool {
    if keywords.is_empty() {
        return true;
    }
    let hay = format!("{} {}", entry.id.to_lowercase(), entry.name.to_lowercase());
    keywords.iter().any(|k| hay.contains(&k.to_lowercase()))
}

pub fn fill_floors(
    doc: &mut MapDocument,
    carved: &CarvedMap,
    floor_id: &str,
    alt: Option<&str>,
    rng: &mut Rng,
) {
    let cell = FloorCell {
        texture_asset: Some(floor_id.to_string()),
        color_rgb: [50, 55, 65],
    };
    let alt_cell = alt.map(|id| FloorCell {
        texture_asset: Some(id.to_string()),
        color_rgb: [45, 50, 58],
    });
    for p in &carved.walkable {
        if let Some(alt_c) = &alt_cell {
            if rng.gen_bool(0.08) {
                doc.set_floor_cell(*p, alt_c.clone());
                continue;
            }
        }
        doc.set_floor_cell(*p, cell.clone());
    }
}

/// Paint walkable cells using Wang edge matching for `material` (e.g. `"wood"`).
pub fn fill_floors_wang(
    doc: &mut MapDocument,
    carved: &CarvedMap,
    catalog: &AssetCatalog,
    material: &str,
    rng: &mut Rng,
) -> bool {
    let pool: Vec<&AssetEntry> = catalog.wang_floors_for_material(material);
    if pool.is_empty() {
        return false;
    }
    let mut cells: Vec<_> = carved.walkable.iter().copied().collect();
    cells.sort_by_key(|p| (p.y, p.x));
    for p in cells {
        let candidates = wang_floor_candidates(catalog, &pool, doc, p);
        let pick = if candidates.is_empty() {
            rng.pick(&pool).expect("non-empty pool").id.clone()
        } else {
            rng.pick(&candidates)
                .expect("non-empty candidates")
                .id
                .clone()
        };
        doc.set_floor_cell(
            p,
            FloorCell {
                texture_asset: Some(pick),
                color_rgb: [50, 55, 65],
            },
        );
    }
    true
}

pub fn wang_floor_candidates<'a>(
    catalog: &AssetCatalog,
    pool: &'a [&'a AssetEntry],
    doc: &MapDocument,
    p: GridPoint,
) -> Vec<&'a AssetEntry> {
    let mut required: [Option<String>; 4] = [None, None, None, None];
    let neighbors = [
        (GridPoint::new(p.x, p.y - 1), 0usize, 's'),
        (GridPoint::new(p.x + 1, p.y), 1, 'w'),
        (GridPoint::new(p.x, p.y + 1), 2, 'n'),
        (GridPoint::new(p.x - 1, p.y), 3, 'e'),
    ];
    for (np, idx, opposite) in neighbors {
        let Some(cell) = doc.floor_cell(np) else {
            continue;
        };
        let Some(tex_id) = cell.texture_asset.as_deref() else {
            continue;
        };
        let Some(entry) = catalog.get(tex_id) else {
            continue;
        };
        let Some(edges) = &entry.edges else {
            continue;
        };
        required[idx] = Some(edge_code(edges, opposite));
    }

    pool.iter()
        .copied()
        .filter(|tile| {
            let Some(edges) = &tile.edges else {
                return false;
            };
            wang_tile_matches(edges, &required)
        })
        .collect()
}

fn edge_code(edges: &FloorEdges, side: char) -> String {
    match side {
        'n' => edges.n.clone(),
        'e' => edges.e.clone(),
        's' => edges.s.clone(),
        'w' => edges.w.clone(),
        _ => String::new(),
    }
}

fn wang_tile_matches(tile: &FloorEdges, required: &[Option<String>; 4]) -> bool {
    let ours = [&tile.n, &tile.e, &tile.s, &tile.w];
    for (mine, need) in ours.iter().zip(required.iter()) {
        if let Some(code) = need {
            if *mine != code {
                return false;
            }
        }
    }
    true
}

pub fn occupied_cells_at_origin(ox: i32, oy: i32, w: u32, h: u32) -> Vec<GridPoint> {
    let mut out = Vec::with_capacity((w * h) as usize);
    for dy in 0..h as i32 {
        for dx in 0..w as i32 {
            out.push(GridPoint::new(ox + dx, oy + dy));
        }
    }
    out
}

pub fn occupied_cells_for_object(
    catalog: &AssetCatalog,
    obj: &MapObject,
) -> Vec<GridPoint> {
    let (w, h) = catalog
        .get(&obj.asset_id)
        .map(|e| e.footprint_wh())
        .unwrap_or((1, 1));
    let ox = (obj.x - w as f32 / 2.0).floor() as i32;
    let oy = (obj.y - h as f32 / 2.0).floor() as i32;
    occupied_cells_at_origin(ox, oy, w, h)
}

pub fn can_place_footprint_at(
    doc: &MapDocument,
    carved: &CarvedMap,
    reserved: &HashSet<GridPoint>,
    blocked: &HashSet<GridPoint>,
    ox: i32,
    oy: i32,
    w: u32,
    h: u32,
) -> bool {
    for p in occupied_cells_at_origin(ox, oy, w, h) {
        if !doc.cell_in_bounds(p) || !carved.walkable.contains(&p) {
            return false;
        }
        if reserved.contains(&p) || blocked.contains(&p) {
            return false;
        }
    }
    true
}

pub fn prefer_asset(
    catalog: &AssetCatalog,
    preferred_id: &str,
    group_prefix: &str,
    keywords: &[&str],
) -> Option<String> {
    if catalog.get(preferred_id).is_some() {
        return Some(preferred_id.to_string());
    }
    pick_object(catalog, group_prefix, keywords)
}

pub fn fill_outdoor_floor(doc: &mut MapDocument, floor_id: &str) {
    let cell = FloorCell {
        texture_asset: Some(floor_id.to_string()),
        color_rgb: [55, 70, 45],
    };
    let w = doc.width as i32;
    let h = doc.height as i32;
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            doc.set_floor_cell(GridPoint::new(x, y), cell.clone());
        }
    }
}

pub fn paint_path(doc: &mut MapDocument, cells: &[GridPoint], path_floor: &str) {
    let cell = FloorCell {
        texture_asset: Some(path_floor.to_string()),
        color_rgb: [70, 60, 45],
    };
    for p in cells {
        doc.set_floor_cell(*p, cell.clone());
    }
}

pub fn density_multiplier(d: Density) -> f32 {
    match d {
        Density::Sparse => 0.55,
        Density::Normal => 1.0,
        Density::Cluttered => 1.45,
    }
}

pub fn role_object_budget(role: RoomRole, density: Density) -> usize {
    let base = match role {
        RoomRole::Entry => 2,
        RoomRole::Combat => 5,
        RoomRole::Loot => 8,
        RoomRole::Boss => 6,
        RoomRole::Junction => 1,
    };
    ((base as f32) * density_multiplier(density)).round() as usize
}

pub fn place_object_at(
    doc: &mut MapDocument,
    catalog: &AssetCatalog,
    asset_id: &str,
    x: f32,
    y: f32,
    rng: &mut Rng,
) {
    let blocks = catalog
        .get(asset_id)
        .and_then(|e| e.blocks_light)
        .unwrap_or(false);
    doc.objects.push(MapObject {
        id: ObjectId::new_v4(),
        asset_id: asset_id.to_string(),
        x,
        y,
        rotation: rng.gen_range_i32(0..=3) as f32 * std::f32::consts::FRAC_PI_2,
        scale: 1.0,
        blocks_light: blocks,
    });
}

pub fn place_object_at_origin(
    doc: &mut MapDocument,
    catalog: &AssetCatalog,
    asset_id: &str,
    ox: i32,
    oy: i32,
    rng: &mut Rng,
) {
    let (w, h) = catalog
        .get(asset_id)
        .map(|e| e.footprint_wh())
        .unwrap_or((1, 1));
    let cx = ox as f32 + w as f32 / 2.0;
    let cy = oy as f32 + h as f32 / 2.0;
    place_object_at(doc, catalog, asset_id, cx, cy, rng);
}

pub fn scatter_in_room(
    doc: &mut MapDocument,
    catalog: &AssetCatalog,
    graph: &RoomGraph,
    carved: &CarvedMap,
    room_idx: usize,
    count: usize,
    asset_pick: &dyn Fn(&mut Rng) -> Option<String>,
    reserved: &HashSet<GridPoint>,
    rng: &mut Rng,
) {
    if room_idx >= graph.rooms.len() {
        return;
    }
    let room = &graph.rooms[room_idx];
    let mut candidates = Vec::new();
    for y in room.y..room.y + room.h {
        for x in room.x..room.x + room.w {
            let p = GridPoint::new(x, y);
            if carved.walkable.contains(&p) && !reserved.contains(&p) {
                candidates.push(p);
            }
        }
    }
    rng.shuffle(&mut candidates);
    let mut blocked = HashSet::new();
    let mut placed = 0usize;
    for p in candidates {
        if placed >= count {
            break;
        }
        let Some(id) = asset_pick(rng) else {
            continue;
        };
        let (w, h) = catalog
            .get(&id)
            .map(|e| e.footprint_wh())
            .unwrap_or((1, 1));
        if !can_place_footprint_at(doc, carved, reserved, &blocked, p.x, p.y, w, h) {
            continue;
        }
        place_object_at_origin(doc, catalog, &id, p.x, p.y, rng);
        blocked.extend(occupied_cells_at_origin(p.x, p.y, w, h));
        placed += 1;
    }
}

pub fn scatter_outdoor(
    doc: &mut MapDocument,
    catalog: &AssetCatalog,
    carved: &CarvedMap,
    count: usize,
    asset_pick: &dyn Fn(&mut Rng) -> Option<String>,
    reserved: &HashSet<GridPoint>,
    rng: &mut Rng,
) {
    let mut candidates: Vec<_> = carved
        .walkable
        .iter()
        .copied()
        .filter(|p| !reserved.contains(p))
        .collect();
    rng.shuffle(&mut candidates);
    let mut blocked = HashSet::new();
    let mut placed = 0usize;
    for p in candidates {
        if placed >= count {
            break;
        }
        let Some(id) = asset_pick(rng) else {
            continue;
        };
        let (w, h) = catalog
            .get(&id)
            .map(|e| e.footprint_wh())
            .unwrap_or((1, 1));
        let ox = p.x - (w as i32 - 1) / 2;
        let oy = p.y - (h as i32 - 1) / 2;
        if !can_place_footprint_at(doc, carved, reserved, &blocked, ox, oy, w, h) {
            continue;
        }
        place_object_at_origin(doc, catalog, &id, ox, oy, rng);
        blocked.extend(occupied_cells_at_origin(ox, oy, w, h));
        placed += 1;
    }
}

pub fn reserve_corridor_center(walkable: &HashSet<GridPoint>, graph: &RoomGraph) -> HashSet<GridPoint> {
    let mut reserved = HashSet::new();
    for (a, b) in &graph.edges {
        if *a >= graph.rooms.len() || *b >= graph.rooms.len() {
            continue;
        }
        let from = graph.rooms[*a].center();
        let to = graph.rooms[*b].center();
        let mut x = from.x;
        let mut y = from.y;
        while x != to.x {
            reserved.insert(GridPoint::new(x, y));
            x += (to.x - x).signum();
        }
        while y != to.y {
            reserved.insert(GridPoint::new(x, y));
            y += (to.y - y).signum();
        }
        reserved.insert(GridPoint::new(x, y));
    }
    let _ = walkable;
    reserved
}

/// Drop props whose footprint leaves the carved walkable area.
pub fn ensure_passable(doc: &mut MapDocument, carved: &CarvedMap, catalog: &AssetCatalog) {
    doc.objects.retain(|obj| {
        occupied_cells_for_object(catalog, obj)
            .iter()
            .all(|p| carved.walkable.contains(p))
    });
}

pub fn place_torch_lights(doc: &mut MapDocument, graph: &RoomGraph, rng: &mut Rng) {
    for room in &graph.rooms {
        if rng.gen_bool(0.55) {
            let c = room.center();
            doc.lights.push(LightSource {
                id: ObjectId::new_v4(),
                x: c.x as f32 + 0.5,
                y: c.y as f32 + 0.5,
                radius: 3.5,
                color_rgb: [255, 200, 120],
                intensity: 0.9,
            });
        }
    }
}

pub fn role_for_cell(graph: &RoomGraph, p: GridPoint) -> RoomRole {
    room_at(graph, p).map(|r| r.role).unwrap_or(RoomRole::Combat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_match_finds_table() {
        let e = AssetEntry::basic(
            "kenney_scribble_table".into(),
            "Dungeon: table".into(),
            AssetKind::Object,
            std::path::PathBuf::from("."),
        );
        assert!(keyword_match(&e, &["table"]));
    }

    #[test]
    fn ensure_passable_keeps_objects_on_walkable() {
        let mut doc = MapDocument::new("t", 10, 10).unwrap();
        let carved = CarvedMap {
            walkable: HashSet::from([GridPoint::new(3, 3), GridPoint::new(4, 4)]),
            room_of: vec![],
        };
        let cat = AssetCatalog::new();
        place_object_at(&mut doc, &cat, "obj_table", 3.5, 3.5, &mut Rng::from_u64(1));
        place_object_at(&mut doc, &cat, "obj_chair", 9.5, 9.5, &mut Rng::from_u64(2));
        ensure_passable(&mut doc, &carved, &cat);
        assert_eq!(doc.objects.len(), 1);
        assert_eq!(doc.objects[0].asset_id, "obj_table");
    }

    #[test]
    fn wang_tile_matches_neighbor_south_edge() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace");
        let cat = AssetCatalog::with_placeholders(root);
        if cat.get("wood_A_B_A_B").is_none() {
            return;
        }
        let mut doc = MapDocument::new("w", 4, 4).unwrap();
        doc.set_floor_cell(
            GridPoint::new(1, 0),
            FloorCell {
                texture_asset: Some("wood_A_B_A_B".into()),
                color_rgb: [0, 0, 0],
            },
        );
        let pool = cat.wang_floors_for_material("wood");
        let candidates = wang_floor_candidates(&cat, &pool, &doc, GridPoint::new(1, 1));
        assert!(
            candidates.iter().all(|t| t.edges.as_ref().unwrap().n == "A"),
            "south neighbor S=A requires tile N=A"
        );
        assert!(!candidates.is_empty());
    }

    #[test]
    fn asset_score_prefers_sample_table_over_scribble() {
        let scribble = AssetEntry::basic(
            "kenney_scribble_table".into(),
            "Dungeon: table".into(),
            AssetKind::Object,
            std::path::PathBuf::from("."),
        );
        let sample = AssetEntry::basic(
            "sample_table".into(),
            "Sample: table".into(),
            AssetKind::Object,
            std::path::PathBuf::from("."),
        );
        let cabinet = AssetEntry::basic(
            "kenney_furn_cabinetbeddrawertable".into(),
            "Kenney: cabinetBedDrawerTable".into(),
            AssetKind::Object,
            std::path::PathBuf::from("."),
        );
        let s_sample = asset_score(&sample, &["table"], "Kenney", AssetKind::Object).unwrap();
        let s_scr = asset_score(&scribble, &["table"], "Kenney", AssetKind::Object).unwrap();
        let s_cab = asset_score(&cabinet, &["table"], "Kenney", AssetKind::Object).unwrap();
        assert!(s_sample > s_scr, "sample={s_sample} scribble={s_scr}");
        assert!(s_sample > s_cab, "sample={s_sample} cabinet={s_cab}");
    }
}
