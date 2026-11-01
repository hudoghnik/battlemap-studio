# Changelog

## 0.4.0 — 2026-11-01

### Added

- CC0 third-party packs under `assets/third-party/` (Kenney ×2, SBS, Ever Rogue) with LICENSES and catalog registration.

## 0.3.0 — 2026-11-01

### Added

- Asset browser with floor/object/map thumbnails (test-pack + user imports).
- Persistent user imports under `user-assets/{objects,floors,backgrounds}/`.
- File → Import (object/floor/background); drag-and-drop image import.
- Map background underlay (test-pack 2048 maps), opacity control, layer toggle.
- Object scale in inspector and exports.
- Insert Empty Room prefab (walls, door, floor fill).
- `cargo test` coverage for prefab, user import, test-pack registration.

## 0.2.0 — 2026-11-01

### Added

- Polished desktop shell: menu bar, toolbar, tool palette, properties inspector, layer list, status bar.
- Dark default theme with optional light theme (View menu).
- Keyboard shortcuts: Ctrl+N/O/S, Ctrl+Shift+S, Ctrl+Z/Y, Ctrl+Q.
- Pan tool and middle-mouse canvas pan; status bar shows zoom, grid size, tool, cursor coords.
- Asset root resolution for release binaries (executable directory + `assets/`).
- Windows/Linux packaging scripts and `packaging/README.md`.

## 0.1.0 — 2026-11-01

### Added

- Workspace `battlemap-studio` with `battlemap-core` and egui desktop app.
- Grid map (up to 100×100), layers: floor, walls, objects, lights, grid overlay.
- Tools: floor brush, wall polylines on grid corners, doors on wall segments, objects with move/rotate/delete, light sources.
- Undo/redo command stack.
- Versioned JSON project format (`.bms.json`, schema version 1).
- Export PNG and Universal VTT 0.2 JSON (`.uvtt`) with embedded map image.
- CC0 placeholder PNGs and runtime user PNG import for objects.
- Unit tests for walls, doors, JSON round-trip, and minimal UVTT structure.
