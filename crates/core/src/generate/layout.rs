//! Room graphs and rectangular zones for procedural layouts.

use super::rng::Rng;
use crate::map::GridPoint;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomRole {
    Entry,
    Combat,
    Loot,
    Boss,
    Junction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutKind {
    Linear,
    Hub,
    Branch,
    Cross,
    ArenaMirror,
    Bsp,
    Cave,
    OutdoorVoronoi,
}

#[derive(Debug, Clone, Copy)]
pub struct RoomRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub role: RoomRole,
    pub id: usize,
}

impl RoomRect {
    pub fn center(&self) -> GridPoint {
        GridPoint::new(self.x + self.w / 2, self.y + self.h / 2)
    }

    pub fn contains_cell(&self, p: GridPoint) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.w && p.y < self.y + self.h
    }
}

#[derive(Debug, Clone)]
pub struct RoomGraph {
    pub rooms: Vec<RoomRect>,
    /// Undirected edges between room indices.
    pub edges: Vec<(usize, usize)>,
}

pub fn build_layout(
    kind: LayoutKind,
    width: u32,
    height: u32,
    target_rooms: usize,
    rng: &mut Rng,
) -> RoomGraph {
    match kind {
        LayoutKind::Bsp => bsp_rooms(width, height, target_rooms, rng),
        LayoutKind::Hub => hub_rooms(width, height, target_rooms, rng),
        LayoutKind::Linear => linear_rooms(width, height, target_rooms, rng),
        LayoutKind::Branch => branch_rooms(width, height, target_rooms, rng),
        LayoutKind::Cross => cross_rooms(width, height, target_rooms, rng),
        LayoutKind::ArenaMirror => arena_rooms(width, height, rng),
        LayoutKind::Cave => bsp_rooms(width, height, target_rooms.max(4), rng),
        LayoutKind::OutdoorVoronoi => voronoi_rooms(width, height, target_rooms.max(3), rng),
    }
}

fn clamp_room(x: i32, y: i32, w: i32, h: i32, map_w: i32, map_h: i32) -> Option<RoomRect> {
    if w < 2 || h < 2 {
        return None;
    }
    let x = x.clamp(1, map_w - w - 1);
    let y = y.clamp(1, map_h - h - 1);
    Some(RoomRect {
        x,
        y,
        w,
        h,
        role: RoomRole::Combat,
        id: 0,
    })
}

fn assign_roles(rooms: &mut [RoomRect], edges: &[(usize, usize)], rng: &mut Rng) {
    if rooms.is_empty() {
        return;
    }
    for r in rooms.iter_mut() {
        r.role = RoomRole::Combat;
    }
    let entry = rng.gen_range_usize(0..=rooms.len() - 1);
    rooms[entry].role = RoomRole::Entry;
    if rooms.len() > 1 {
        let boss = (entry + rooms.len() / 2) % rooms.len();
        rooms[boss].role = RoomRole::Boss;
    }
    if rooms.len() > 2 {
        let loot = (entry + 1) % rooms.len();
        if rooms[loot].role == RoomRole::Combat {
            rooms[loot].role = RoomRole::Loot;
        }
    }
    let mut degree = vec![0usize; rooms.len()];
    for (a, b) in edges {
        degree[*a] += 1;
        degree[*b] += 1;
    }
    for (i, d) in degree.iter().enumerate() {
        if *d >= 3 && rooms[i].role == RoomRole::Combat {
            rooms[i].role = RoomRole::Junction;
        }
    }
}

fn mst_edges(n: usize, rng: &mut Rng, dist: impl Fn(usize, usize) -> i32) -> Vec<(usize, usize)> {
    if n <= 1 {
        return Vec::new();
    }
    let mut in_tree = vec![false; n];
    in_tree[0] = true;
    let mut edges = Vec::new();
    for _ in 1..n {
        let mut best = (0usize, 0usize, i32::MAX);
        for i in 0..n {
            if !in_tree[i] {
                continue;
            }
            for j in 0..n {
                if in_tree[j] {
                    continue;
                }
                let d = dist(i, j);
                if d < best.2 {
                    best = (i, j, d);
                }
            }
        }
        if best.2 != i32::MAX {
            in_tree[best.1] = true;
            edges.push((best.0, best.1));
        }
    }
    if rng.gen_bool(0.35) && n > 2 {
        let a = rng.gen_range_usize(0..=n - 1);
        let b = rng.gen_range_usize(0..=n - 1);
        if a != b {
            edges.push((a.min(b), a.max(b)));
        }
    }
    edges
}

