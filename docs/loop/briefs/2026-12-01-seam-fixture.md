# 2026-12-01 seam fixture design (razul-seam-fixture)

## What exists
- `UmberApp::load_mesh_path` (`crates/umber-app/src/main.rs:3378`) loads the mesh into the viewport and hands the paint session a geometry source, but never calls `PaintState::set_mesh`; `set_mesh` (`crates/umber-paint/src/paint_state.rs:2031`) has no production caller. Seam-aware stamping and per-material UDIM auto-assignment are therefore test-only in production.
- `crates/umber-mesh/tests/assets/cube_2mat_ascii7400.fbx` has materials `Body` (faces 0-2) and `Hilt` (faces 3-5), but the generator (`scripts/gen-fbx-2mat-cube.py`) packs all six faces into a 3x2 atlas inside tile 1001, so `present_tiles` is `[1001]` and the two sets cannot be proven independently.
- `scripts/desktop_checks.py` drives xdotool UV drags through `ui.inspect` panel rects; it predates the multi-tile UV grid (the active tile is one cell of the 10x10 grid).

## Target
1. Production mesh load wires the paint session exactly once per load: active set, placeholder adoption, `set_mesh` (seam graph + multi-tile + auto tile-to-set), and the geometry source, in one helper so every entry point (`mesh.load`, CLI mesh arg, drop, recovery) shares it.
2. The two-material fixture is re-unwrapped deterministically: Body faces stay in tile 1001 row 0; Hilt faces move to tile 1002 row 0 (u + 1), making a 6x1 strip across the u=1 tile boundary. This gives `present_tiles == [1001, 1002]`, Body owns 1001, Hilt owns 1002, and the Body/Hilt 3D seams land on UV islands adjacent across the tile boundary.
3. Assertions pin the fixture: material slots, per-triangle tiles `[1001 x6, 1002 x6]`, tile->triangle routing, and the u=1 gutter (Body max u < 1 < Hilt min u, gap = 2 margin cells).
4. `mesh.load` over the control channel reports the wired paint state (`seam_graph`, `multi_tile`, `tile_sets`) so the real-UI harness can assert production wiring, not just tests.
5. A real Xvfb UI stroke near the Body side of the seam (active tile 1001, local u close to 1, v in row 0) must dirty the doc and, after save, write both `paint/tile-1001.png` and `paint/tile-1002.png` (seam mirror into Hilt's tile). Run as a separate `--seam-check` so the existing checks 1-4 numbering is not disturbed.

## Concurrency / security / rollout
- Single-threaded UI load path; the helper is pure reordering of existing calls plus `set_mesh`. No new threads, no file writes, no secrets. Fixture regeneration is deterministic (`python3 scripts/gen-fbx-2mat-cube.py` byte-reproduces).
- v1 single-mesh/no-paint and unmapped-mesh behavior stays a no-op: `set_mesh` already no-ops `auto_assign_tiles_by_material` for empty `triangle_materials`.

## Verification
- `cargo fmt --check`, `scripts/check-layers.py`, `scripts/scorecard.py` (regenerate if test count moves), `cargo clippy -p umber-app -p umber-paint -p umber-mesh --all-targets -- -D warnings`, `cargo test -p umber-app -p umber-paint -p umber-mesh` under the repo flock with `UMBER_ASSETS_DIR` set for the app leg.
- `python3 scripts/desktop_checks.py --coordinate-self-check`; regenerate fixture and assert byte-determinism by running the generator twice and comparing sha256.
- Real Xvfb: `scripts/desktop_checks.py --seam-check` at scale 1.0 (and 1.34375 if time allows) with bundled Xvfb/xdotool; require both tile sidecars and nonuniform PNGs.

## Non-goals
- No physical-pen/Windows claims, no `.spp` writes, no new UV-view tile-switch API (v1 presents tiles; the seam proof uses the default active tile 1001 and the mirror into 1002), no export-format changes.
