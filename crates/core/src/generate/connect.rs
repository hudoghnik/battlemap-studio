//! Carve walkable tiles, walls, and doors between rooms.

use std::collections::{HashSet, VecDeque};

use crate::map::{Door, GridPoint, MapDocument, WallSegment};

use super::layout::{RoomGraph, RoomRect};
use super::rng::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionKind {
    Door,
    Open,
    Secret,
    Trapped,
}

pub struct CarvedMap {
    pub walkable: HashSet<GridPoint>,
    pub room_of: Vec<(usize, GridPoint)>,
}

pub fn carve_graph(
    doc: &MapDocument,
    graph: &RoomGraph,
    rng: &mut Rng,
    perimeter_walls: bool,
) -> CarvedMap {
    let mut walkable = HashSet::new();
    for room in &graph.rooms {
        for y in room.y..room.y + room.h {
            for x in room.x..room.x + room.w {
                walkable.insert(GridPoint::new(x, y));
            }
        }
    }
    for (a, b) in &graph.edges {
        if *a >= graph.rooms.len() || *b >= graph.rooms.len() {
            continue;
        }
        carve_corridor(
            &mut walkable,
            graph.rooms[*a].center(),
            graph.rooms[*b].center(),
            rng,
        );
    }
    if perimeter_walls {
        let w = doc.width as i32;
        let h = doc.height as i32;
        for x in 1..w - 1 {
            for y in 1..h - 1 {
                if walkable.contains(&GridPoint::new(x, y)) {
                    continue;
                }
                let neighbors = [
                    GridPoint::new(x + 1, y),
                    GridPoint::new(x - 1, y),
                    GridPoint::new(x, y + 1),
                    GridPoint::new(x, y - 1),
                ];
                if neighbors.iter().filter(|p| walkable.contains(p)).count() >= 2 {
                    walkable.insert(GridPoint::new(x, y));
                }
            }
        }
    }
    let mut room_of = Vec::new();
    for room in &graph.rooms {
        for y in room.y..room.y + room.h {
            for x in room.x..room.x + room.w {
                room_of.push((room.id, GridPoint::new(x, y)));
            }
        }
    }
    CarvedMap { walkable, room_of }
}

pub fn carve_corridor(
    walkable: &mut HashSet<GridPoint>,
    from: GridPoint,
    to: GridPoint,
    rng: &mut Rng,
) {
    let mut x = from.x;
    let mut y = from.y;
    if rng.gen_bool(0.5) {
        while x != to.x {
            walkable.insert(GridPoint::new(x, y));
            x += (to.x - x).signum();
        }
        while y != to.y {
            walkable.insert(GridPoint::new(x, y));
            y += (to.y - y).signum();
        }
    } else {
        while y != to.y {
            walkable.insert(GridPoint::new(x, y));
            y += (to.y - y).signum();
        }
        while x != to.x {
            walkable.insert(GridPoint::new(x, y));
            x += (to.x - x).signum();
        }
    }
    walkable.insert(GridPoint::new(x, y));
    if rng.gen_bool(0.25) {
        let mut pts: Vec<_> = walkable.iter().copied().collect();
        pts.sort_by_key(|p| (p.x, p.y));
        for p in pts {
            if rng.gen_bool(0.15) {
                walkable.insert(GridPoint::new(p.x + 1, p.y));
            }
        }
    }
}

pub fn apply_perimeter_walls(doc: &mut MapDocument, walkable: &HashSet<GridPoint>) {
    let w = doc.width as i32;
    let h = doc.height as i32;
    for y in 0..h {
        for x in 0..w {
            let cell = GridPoint::new(x, y);
            if !walkable.contains(&cell) {
                continue;
            }
            if !walkable.contains(&GridPoint::new(x, y - 1)) {
                doc.add_wall(WallSegment {
                    a: GridPoint::new(x, y),
                    b: GridPoint::new(x + 1, y),
                });
            }
            if !walkable.contains(&GridPoint::new(x, y + 1)) {
                doc.add_wall(WallSegment {
                    a: GridPoint::new(x, y + 1),
                    b: GridPoint::new(x + 1, y + 1),
                });
            }
            if !walkable.contains(&GridPoint::new(x - 1, y)) {
                doc.add_wall(WallSegment {
                    a: GridPoint::new(x, y),
                    b: GridPoint::new(x, y + 1),
                });
            }
            if !walkable.contains(&GridPoint::new(x + 1, y)) {
                doc.add_wall(WallSegment {
                    a: GridPoint::new(x + 1, y),
                    b: GridPoint::new(x + 1, y + 1),
                });
            }
        }
    }
}

