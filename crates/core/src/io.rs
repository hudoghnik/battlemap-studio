use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

use crate::map::{MapDocument, MapError, PROJECT_SCHEMA_VERSION};

#[derive(Debug, thiserror::Error)]
pub enum IoError {
    #[error(transparent)]
    Map(#[from] MapError),
    #[error("IO error: {0}")]
    Std(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn save_project(doc: &MapDocument, path: impl AsRef<Path>) -> Result<(), IoError> {
    let file = File::create(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, doc)?;
    Ok(())
}

pub fn load_project(path: impl AsRef<Path>) -> Result<MapDocument, IoError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let doc: MapDocument = serde_json::from_reader(reader)?;
    if doc.schema_version != PROJECT_SCHEMA_VERSION {
        return Err(IoError::Map(MapError::UnsupportedSchema));
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{GridPoint, WallSegment};

    #[test]
    fn round_trip_json() {
        let mut doc = MapDocument::new("roundtrip", 8, 6).unwrap();
        doc.add_wall(WallSegment {
            a: GridPoint::new(1, 1),
            b: GridPoint::new(2, 1),
        });
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.bms.json");
        save_project(&doc, &path).unwrap();
        let loaded = load_project(&path).unwrap();
        assert_eq!(loaded.name, "roundtrip");
        assert_eq!(loaded.width, 8);
        assert_eq!(loaded.walls.len(), 1);
    }
}
