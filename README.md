# Battlemap Studio

**RU (кратко):** Clean-room десктопный редактор тактических карт для TTRPG: сетка, пол, стены, двери, объекты, свет, undo/redo, свой JSON-проект, экспорт PNG и Universal VTT (`.uvtt`). Не связан с Dungeondraft и не копирует его код или ассеты.

Battlemap Studio is a **clean-room** desktop editor for TTRPG battle maps. It supports a grid-based map, layered drawing tools, undo/redo, versioned JSON projects, and export to PNG plus [Universal VTT](https://arkenforge.com/universal-vtt-files/) (`.uvtt` / `.dd2vtt`-compatible JSON). It is **not** Dungeondraft and does not reuse Dungeondraft code, assets, or UI.

## Why egui + eframe

For the MVP we chose **egui + eframe** over Bevy or a custom wgpu stack:

- Fast to ship: immediate-mode UI, built-in panels, and native file dialogs (`rfd`).
- Enough for an editor MVP: canvas painting, toolbars, and menus without a full game engine.
- Core logic stays in `battlemap-core` with unit tests and no UI dependency.

Bevy would be a better fit later if we add real-time 3D or heavy animation; for a 2D map editor, egui is the pragmatic MVP choice.

## Requirements

- Rust **1.89+** (see `rust-toolchain.toml`)
- Linux or Windows desktop libraries for winit/egui (OpenGL or platform defaults)

## Build and run

```bash
cargo test
cargo run -p battlemap-studio
```

The app loads placeholder PNGs from `assets/placeholders/` at the repository root (generated on first run if missing).

## Quick workflow: room with walls, door, objects, light

1. **Floor** — Select **Floor**, pick a texture in the left panel, click cells to paint.
2. **Walls** — Select **Wall**, click grid **corners** to chain segments along cell edges. Click **Finish wall chain** when done.
3. **Door** — Select **Door**, toggle **Door closed**, click an existing wall segment to add or remove a portal.
4. **Objects** — Select **Object**, choose a sprite, click to place. **Select** tool: click to select, drag to move, **Rotate +15°** or **Delete selection**.
5. **Light** — Select **Light**, adjust radius/intensity, click to place a light source.
6. **Save** — **File → Save…** writes a `.bms.json` project (schema version in file).
7. **Reload** — **File → Open…** and pick the same project.
8. **Export** — **File → Export PNG…** and **File → Export Universal VTT…** (JSON with embedded PNG, walls, portals, lights, grid PPI).

Undo/redo: **Edit** menu or **Ctrl+Z** / **Ctrl+Y** (Shift+Ctrl+Z on some layouts).

## Project layout

| Path | Role |
|------|------|
| `crates/core` | Map model, command stack, JSON I/O, PNG + UVTT export, tests |
| `crates/app` | `battlemap-studio` binary (egui UI) |
| `assets/placeholders/` | CC0-style placeholder PNGs |

## Clean-room statement

This project was implemented from public feature descriptions and the Universal VTT format only. We did **not** decompile, reverse-engineer, or copy Dungeondraft’s code, proprietary formats, art, or UI layout. Placeholder art is simple original/CC0 pixel content in this repository.

## Licenses

- **Code:** MIT (see `LICENSE-MIT`; MIT may be added at your option under the same terms).
- **Placeholder PNGs:** CC0 / public domain dedication — see `assets/placeholders/README.md`.

## Roadmap (out of MVP)

- Smart autotile / scattering
- Procedural dungeon/cave generators
- Multi-level maps and roofs
- Image tracing
- Commercial tag packs
- Rem `BattleMap` converter (walls/doors → Rem JSON)

See [CHANGELOG.md](CHANGELOG.md).
