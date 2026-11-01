# Battlemap Studio — asset format (Tavern pilot)

## Goal
Procedural Generate stays; art becomes **true top-down**, **cell-snapped**, floors use **Wang edge codes** so seams match (your A1/A2–B1/B2–C1/C2 idea).

## Cell
- Logical unit: 1 grid cell.
- Recommended raster: **128×128 px per cell** (export PPI in app may differ; scale on draw).
- Multi-cell objects: one PNG of size `(footprint.w * cell_px) × (footprint.h * cell_px)`, origin top-left = NW cell of footprint.

## AssetEntry extensions (catalog)
```
view: "topdown" | "three_quarter" | "unknown"   # Generate prefers topdown
footprint: { w: u32, h: u32 }                   # objects; default 1×1
edges: { N, E, S, W: string }                   # floors only; codes like "A"|"B"|"C"
material: string                                # "wood"|"stone"|"grass"|…
tags: [string]
blocks_light: bool                              # objects; optional override
```
Optional sidecar: `assets/.../manifest.json` (see placeholders/manifest.json) merged on scan.

## Wang floor placement
When painting a floor cell with a Wang set for material M:
1. Look at already-filled neighbors N/E/S/W.
2. Candidate tiles = those whose edges match required neighbor codes (this.N == neighbor_N.S, etc.).
3. Pick with seeded RNG among candidates (prefer variety).
4. If no neighbor yet, any tile of material M.

Pilot set: 8 wood tiles under `floors/wood/wood_N_E_S_W.png` with codes A/B/C.

## Object placement
- Occupy `footprint.w × footprint.h` cells; mark occupied for passability / no overlap.
- Draw sprite spanning that rectangle (not a tiny ¾ chip in one cell).
- Tavern pilot ids: `tavern_table_2x1`, `tavern_barrel_1x1`, `tavern_chair_1x1`, `tavern_hearth_2x2`.

## Generate Tavern
- Floor: Wang wood set (not single sample_floor_wood JPG).
- Tables: `tavern_table_2x1` (count from UI), chairs around using `tavern_chair_1x1`.
- Barrels: `tavern_barrel_1x1`; hearth: one `tavern_hearth_2x2` if checkbox on.
- Prefer `view=topdown` and pack `tavern-pilot` over scribble/Kenney ¾.

## Comfy later
Replace placeholder PNGs in place (same ids/footprints/edges). Prompts in `comfy/`.
