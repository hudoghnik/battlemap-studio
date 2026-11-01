//! Battlemap Studio core: map model, undo/redo commands, project I/O, export.

pub mod assets;
pub mod commands;
pub mod export_png;
pub mod export_uvtt;
pub mod io;
pub mod map;

pub use assets::{AssetCatalog, AssetKind, PlaceholderAssets};
pub use commands::{cmd_add_wall, cmd_remove_wall, CommandHistory, MapCommand};
pub use export_png::{PngExportOptions, export_png};
pub use export_uvtt::{UvttExportOptions, export_uvtt_json};
pub use io::{load_project, save_project};
pub use map::{
    Door, FloorCell, GridPoint, LightSource, MapDocument, MapObject, ObjectId, WallSegment,
    DEFAULT_PIXELS_PER_GRID, MAX_GRID_DIMENSION,
};
