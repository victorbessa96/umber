# Kill brief — B5: eyedropper interpolated color sampling (WYSIWYG pick)

Date: 2026-12-31. Author: Razul (dragon-direct). Wave-2 absorption program,
the one remaining candidate with a dated anchored PARTIAL verdict: the
2026-12-17 B5 color-sampling parity check (queue row 662) found corner-domain
UV ALREADY-HAVE (`uv_at` barycentric) but **interpolated color sampling
ABSENT**. Source idea: Substance Painter / Blender 5.1 eyedropper sampling
(43cf72f1b8, 7178bae1d1) — clean-room behavior absorption.

Bessa ruling 2026-12-31 ("What would you suggest for this all? Proceed on
it", delegating per the Quant6-defaults precedent): F5 multi-copy recovery
and F4 general image drop-import are NOT built (recorded rulings); this B5
delta is the one grounded correctness gap the program proceeds on.

## Problem (grounded)

The viewport DISPLAYS the paint target through a **Linear** sampler
(`crates/umber-gpu/src/renderer.rs:1455-1456`: `mag_filter/min_filter =
FilterMode::Linear`), so the artist sees the bilinearly interpolated color at
the cursor. The eyedropper PICK reads the **nearest texel**:
`crates/umber-app/src/viewport.rs` pick path computes
`x = (uv[0].clamp(0,1) * (w-1)).round()`, `y = ... .round()` and reads the
single texel at `(x, y)`, then `linear_to_srgb_byte` + `display_chain_srgba`.

Result: the color picked can differ from the color displayed — a WYSIWYG
correctness bug. At a texel center they agree; between texels the display
blends four texels while the pick snaps to one.

## Goal

Make the pick sample **bilinearly in linear space within the tile**, matching
the display's Linear filter, then feed the existing sRGB + display-chain
path unchanged. Exact-texel-center picks stay byte-identical (interpolation
at a center returns that texel).

## Design

1. In the pick read path (viewport.rs, the `tile_of_uv` / `paint.read_tile`
   block): replace the `.round()` nearest texel with fractional coordinates
   `fx = uv[0].clamp(0,1) * (w-1)`, `fy = uv[1].clamp(0,1) * (h-1)`.
2. Gather the four neighbor texels `(x0,y0) (x1,y0) (x0,y1) (x1,y1)` with
   `x0 = floor(fx)`, `y0 = floor(fy)`, `x1 = min(x0+1, w-1)`, `y1 =
   min(y0+1, h-1)` — **edge-clamped within the tile** (matches the GPU
   sampling a per-tile texture; no cross-tile gather, UDIM tiles are separate
   textures on display too).
3. Bilinearly interpolate the four texels' **linear** components as f32 in
   [0,1] (`data[i]/255.0`), weights `tx = fx - x0`, `ty = fy - y0`.
   Interpolation MUST happen in linear space (the texture is linear RGBA8 and
   the GPU Linear filter interpolates linear values), before any sRGB
   conversion.
4. Convert the interpolated linear f32 RGB through the same sRGB curve
   (`linear_to_srgb_byte`'s math, float in/out) to sRGB bytes, alpha =
   interpolated alpha (or nearest — alpha is not color-critical for the pick;
   interpolate for consistency). Then the EXISTING `display_chain_srgba`
   runs unchanged.
5. Add a small float helper next to `linear_to_srgb_byte` (viewport.rs:402):
   `fn linear_to_srgb_f32(l: f32) -> f32` with the identical
   0.0031308-threshold curve, and quantize to byte for the display-chain
   step. Keep `linear_to_srgb_byte` (u8, tested) untouched; the float helper
   may delegate or mirror it.

## Scope boundary (what this kill does NOT do)

- **Drag-accumulate blend picking** (the other ABSENT half of the B5 verdict)
  is a FEATURE, not a correctness fix: it needs drag tracking through the
  pick with a blend accumulation model. It is OUT of this kill and lands as a
  queued follow-up row for its own scoping/decision. This kill is the
  interpolated-sampling correctness fix only.
- No cross-tile (UDIM seam) interpolation — edge-clamp within the tile,
  matching display behavior. A cross-tile pick refinement is a follow-up if
  ever wanted.
- No change to the display sampler, the display chain, `pick_uv`, the
  ID-mask path, or any other tool.

## Lock wall (the only files this kill touches)

- `crates/umber-app/src/viewport.rs` (pick read path + bilinear sampler +
  float sRGB helper + tests).

Single file. No core, GPU, export, or mesh change.

## Acceptance criteria

1. A pick at a UV strictly between four texels returns the bilinear blend of
   those four linear texels (through the sRGB + display chain), NOT the
   nearest texel. Pinned with a computed expectation.
2. A pick at an exact texel center returns that texel's color, byte-identical
   to the pre-kill behavior. Pinned (the regression guard).
3. Edge behavior: a pick at/near the tile border clamps to the tile's own
   texels (no out-of-bounds read, no panic, no cross-tile gather). Pinned.
4. The sRGB conversion of the interpolated linear value matches
   `linear_to_srgb`'s curve (the float helper agrees with the u8 function at
   the same input). Pinned.
5. Existing pick / `PickSample` / `linear_to_srgb_byte` / `display_chain_srgba`
   tests stay green (no behavior change at texel centers or for the identity
   chain).
6. Battery: `rustfmt --edition 2021 --check` on viewport.rs; `check-layers.py`
   GREEN; `scorecard.py --check` current; `cargo clippy -p umber-app
   --all-targets -- -D warnings`; `cargo test -p umber-app` under
   `flock /tmp/umber-cargo.lock`, `UMBER_ASSETS_DIR=/mnt/hdd/data/Projects/umber`,
   nice 19, `CARGO_BUILD_JOBS=3` — pass at `0 failed`, test count >= pre-kill.

## Walls (never-do)

- No drag-accumulate in this kill (follow-up row).
- No cross-tile gather; edge-clamp within the tile.
- No change to the display sampler, display chain, `pick_uv`, ID-mask, or
  other tools.
- No new dependencies. No running the app.
- No git commit except through `dcommit` under the kill-lock.
- Zero cargo from any claw (dragon-direct owns the battery).
- Interpolation in LINEAR space, never sRGB space.
- No entrance staging, no em-dashes in user-facing strings (speech rules).

## Report contract

`docs/loop/kill-reports/2026-12-31-b5-eyedropper-interpolated-sampling.md`:
what changed (file:line anchors), the battery verdict (exact counts), an
UNVERIFIED list (the live-GUI between-texel pick on a real display is the
same env boundary as the dogfood lane), deviations, and the owed follow-up
(drag-accumulate blend picking + optional cross-tile seam interpolation).