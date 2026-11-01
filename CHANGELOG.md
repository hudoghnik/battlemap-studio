# Changelog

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
