# Seam fixture + production mesh handoff (2026-12-01/02)

## Scope

- Re-unwrapped `cube_2mat_ascii7400.fbx` so Body occupies UDIM 1001 and Hilt UDIM 1002, adjacent across the u=1 boundary; the generator and committed fixture are byte-identical.
- Wired every production mesh entry through one `hand_paint_mesh`: active set, placeholder adoption, `PaintState::set_mesh` (seam graph, multi-tile routing, material auto-assignment), and the composite geometry source.
- Exposed `mesh.load`/`ui.inspect` paint facts and corrected the multi-tile UV interaction square to match `cell_rect` and pointer conversion.
- Added fixture/material/tile assertions and a real-Xvfb seam-mirror stroke that saves both `paint/tile-1001.png` and `paint/tile-1002.png`.

## Review disposition

Independent review `deleg_933c87c6` initially returned **BLOCK** with one P1: material auto-assignment could register a new set at the default 4096 while an existing target was non-default, so save recorded the set's logical size and reopen skipped the existing PNG. The reviewer reproduced 1024² paint becoming `Body=4096x4096` and restoring 0 tiles.

Fix: `PaintState::assign_tile_to_set` now distinguishes a set first registered by this assignment from an already-known set. A newly registered set adopts the existing target's actual dimensions and a same-sized quick mask; known sets keep their explicit size. `load_handoff_wires_set_mesh_and_per_material_tiles` now also asserts `Body=32x32` for its 32² target, and `persistence::tests::material_adoption_preserves_non_default_target_size_on_save_reopen` proves 64² paint saves, maps, and reopens byte-identically with no skip. The review's mixed-size note is documented in the seam-check comment: Body inherits 1024, while first-registered Hilt defaults to 4096.

The same review confirmed the fixture hash/placement, unchanged single-tile UV geometry, the multi-tile square fix, and passing real-Xvfb check 3 and seam checks. No additional control/screenshot finding remained.

## Verification at the fixed tree

- `rustfmt --edition 2021 --check` on touched Rust files: clean.
- `cargo clippy -p umber-paint -p umber-app --all-targets -- -D warnings`: green.
- `cargo test -p umber-paint`: **222 passed, 0 failed**, including the new non-default save/reopen regression.
- `cargo test -p umber-app`: **326 lib + 953 bin + every integration target, 0 failed**.
- `python3 scripts/check-layers.py`: **GREEN (16 crates)**; `python3 scripts/scorecard.py --check`: current at **3,386** tests.
- Exact real-control non-default repro: a valid Scene project with a two-color 1024² `tile-1001` restored 1 tile on first open; after `mesh.load` + save, `target_sizes.txt` contained `Body=1024x1024` and `tile-1001=Body`; second open logged `paint restored: 1 tile(s)` with no skip, and the sidecar remained 1024²/two colors.
- Real-Xvfb seam check: **PASS**, `mesh.load paint={'multi_tile': True, 'seam_graph': True, 'tile_sets': {'1001': 'Body', '1002': 'Hilt'}}`; save wrote tile 1001 (1024²/1402 colors) and tile 1002 (4096²/3360 colors).
- Real-Xvfb desktop checks 1–4 after the fix: **PASS** for dirty-close Cancel/Discard, clean SIGTERM, keyboard stroke sidecar, and nonuniform 1280×800 screenshot (4582 colors).

## Boundary

This is Linux Xvfb/GL evidence plus the Rust suites. It does not claim Windows hardware-pen, physical KWin/Xwayland synthetic pointer delivery, or a clean push to origin; those stay separate gates.