fn bsp_rooms(width: u32, height: u32, target: usize, rng: &mut Rng) -> RoomGraph {
    let mw = width as i32;
    let mh = height as i32;
    let mut regions = vec![(1, 1, mw - 2, mh - 2)];
    while regions.len() < target && regions.len() < 24 {
        let idx = rng.gen_range_usize(0..=regions.len() - 1);
        let (x, y, w, h) = regions[idx];
        if w < 8 || h < 8 {
            break;
        }
        regions.remove(idx);
        if rng.gen_bool(0.5) && w >= 8 {
            let split = rng.gen_range_i32((x + 3)..=(x + w - 4));
            regions.push((x, y, split - x, h));
            regions.push((split, y, x + w - split, h));
        } else if h >= 8 {
            let split = rng.gen_range_i32((y + 3)..=(y + h - 4));
            regions.push((x, y, w, split - y));
            regions.push((x, split, w, y + h - split));
        } else {
            regions.push((x, y, w, h));
            break;
        }
    }
    let mut rooms = Vec::new();
    for (i, (x, y, w, h)) in regions.into_iter().enumerate() {
        let inset = 1;
        if let Some(mut r) = clamp_room(x + inset, y + inset, w - inset * 2, h - inset * 2, mw, mh)
        {
            r.id = i;
            rooms.push(r);
        }
    }
    let edges = mst_edges(rooms.len(), rng, |i, j| {
        let ci = rooms[i].center();
        let cj = rooms[j].center();
        (ci.x - cj.x).abs() + (ci.y - cj.y).abs()
    });
    assign_roles(&mut rooms, &edges, rng);
    RoomGraph { rooms, edges }
}

fn hub_rooms(width: u32, height: u32, target: usize, rng: &mut Rng) -> RoomGraph {
    let mw = width as i32;
    let mh = height as i32;
    let hw = (mw / 3).max(4);
    let hh = (mh / 3).max(4);
    let cx = mw / 2 - hw / 2;
    let cy = mh / 2 - hh / 2;
    let mut rooms = vec![RoomRect {
        x: cx,
        y: cy,
        w: hw,
        h: hh,
        role: RoomRole::Junction,
        id: 0,
    }];
    let satellites = (target.saturating_sub(1)).min(8);
    for i in 0..satellites {
        let angle = i as f32 / satellites as f32 * std::f32::consts::TAU;
        let rx = (mw as f32 / 2.0 + angle.cos() * (mw as f32 * 0.32)) as i32;
        let ry = (mh as f32 / 2.0 + angle.sin() * (mh as f32 * 0.32)) as i32;
        let rw = rng.gen_range_i32(3..=6);
        let rh = rng.gen_range_i32(3..=6);
        if let Some(mut r) = clamp_room(rx - rw / 2, ry - rh / 2, rw, rh, mw, mh) {
            r.id = i + 1;
            rooms.push(r);
        }
    }
    let edges: Vec<(usize, usize)> = (1..rooms.len()).map(|i| (0, i)).collect();
    assign_roles(&mut rooms, &edges, rng);
    RoomGraph { rooms, edges }
}

fn linear_rooms(width: u32, height: u32, target: usize, rng: &mut Rng) -> RoomGraph {
    let mw = width as i32;
    let mh = height as i32;
    let n = target.max(3).min(12);
    let mut rooms = Vec::new();
    let rw = (mw - 4) / n as i32;
    for i in 0..n {
        let rh = rng.gen_range_i32((mh / 3)..=(mh * 2 / 3));
        let x = 2 + i as i32 * rw;
        let y = (mh - rh) / 2;
        if let Some(mut r) = clamp_room(x, y, rw.saturating_sub(1).max(2), rh, mw, mh) {
            r.id = i;
            rooms.push(r);
        }
    }
    let edges: Vec<_> = (0..rooms.len().saturating_sub(1))
        .map(|i| (i, i + 1))
        .collect();
    assign_roles(&mut rooms, &edges, rng);
    RoomGraph { rooms, edges }
}

