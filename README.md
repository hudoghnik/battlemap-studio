# Battlemap Studio

Clean-room desktop editor for TTRPG battle maps: grid-based floors, walls, doors, objects, lights, undo/redo, JSON projects (`.bms.json`), and export to **PNG** plus **Universal VTT** (`.uvtt`). Includes procedural **Generate** presets (rooms, tavern, cemetery, dungeon, house, castle, arena, and related layouts).

Not Dungeondraft — no Dungeondraft code, proprietary formats, art, or UI layout is used.

**Stack:** Rust (1.89+), **egui** / eframe. Core logic lives in `battlemap-core`; the `battlemap-studio` crate is the desktop app.

**Status:** Active MVP (see [CHANGELOG.md](CHANGELOG.md)). Windows portable packaging scripts are included; Linux/macOS build from source.

**Built with:** [Grok](https://x.ai) and [Cursor](https://cursor.com) Cloud Agents (AI-assisted development).

## Quick start

Requires [rustup](https://rustup.rs/) — toolchain **1.89.0** is pinned in `rust-toolchain.toml`.

```bash
cargo test
cargo run -p battlemap-studio
```

Placeholder art loads from `assets/placeholders/`. Additional packs ship in-repo: `assets/test-pack/` (SYNTX smoke test), `assets/third-party/` (CC0/CC-BY), and optional `user-assets/` for imports. Legal text: **`THIRD_PARTY_NOTICES.md`**, **`LICENSES/ATTRIBUTION.md`**, **`LICENSES/MANIFEST.md`**.

## Features (current)

- Drawing tools: floor, wall chains, doors, objects, lights, select, pan, erase
- Asset browser (floors, objects, maps) with third-party and test-pack thumbnails
- **Generate** panel — preset procedural maps with seed and density controls
- File → Import and drag-and-drop for user PNG/JPEG assets
- Save/load versioned JSON projects; export PNG and UVTT

## Repository layout

| Path | Role |
|------|------|
| `crates/core` | Map model, commands, JSON/PNG/UVTT I/O, tests |
| `crates/app` | Desktop UI (`battlemap-studio` binary) |
| `assets/` | Placeholders, test-pack, third-party art |
| `scripts/` | Packaging helpers |

## Windows portable build

```powershell
.\scripts\package-windows.ps1
.\dist\battlemap-studio\battlemap-studio.exe
```

Keep the `assets` folder next to the executable. Details: [packaging/README.md](packaging/README.md).

## License

- **Source code:** [MIT](LICENSE)
- **Bundled art:** per-pack licenses in `LICENSES/` and `assets/third-party/` (mostly CC0; some CC-BY — see notices)

## Clean room

Implemented from public TTRPG/editor requirements and the [Universal VTT](https://arkenforge.com/universal-vtt-files/) spec only. No reverse engineering of third-party editors.