pub fn place_doors_on_connections(
    doc: &mut MapDocument,
    graph: &RoomGraph,
    walkable: &HashSet<GridPoint>,
    rng: &mut Rng,
    secret_count: usize,
) {
    let mut secrets_left = secret_count;
    for (a, b) in &graph.edges {
        if *a >= graph.rooms.len() || *b >= graph.rooms.len() {
            continue;
        }
        let ca = graph.rooms[*a].center();
        let cb = graph.rooms[*b].center();
        if let Some(seg) = find_door_segment_between(walkable, ca, cb) {
            if doc.walls.contains(&seg) {
                let closed = !(secrets_left > 0 && rng.gen_bool(0.4));
                if !closed {
                    secrets_left = secrets_left.saturating_sub(1);
                }
                let _ = doc.upsert_door(Door {
                    segment: seg,
                    closed,
                });
            }
        }
    }
}

fn find_door_segment_between(
    walkable: &HashSet<GridPoint>,
    from: GridPoint,
    to: GridPoint,
) -> Option<WallSegment> {
    let path = astar_walk(walkable, from, to)?;
    for window in path.windows(2) {
        let a = window[0];
        let b = window[1];
        if (a.x - b.x).abs() + (a.y - b.y).abs() != 1 {
            continue;
        }
        if let Some(seg) = wall_between(a, b, walkable) {
            return Some(seg);
        }
    }
    None
}

fn wall_between(a: GridPoint, b: GridPoint, walkable: &HashSet<GridPoint>) -> Option<WallSegment> {
    if !walkable.contains(&a) || !walkable.contains(&b) {
        return None;
    }
    if a.x == b.x {
        let y = a.y.min(b.y);
        let x = a.x;
        let left = GridPoint::new(x - 1, y);
        let right = GridPoint::new(x, y);
        if walkable.contains(&left) && !walkable.contains(&right) {
            return Some(WallSegment {
                a: GridPoint::new(x, y),
                b: GridPoint::new(x, y + 1),
            });
        }
    }
    if a.y == b.y {
        let x = a.x.min(b.x);
        let y = a.y;
        let up = GridPoint::new(x, y - 1);
        let down = GridPoint::new(x, y);
        if walkable.contains(&up) && !walkable.contains(&down) {
            return Some(WallSegment {
                a: GridPoint::new(x, y),
                b: GridPoint::new(x + 1, y),
            });
        }
    }
    None
}

fn astar_walk(
    walkable: &HashSet<GridPoint>,
    start: GridPoint,
    goal: GridPoint,
) -> Option<Vec<GridPoint>> {
    if !walkable.contains(&start) || !walkable.contains(&goal) {
        return None;
    }
    let mut open = VecDeque::from([start]);
    let mut came_from: std::collections::HashMap<GridPoint, GridPoint> =
        std::collections::HashMap::new();
    came_from.insert(start, start);
    while let Some(cur) = open.pop_front() {
        if cur == goal {
            let mut path = vec![goal];
            let mut c = goal;
            while c != start {
                c = came_from[&c];
                path.push(c);
            }
            path.reverse();
            return Some(path);
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = GridPoint::new(cur.x + dx, cur.y + dy);
            if walkable.contains(&n) && !came_from.contains_key(&n) {
                came_from.insert(n, cur);
                open.push_back(n);
            }
        }
    }
    None
}

pub fn fence_yard(doc: &mut MapDocument) {
    let w = doc.width as i32;
    let h = doc.height as i32;
    for x in 0..w {
        doc.add_wall(WallSegment {
            a: GridPoint::new(x, 0),
            b: GridPoint::new(x + 1, 0),
        });
        doc.add_wall(WallSegment {
            a: GridPoint::new(x, h),
            b: GridPoint::new(x + 1, h),
        });
    }
    for y in 0..h {
        doc.add_wall(WallSegment {
            a: GridPoint::new(0, y),
            b: GridPoint::new(0, y + 1),
        });
        doc.add_wall(WallSegment {
            a: GridPoint::new(w, y),
            b: GridPoint::new(w, y + 1),
        });
    }
    let door_x = w / 2;
    let seg = WallSegment {
        a: GridPoint::new(door_x, h),
        b: GridPoint::new(door_x + 1, h),
    };
    let _ = doc.upsert_door(Door {
        segment: seg,
        closed: false,
    });
}

pub fn is_walkable(walkable: &HashSet<GridPoint>, p: GridPoint) -> bool {
    walkable.contains(&p)
}

pub fn room_at<'a>(graph: &'a RoomGraph, p: GridPoint) -> Option<&'a RoomRect> {
    graph.rooms.iter().find(|r| r.contains_cell(p))
}

pub fn central_path_cells(w: i32, h: i32) -> Vec<GridPoint> {
    let mut out = Vec::new();
    let y = h / 2;
    for x in 1..w - 1 {
        out.push(GridPoint::new(x, y));
    }
    out
}