fn branch_rooms(width: u32, height: u32, target: usize, rng: &mut Rng) -> RoomGraph {
    let mut g = linear_rooms(width, height, target, rng);
    if g.rooms.len() >= 3 {
        let side = rng.gen_range_usize(1..=g.rooms.len() - 2);
        let leaf = g.rooms.len();
        let parent = g.rooms[side];
        let mw = width as i32;
        let mh = height as i32;
        let rw = rng.gen_range_i32(3..=5);
        let rh = rng.gen_range_i32(3..=5);
        let x = if parent.x > mw / 2 {
            parent.x - rw - 2
        } else {
            parent.x + parent.w + 2
        };
        if let Some(r) = clamp_room(x, parent.y, rw, rh, mw, mh) {
            let mut r = r;
            r.id = leaf;
            g.rooms.push(r);
            g.edges.push((side, leaf));
        }
    }
    assign_roles(&mut g.rooms, &g.edges, rng);
    g
}

fn cross_rooms(width: u32, height: u32, target: usize, rng: &mut Rng) -> RoomGraph {
    let mw = width as i32;
    let mh = height as i32;
    let arm = rng.gen_range_i32(3..=5);
    let center = RoomRect {
        x: mw / 2 - arm / 2,
        y: mh / 2 - arm / 2,
        w: arm,
        h: arm,
        role: RoomRole::Junction,
        id: 0,
    };
    let mut rooms = vec![center];
    let dirs = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    for (i, (dx, dy)) in dirs.iter().enumerate() {
        if rooms.len() >= target {
            break;
        }
        let w = rng.gen_range_i32(3..=6);
        let h = rng.gen_range_i32(3..=6);
        let x = center.x + dx * (center.w / 2 + w / 2 + 2);
        let y = center.y + dy * (center.h / 2 + h / 2 + 2);
        if let Some(mut r) = clamp_room(x - w / 2, y - h / 2, w, h, mw, mh) {
            r.id = i + 1;
            rooms.push(r);
        }
    }
    let edges: Vec<_> = (1..rooms.len()).map(|i| (0, i)).collect();
    assign_roles(&mut rooms, &edges, rng);
    RoomGraph { rooms, edges }
}

fn arena_rooms(width: u32, height: u32, rng: &mut Rng) -> RoomGraph {
    let mw = width as i32;
    let mh = height as i32;
    let margin = 2;
    let room = RoomRect {
        x: margin,
        y: margin,
        w: mw - margin * 2,
        h: mh - margin * 2,
        role: RoomRole::Combat,
        id: 0,
    };
    let _ = rng;
    RoomGraph {
        rooms: vec![room],
        edges: vec![],
    }
}

fn voronoi_rooms(width: u32, height: u32, target: usize, rng: &mut Rng) -> RoomGraph {
    let mw = width as i32;
    let mh = height as i32;
    let n = target.min(10).max(3);
    let mut sites = Vec::new();
    for _ in 0..n {
        sites.push(GridPoint::new(
            rng.gen_range_i32(2..=(mw - 3)),
            rng.gen_range_i32(2..=(mh - 3)),
        ));
    }
    let mut rooms = Vec::new();
    for (i, site) in sites.iter().enumerate() {
        let rw = rng.gen_range_i32(4..=8);
        let rh = rng.gen_range_i32(4..=8);
        if let Some(mut r) = clamp_room(site.x - rw / 2, site.y - rh / 2, rw, rh, mw, mh) {
            r.id = i;
            r.role = RoomRole::Combat;
            rooms.push(r);
        }
    }
    let edges = mst_edges(rooms.len(), rng, |i, j| {
        let ci = rooms[i].center();
        let cj = rooms[j].center();
        (ci.x - cj.x).abs() + (ci.y - cj.y).abs()
    });
    assign_roles(&mut rooms, &edges, rng);
    RoomGraph { rooms, edges }
}

/// Single open outdoor rectangle (cemetery / clearing yard).
pub fn open_yard(width: u32, height: u32) -> RoomGraph {
    let mw = width as i32;
    let mh = height as i32;
    RoomGraph {
        rooms: vec![RoomRect {
            x: 1,
            y: 1,
            w: mw - 2,
            h: mh - 2,
            role: RoomRole::Combat,
            id: 0,
        }],
        edges: vec![],
    }
}
