use crate::map::{
    Door, FloorCell, GridPoint, LightSource, MapBackground, MapDocument, MapObject, ObjectId,
    WallSegment,
};

#[derive(Debug, Clone, PartialEq)]
pub enum MapCommand {
    SetFloor {
        point: GridPoint,
        before: Option<FloorCell>,
        after: FloorCell,
    },
    ClearFloor {
        point: GridPoint,
        before: FloorCell,
    },
    AddWall {
        segment: WallSegment,
    },
    RemoveWall {
        segment: WallSegment,
        removed_doors: Vec<Door>,
    },
    SetDoor {
        door: Door,
        before: Option<Door>,
    },
    RemoveDoor {
        door: Door,
    },
    AddObject {
        object: MapObject,
    },
    UpdateObject {
        id: ObjectId,
        before: MapObject,
        after: MapObject,
    },
    RemoveObject {
        object: MapObject,
    },
    AddLight {
        light: LightSource,
    },
    UpdateLight {
        id: ObjectId,
        before: LightSource,
        after: LightSource,
    },
    RemoveLight {
        light: LightSource,
    },
    SetBackground {
        before: Option<MapBackground>,
        after: Option<MapBackground>,
    },
    /// Full document snapshot (procedural generate, new map size, etc.).
    ReplaceDocument {
        before: MapDocument,
        after: MapDocument,
    },
}

impl MapCommand {
    pub fn apply(&self, doc: &mut MapDocument) {
        match self {
            MapCommand::SetFloor { point, after, .. } => doc.set_floor_cell(*point, after.clone()),
            MapCommand::ClearFloor { point, .. } => doc.remove_floor_cell(*point),
            MapCommand::AddWall { segment } => {
                doc.add_wall(*segment);
            }
            MapCommand::RemoveWall { segment, .. } => {
                doc.remove_wall(segment);
            }
            MapCommand::SetDoor { door, .. } => {
                let _ = doc.upsert_door(door.clone());
            }
            MapCommand::RemoveDoor { door } => {
                doc.remove_door(&door.segment);
            }
            MapCommand::AddObject { object } => doc.objects.push(object.clone()),
            MapCommand::UpdateObject { id, after, .. } => {
                if let Some(obj) = doc.objects.iter_mut().find(|o| o.id == *id) {
                    *obj = after.clone();
                }
            }
            MapCommand::RemoveObject { object } => {
                doc.objects.retain(|o| o.id != object.id);
            }
            MapCommand::AddLight { light } => doc.lights.push(light.clone()),
            MapCommand::UpdateLight { id, after, .. } => {
                if let Some(light) = doc.lights.iter_mut().find(|l| l.id == *id) {
                    *light = after.clone();
                }
            }
            MapCommand::RemoveLight { light } => {
                doc.lights.retain(|l| l.id != light.id);
            }
            MapCommand::SetBackground { after, .. } => {
                doc.background = after.clone();
            }
            MapCommand::ReplaceDocument { after, .. } => {
                *doc = after.clone();
            }
        }
    }

    pub fn undo(&self, doc: &mut MapDocument) {
        match self {
            MapCommand::SetFloor { point, before, .. } => match before {
                Some(cell) => doc.set_floor_cell(*point, cell.clone()),
                None => doc.remove_floor_cell(*point),
            },
            MapCommand::ClearFloor { point, before } => doc.set_floor_cell(*point, before.clone()),
            MapCommand::AddWall { segment } => {
                doc.remove_wall(segment);
            }
            MapCommand::RemoveWall {
                segment,
                removed_doors,
            } => {
                doc.add_wall(*segment);
                for door in removed_doors {
                    let _ = doc.upsert_door(door.clone());
                }
            }
            MapCommand::SetDoor { before, door, .. } => match before {
                Some(prev) => {
                    let _ = doc.upsert_door(prev.clone());
                }
                None => {
                    doc.remove_door(&door.segment);
                }
            },
            MapCommand::RemoveDoor { door } => {
                let _ = doc.upsert_door(door.clone());
            }
            MapCommand::AddObject { object } => {
                doc.objects.retain(|o| o.id != object.id);
            }
            MapCommand::RemoveObject { object } => doc.objects.push(object.clone()),
            MapCommand::UpdateObject { id, before, .. } => {
                if let Some(obj) = doc.objects.iter_mut().find(|o| o.id == *id) {
                    *obj = before.clone();
                }
            }
            MapCommand::AddLight { light } => {
                doc.lights.retain(|l| l.id != light.id);
            }
            MapCommand::RemoveLight { light } => doc.lights.push(light.clone()),
            MapCommand::UpdateLight { id, before, .. } => {
                if let Some(light) = doc.lights.iter_mut().find(|l| l.id == *id) {
                    *light = before.clone();
                }
            }
            MapCommand::SetBackground { before, .. } => {
                doc.background = before.clone();
            }
            MapCommand::ReplaceDocument { before, .. } => {
                *doc = before.clone();
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct CommandHistory {
    undo_stack: Vec<MapCommand>,
    redo_stack: Vec<MapCommand>,
    limit: usize,
}

impl CommandHistory {
    pub fn new(limit: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            limit,
        }
    }

    pub fn execute(&mut self, doc: &mut MapDocument, cmd: MapCommand) {
        cmd.apply(doc);
        self.redo_stack.clear();
        self.undo_stack.push(cmd);
        if self.undo_stack.len() > self.limit {
            self.undo_stack.remove(0);
        }
    }

    pub fn undo(&mut self, doc: &mut MapDocument) -> bool {
        let Some(cmd) = self.undo_stack.pop() else {
            return false;
        };
        cmd.undo(doc);
        self.redo_stack.push(cmd);
        true
    }

    pub fn redo(&mut self, doc: &mut MapDocument) -> bool {
        let Some(cmd) = self.redo_stack.pop() else {
            return false;
        };
        cmd.apply(doc);
        self.undo_stack.push(cmd);
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

pub fn cmd_add_wall(doc: &MapDocument, segment: WallSegment) -> Option<MapCommand> {
    if !doc.segment_on_grid(&segment) {
        return None;
    }
    let segment = segment.normalized();
    if doc.walls.contains(&segment) {
        return None;
    }
    Some(MapCommand::AddWall { segment })
}

pub fn cmd_remove_wall(doc: &MapDocument, segment: WallSegment) -> Option<MapCommand> {
    let segment = segment.normalized();
    if !doc.walls.contains(&segment) {
        return None;
    }
    let removed_doors: Vec<Door> = doc
        .doors
        .iter()
        .filter(|d| d.segment.normalized() == segment)
        .cloned()
        .collect();
    Some(MapCommand::RemoveWall {
        segment,
        removed_doors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::MapDocument;

    #[test]
    fn undo_redo_wall() {
        let mut doc = MapDocument::new("t", 5, 5).unwrap();
        let mut hist = CommandHistory::new(100);
        let seg = WallSegment {
            a: GridPoint::new(0, 0),
            b: GridPoint::new(1, 0),
        };
        hist.execute(&mut doc, MapCommand::AddWall { segment: seg });
        assert_eq!(doc.walls.len(), 1);
        assert!(hist.undo(&mut doc));
        assert!(doc.walls.is_empty());
        assert!(hist.redo(&mut doc));
        assert_eq!(doc.walls.len(), 1);
    }
}
