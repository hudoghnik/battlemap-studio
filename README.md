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

**Procedural Generate:** left panel → **Generate** (below Tools). Pick a preset (Random rooms, Tavern, Cemetery, Clearing, Dungeon, House, Castle, Arena), optional layout override, map size, density, and seed; preset-specific sliders appear under the seed. **Generate map** fills floor/walls/doors/objects (and lights when the preset uses them). Same seed → same layout; click Generate twice to confirm replacing a non-empty map. Undo restores the previous map.

Placeholder PNGs load from `assets/placeholders/` at the repo root (regenerated on first run if missing).

## Test art pack (`assets/test-pack/`)

SYNTX-generated **smoke-test** art lives beside the CC0 placeholders (not a replacement). Layout:

| Folder | Contents |
|--------|----------|
| `maps/` | Four 2048×2048 interior battlemaps (crypt, tavern, forest, ruins) |
| `maps/fields/` | Eight 2048×2048 empty terrain backdrops (grass, desert, steppe, …) for the **Maps** browser tab |
| `tiles/` | Floor JPGs (`floor-stone`, `floor-wood`, `floor-dirt`), door/wall PNG/JPG references |
| `objects/` | JPG masters; `objects/transparent/` PNGs with alpha for the editor |
| `prompts/` | Generation prompts used for the pack |
| `README.md` | Pack notes and known limits |

**In the app (after `cargo run -p battlemap-studio`):**

1. **Asset browser** (left panel, below tools) — tabs **Floors**, **Objects**, **Maps** with thumbnails. Click a tile to select it and switch tools.
2. **Empty room** — toolbar **Room** or **File → Insert Empty Room** (perimeter walls, one door, floor fill using the selected floor texture).
3. **Floor** — pick **Sample: …** or CC0 placeholder in the browser, paint cells.
4. **Object** — pick **Sample: barrel/table/chest/…**, click the canvas.
5. **Maps tab** — click **Map: …** or **Field: grass/desert/…** to set a locked **background underlay** (opacity in Properties). Toggle **Background** layer visibility in Layers.
6. **Import your art** — **File → Import** (Object / Floor / Background), or **drop a PNG/JPEG** on the window (Object). Files copy to `user-assets/` and appear in the browser on next launch.
7. **Export** — Save `.bms.json`, then **Export PNG** / **Export UVTT**.

User import folders (created automatically):

```
user-assets/objects/
user-assets/floors/
user-assets/backgrounds/
```

See `user-assets/README.md`.

## Third-party art packs (CC0 / CC-BY)

Batch 1 (Kenney, Screaming Brain Studios, Efilheim) plus **Batch 2** free packs: **forest** (light/night/scary/magic), **cemetery**, **dungeon**, **castle**, **outdoor** — under `assets/third-party/`. Legal: **`THIRD_PARTY_NOTICES.md`**, **`LICENSES/MANIFEST.md`**, **`LICENSES/ATTRIBUTION.md`**. Usage and browser grouping: **`assets/third-party/README.md`**.

**Quick play:** Asset browser groups third-party assets (e.g. **Nature/Trees**, **Cemetery**, **Dungeon**). Legacy names still work: `Kenney: tableRound`, **SBS floors:**, **Maps** → Efilheim sheets.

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
| `assets/third-party/` | Free CC0/CC-BY packs (forest, cemetery, dungeon, castle, outdoor) — see `assets/third-party/README.md` |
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
