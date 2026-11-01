//! Battlemap Studio core: map model, undo/redo commands, project I/O, export.

pub mod assets;
pub mod commands;
pub mod export_png;
pub mod export_uvtt;
pub mod generate;
pub mod io;
pub mod map;
pub mod prefab;
pub mod third_party;
pub mod user_assets;

pub use assets::{AssetCatalog, AssetEntry, AssetKind, PlaceholderAssets};
pub use commands::{cmd_add_wall, cmd_remove_wall, CommandHistory, MapCommand};
pub use export_png::{PngExportOptions, export_png};
pub use export_uvtt::{UvttExportOptions, export_uvtt_json};
pub use generate::{
    generate_into_document, GenerateError, GenerateParams, GeneratePreset, LayoutKind, Density,
};
pub use io::{load_project, save_project};
pub use map::{
    Door, FloorCell, GridPoint, LightSource, MapBackground, MapDocument, MapObject, ObjectId,
    WallSegment, DEFAULT_PIXELS_PER_GRID, MAX_GRID_DIMENSION,
};
pub use prefab::apply_empty_room;
pub use user_assets::{ensure_user_dirs, import_user_image, scan_user_assets, user_assets_root};
