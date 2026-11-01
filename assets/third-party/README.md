# Third-party art (in-repo)

Packs live here for offline use. Legal texts: `/LICENSES/` (see `MANIFEST.md`, `ATTRIBUTION.md`) and `/THIRD_PARTY_NOTICES.md`.

## Themes (Batch 1 + Batch 2)

- **Forest** — light, night, scary, and magic trees, foliage, mushrooms, crystals
- **Cemetery** — graves, tombstones, haunted graveyards, 1-bit sets
- **Dungeon / cave** — Kenney tiny sets, Shade, Destron, DCSS, 0x72, battlemaps
- **Castle** — walls, towers, blue castle tiles
- **Outdoor / village** — farms, towns, rocks, props

## Asset browser grouping

Third-party entries use grouped labels in the browser (collapsible sections), for example:

- `Nature/Trees`, `Nature/Rocks`, `Nature/Plants`
- `Cemetery`, `Dungeon`, `Dungeon/DCSS`, `Dungeon/0x72`, `Castle`, `Outdoor`, `Outdoor/Isaiah658`

Legacy Batch 1 names are unchanged (`Kenney:`, `Kenney SD:`, `SBS floors:`, `Efilheim sheet:`).

## Batch 1 folders (unchanged behavior)

| Folder | Use in Battlemap Studio |
|--------|-------------------------|
| `kenney-furniture-topdown/` | **Objects** — furniture. **Floors** — `floor*` cells. Wall/door PNGs skipped. |
| `kenney-scribble-dungeons/Default (64px)/` | **Objects** / **Floors** — individual cells; combined `tiles.png` skipped. |
| `sbs-top-down-dungeon/floors/` | **Floors** — 64×64 cells. |
| `sbs-top-down-dungeon/walls/` | **Floors** — wall texture cells. |
| `ever-rogue/` | **Maps** — full tilesheets as underlays. |

## Large packs — catalog vs Import

| Pack | On disk | In asset browser |
|------|---------|------------------|
| `dcss-dungeon/` | ~1374 PNGs | Subset: `floor/grass`, `floor/sigils`, doors, altars, statues, trees, traps, root props. **Not** catalogued: `wall/`, `vaults/`, `water/`, bulk `floor/*.png`. |
| `0x72-dungeon-tileset-ii/` | ~374 PNGs | Atlas/tileset sheets (**Maps**) + `frames/floor_*` and `frames/wall_*` (**Floors**). Other `frames/` props: Import only. |
| `isaiah658-pixel-pack-1/` | 251 PNGs | `Tiles/Grass`, `Dirt Path`, `Street`, `Cliff` + `Objects/Trees and Shrubs`. Buildings/furniture: Import only. |

Tilesheet PNGs (single-file atlases) are registered whole under **Maps** or **Objects** — no automatic slicing.

Attribution: optional for CC0; **required** credits in `LICENSES/ATTRIBUTION.md`.
