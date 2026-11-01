use crate::map::{Door, FloorCell, GridPoint, MapDocument, WallSegment};

/// Rectangle room: perimeter walls, one door on the south edge, interior floor fill.
pub fn apply_empty_room(doc: &mut MapDocument, floor_texture: &str) {
    doc.walls.clear();
    doc.doors.clear();
    doc.floor.clear();

    let w = doc.width as i32;
    let h = doc.height as i32;
    if w < 3 || h < 3 {
        return;
    }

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
    let door_seg = WallSegment {
        a: GridPoint::new(door_x, h),
        b: GridPoint::new(door_x + 1, h),
    };
    let _ = doc.upsert_door(Door {
        segment: door_seg,
        closed: true,
    });

    let cell = FloorCell {
        texture_asset: Some(floor_texture.to_string()),
        color_rgb: [50, 55, 65],
    };
    for y in 1..h {
        for x in 1..w {
            doc.set_floor_cell(GridPoint::new(x, y), cell.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_room_has_walls_and_door() {
        let mut doc = MapDocument::new("r", 10, 8).unwrap();
        apply_empty_room(&mut doc, "sample_floor_stone");
        assert!(!doc.walls.is_empty());
        assert_eq!(doc.doors.len(), 1);
        assert!(doc.floor.len() > 20);
    }
}
