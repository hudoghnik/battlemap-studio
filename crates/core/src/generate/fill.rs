//! Asset picking and content placement by theme / room role.

use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};

use crate::assets::{AssetCatalog, AssetKind};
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

pub fn pick_floor(catalog: &AssetCatalog, group_prefix: &str, keywords: &[&str], fallback: &str) -> String {
    pick_asset(catalog, AssetKind::Floor, group_prefix, keywords)
        .or_else(|| catalog.get(fallback).map(|e| e.id.clone()))
        .unwrap_or_else(|| fallback.to_string())
}

pub fn pick_object(
    catalog: &AssetCatalog,
    group_prefix: &str,
    keywords: &[&str],
) -> Option<String> {
    pick_asset(catalog, AssetKind::Object, group_prefix, keywords)
}

fn pick_asset(
    catalog: &AssetCatalog,
    kind: AssetKind,
    group_prefix: &str,
    keywords: &[&str],
) -> Option<String> {
    let mut matches: Vec<&str> = catalog
        .entries()
        .filter(|e| e.kind == kind)
        .filter(|e| {
            group_prefix.is_empty() || e.name.starts_with(group_prefix) || e.id.contains(group_prefix)
        })
        .filter(|e| keyword_match(e, keywords))
        .map(|e| e.id.as_str())
        .collect();
    if matches.is_empty() && !group_prefix.is_empty() {
        matches = catalog
            .entries()
            .filter(|e| e.kind == kind)
            .filter(|e| e.name.starts_with(group_prefix))
            .map(|e| e.id.as_str())
            .collect();
    }
    if matches.is_empty() {
        if !keywords.is_empty() {
            log_once(
                &format!("missing:{group_prefix}:{:?}", keywords),
                &format!("no asset for group `{group_prefix}` keywords {keywords:?}"),
            );
        }
        None
    } else {
        matches.sort_unstable();
        Some(matches[0].to_string())
    }
}

fn keyword_match(entry: &crate::assets::AssetEntry, keywords: &[&str]) -> bool {
    if keywords.is_empty() {
        return true;
    }
    let hay = format!("{} {}", entry.id.to_lowercase(), entry.name.to_lowercase());
    keywords.iter().any(|k| hay.contains(&k.to_lowercase()))
}

pub fn fill_floors(doc: &mut MapDocument, carved: &CarvedMap, floor_id: &str, alt: Option<&str>, rng: &mut Rng) {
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
    asset_id: &str,
    x: f32,
    y: f32,
    rng: &mut Rng,
) {
    doc.objects.push(MapObject {
        id: ObjectId::new_v4(),
        asset_id: asset_id.to_string(),
        x,
        y,
        rotation: rng.gen_range_i32(0..=3) as f32 * std::f32::consts::FRAC_PI_2,
        scale: 1.0,
        blocks_light: false,
    });
}

pub fn scatter_in_room(
    doc: &mut MapDocument,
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
    for p in candidates.into_iter().take(count) {
        if let Some(id) = asset_pick(rng) {
            place_object_at(doc, &id, p.x as f32 + 0.5, p.y as f32 + 0.5, rng);
        }
    }
}

pub fn scatter_outdoor(
    doc: &mut MapDocument,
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
    for p in candidates.into_iter().take(count) {
        if let Some(id) = asset_pick(rng) {
            place_object_at(doc, &id, p.x as f32 + 0.5, p.y as f32 + 0.5, rng);
        }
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

pub fn ensure_passable(doc: &mut MapDocument, carved: &CarvedMap) {
    let w = doc.width as i32;
    let h = doc.height as i32;
    let mut blocked: HashSet<GridPoint> = HashSet::new();
    for obj in &doc.objects {
        blocked.insert(GridPoint::new(obj.x.floor() as i32, obj.y.floor() as i32));
    }
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let start = GridPoint::new(x, y);
            if !carved.walkable.contains(&start) {
                continue;
            }
            if !can_reach_all(carved, &blocked, start) {
                doc.objects.retain(|o| {
                    GridPoint::new(o.x.floor() as i32, o.y.floor() as i32) != start
                });
                blocked.remove(&start);
            }
        }
    }
}

fn can_reach_all(carved: &CarvedMap, blocked: &HashSet<GridPoint>, start: GridPoint) -> bool {
    let mut seen = HashSet::new();
    let mut q = VecDeque::from([start]);
    seen.insert(start);
    let mut reachable = 0usize;
    while let Some(p) = q.pop_front() {
        if blocked.contains(&p) {
            continue;
        }
        reachable += 1;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = GridPoint::new(p.x + dx, p.y + dy);
            if carved.walkable.contains(&n) && seen.insert(n) {
                q.push_back(n);
            }
        }
    }
    let total_walkable = carved
        .walkable
        .iter()
        .filter(|p| !blocked.contains(p))
        .count();
    reachable >= total_walkable.saturating_sub(2)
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
        let e = crate::assets::AssetEntry {
            id: "kenney_scribble_table".into(),
            name: "Dungeon: table".into(),
            kind: AssetKind::Object,
            path: std::path::PathBuf::from("."),
        };
        assert!(keyword_match(&e, &["table"]));
    }
}
