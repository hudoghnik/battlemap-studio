# Battlemap Studio

**RU (кратко):** Clean-room десктопный редактор тактических карт для TTRPG: сетка, пол, стены, двери, объекты, свет, undo/redo, свой JSON-проект, экспорт PNG и Universal VTT (`.uvtt`). Не связан с Dungeondraft и не копирует его код или ассеты.

Battlemap Studio is a **clean-room** desktop editor for TTRPG battle maps. It supports a grid-based map, layered drawing tools, undo/redo, versioned JSON projects, and export to PNG plus [Universal VTT](https://arkenforge.com/universal-vtt-files/) (`.uvtt` / `.dd2vtt`-compatible JSON). It is **not** Dungeondraft and does not reuse Dungeondraft code, assets, or UI layout.

## Why egui + eframe

For the MVP we chose **egui + eframe** over Bevy or a custom wgpu stack:

- Fast to ship: immediate-mode UI, built-in panels, and native file dialogs (`rfd`).
- Enough for an editor MVP: canvas painting, toolbars, and menus without a full game engine.
- Core logic stays in `battlemap-core` with unit tests and no UI dependency.

## Install Rust (1.89+)

1. Install [rustup](https://rustup.rs/) (Windows, Linux, or macOS).
2. In this repository, rustup picks **1.89.0** from `rust-toolchain.toml`:

```bash
rustup show
```

3. On **Windows**, the MSVC toolchain is typical (`rustup default stable-msvc`). Linux may need OpenGL/Wayland dev packages for winit/egui (distro-specific).

## Run (development)

```bash
cargo test
cargo run -p battlemap-studio
```

Placeholder PNGs load from `assets/placeholders/` at the repo root (regenerated on first run if missing).

## Test art pack (`assets/test-pack/`)

SYNTX-generated **smoke-test** art lives beside the CC0 placeholders (not a replacement). Layout:

| Folder | Contents |
|--------|----------|
| `maps/` | Four 2048×2048 reference battlemaps (crypt, tavern, forest, ruins) — compare exports or trace by eye; not imported as a full map layer yet |
| `tiles/` | Floor JPGs (`floor-stone`, `floor-wood`, `floor-dirt`), door/wall PNG/JPG references |
| `objects/` | JPG masters; `objects/transparent/` PNGs with alpha for the editor |
| `prompts/` | Generation prompts used for the pack |
| `README.md` | Pack notes and known limits |

**In the app (after `cargo run -p battlemap-studio`):**

1. **Floor** — Properties → floor texture → pick **Sample: stone/wood/dirt floor** (registered from `tiles/`).
2. **Object** — Properties → object sprite → **Sample: chest**, barrel, table, etc. (transparent PNGs).
3. **Wall / Door / Light** — draw with vector tools as usual; use `tiles/door*.png` and `wall-segment.png` as visual references, or **Import user PNG…** for custom sprites.
4. **Export** — Save a `.bms.json`, then **Export PNG** / **Export UVTT** to verify the sample textures appear in output.

To use a file not in the catalog (e.g. a `maps/*.jpg` backdrop), import via **Import user PNG…** (PNG only) or extend the project later; JPG maps are for manual reference and external compositing.

See `assets/test-pack/README.md` for generation notes.

## Windows release / portable app

Build a folder you can zip and hand to players:

```powershell
.\scripts\package-windows.ps1
.\dist\battlemap-studio\battlemap-studio.exe
```

See [packaging/README.md](packaging/README.md) for manual steps and Linux/macOS packaging.

**Important:** Keep the `assets` directory next to the `.exe`. The app searches for assets beside the executable first, then the current working directory.

## UI layout

| Area | Purpose |
|------|---------|
| **Menu bar** | File (New, Open, Save, Save As, Export PNG/UVTT, Exit), Edit (Undo/Redo), View (theme, grid options), Help |
| **Toolbar** | Quick actions: New, Open, Save, Save As, Undo, Redo, Export PNG, Export UVTT; shows current file name |
| **Left — Tools** | Floor, Wall, Door, Object, Light, Select, Pan, Erase; active tool is highlighted |
| **Left — Layers** | Visibility per layer; lock toggles (roadmap stub — blocks edits when locked) |
| **Center — Canvas** | Map view; scroll wheel zoom; middle-drag or **Pan** tool to pan |
| **Right — Properties** | Context settings for the active tool or selected object/light |
| **Status bar** | Message line, tool name, zoom %, grid size, cursor position in grid units |

### Keyboard shortcuts

| Shortcut | Action |
|----------|--------|
| Ctrl+N | New map (20×15) |
| Ctrl+O | Open project |
| Ctrl+S | Save (or Save As if never saved) |
| Ctrl+Shift+S | Save As |
| Ctrl+Z | Undo |
| Ctrl+Y / Ctrl+Shift+Z | Redo |
| Ctrl+Q | Exit |
| Delete | Delete selected object or light |

### Tools

- **Floor** — paint cells; pick texture in Properties.
- **Wall** — click **grid corners** to chain segments; **Finish wall chain** in Help menu or clear by starting a new chain.
- **Door** — set open/closed in Properties; click a wall segment.
- **Object** — place sprite; optional “blocks light” for UVTT `objects_line_of_sight`.
- **Light** — radius, intensity, color in Properties; click to place.
- **Select** — click object/light; drag to move; edit in Properties.
- **Pan** — drag canvas; middle mouse also pans.
- **Erase** — remove wall segments.

**View → Switch theme** toggles dark (default) and light egui styling.

## Workflow: room → save → export

1. **Floor** — Floor tool + texture → paint room cells.
2. **Walls** — Wall tool → click corners around the room.
3. **Door** — Door tool → click one wall segment.
4. **Objects** — Object tool → place two props (e.g. crate + table).
5. **Light** — Light tool → one light in the room.
6. **Save** — Ctrl+S → `.bms.json` project.
7. **Open** — Ctrl+O → verify round-trip.
8. **Export** — toolbar **PNG** and **UVTT** (embedded map image + walls/portals/lights).

## Project layout

| Path | Role |
|------|------|
| `crates/core` | Map model, command stack, JSON I/O, PNG + UVTT export, tests |
| `crates/app` | `battlemap-studio` binary (egui shell) |
| `assets/placeholders/` | CC0-style placeholder PNGs |
| `assets/test-pack/` | SYNTX smoke-test maps, tiles, objects (see pack README) |
| `scripts/` | Portable packaging helpers |

## Clean-room statement

This project was implemented from public feature descriptions and the Universal VTT format only. We did **not** decompile, reverse-engineer, or copy Dungeondraft’s code, proprietary formats, art, or UI layout. Placeholder art is simple original/CC0 pixel content in this repository.

## Licenses

- **Code:** MIT (see `LICENSE-MIT`).
- **Placeholder PNGs:** CC0 — see `assets/placeholders/README.md`.

## Roadmap (out of MVP)

- Smart autotile / scattering
- Procedural dungeon/cave generators
- Multi-level maps and roofs
- Image tracing
- Commercial tag packs
- Rem `BattleMap` converter (walls/doors → Rem JSON)
- Full layer lock semantics in the core model

See [CHANGELOG.md](CHANGELOG.md).
