# Battlemap Studio — test assets (SYNTX)

Repository path: `assets/test-pack/` (CC0 placeholders remain in `assets/placeholders/`).

Generated 2026-11-01 via SYNTX.AI for Battlemap Studio clean-room testing.


## maps/ (2048×2048 jpg, Banana 2)
| File | Description |
|---|---|
| crypt.jpg | Dark stone crypt, tombs, torch light, grid floor |
| tavern.jpg | Wooden tavern hall, fireplace, tables, bar |
| forest.jpg | Forest clearing, dirt path, mossy rocks, trees |
| ruins.jpg | Ivy ruins, rubble, cracked courtyard |

## maps/fields/ (2048×2048 jpg, empty terrain + subtle grid, no props)

grass, desert, steppe, dark-earth, shallow-sea, snow, swamp, flagstone — use as **Maps** tab background underlays in the editor.

## objects/ (jpg masters) + objects/transparent/ (png alpha)
Top-down-ish props (FLUX.1). Views are often 3/4, not perfect orthographic — OK for editor smoke tests.
chest, barrel, table, bed, column (came as cracked cube), campfire, bush (leafy clump), rock.

## tiles/
| File | Notes |
|---|---|
| floor-stone.jpg | Usable stone floor texture |
| floor-wood.jpg | Usable wood planks |
| floor-dirt.jpg | Dirt with visible tile rim (not seamless) |
| door.png / door-transparent.png | Near top-down wooden door; transparent via rembg |
| wall-segment.png | **Procedural** straight 512×128 stone bar (FLUX kept failing U-shapes) |

## Known limits
- Props not true zenith top-down.
- Wall from FLUX was unusable twice → Pillow fallback.
- No watermarks observed.
