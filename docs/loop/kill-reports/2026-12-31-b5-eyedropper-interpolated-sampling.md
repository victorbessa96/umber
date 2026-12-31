# Kill report — B5: eyedropper interpolated color sampling (WYSIWYG pick)

Date: 2026-12-31. Author: Razul (dragon-direct). Wave-2 absorption program,
the one remaining candidate with a dated anchored PARTIAL verdict: the
2026-12-17 B5 color-sampling parity check (queue row 662). Brief
`docs/loop/briefs/2026-12-31-b5-eyedropper-interpolated-sampling.md`. Source
idea: Substance Painter / Blender 5.1 eyedropper sampling — clean-room.

Bessa ruling 2026-12-31 ("What would you suggest for this all? Proceed on
it", delegating per the Quant6-defaults precedent): F5 multi-copy recovery
and F4 general image drop-import ruled NOT built; this B5 correctness delta
is the one grounded gap the program proceeded on.

## What changed (`crates/umber-app/src/viewport.rs`, code commit `19c3d9a6`)

- **The gap:** the pick read the NEAREST texel (`(uv * (w-1)).round()`) while
  the display renders the paint target through a **Linear** sampler
  (`umber-gpu/src/renderer.rs:1455-1456`). The colour picked could differ from
  the colour displayed — a WYSIWYG correctness bug between texels.
- `linear_to_srgb_f32(l: f32) -> f32` (:411): the standard 0.0031308-threshold
  sRGB curve on a linear [0,1] value, the single source of the curve.
- `bilinear_sample_linear(data, w, h, uv) -> [f32; 4]` (:425): pure seam.
  Fractional texel coords, four edge-clamped neighbours, bilinear interpolation
  in LINEAR space (the texture is linear RGBA8; the GPU Linear filter
  interpolates linear values, never sRGB). Edge-clamped within the tile (UDIM
  tiles are separate textures on display too — no cross-tile gather). At an
  exact texel centre it returns that texel.
- The pick read path (:1264 region): computes the base-texel guard (preserving
  the old fall-through-to-orbit on an invalid tile), calls the bilinear seam,
  converts the interpolated linear value through `linear_to_srgb_f32`, and
  feeds the UNCHANGED `display_chain_srgba`.
- **Dead-code resolution:** the nearest read was `linear_to_srgb_byte`'s only
  production caller; with it gone, `clippy -D warnings` flagged the u8 helper
  dead. Removed `linear_to_srgb_byte`; `linear_to_srgb_f32` is now the single
  curve source (the duplication the old twin-test guarded is gone). Doc refs
  (module doc, `PickSample`, `display_chain_srgba`, the C1 comment) updated.

## Tests

- `bilinear_sample_matches_display_at_centres_and_blends_between`: texel
  centres return that texel; the 2x2 mid returns the even four-corner blend.
- `bilinear_sample_edge_clamps_within_the_tile`: beyond-edge and below-zero UVs
  clamp to the border texel, never out of bounds.
- `linear_to_srgb_f32_follows_the_standard_curve`: IEC 61966-2-1 anchors
  (0, 1, mid 0.5→0.7354, threshold→0.0404) + the C1 texels 64→137, 128→188,
  200→229, hand-computed so a curve drift fails independently.
- The two existing C1 tests (`eyedropper_picks_the_display_chained_texel`,
  `eyedropper_default_settings_keep_the_v1_srgb_bytes`) were routed through the
  real production curve and stay green; their hand-pinned anchors
  `[137,188,229,173]` and `[158,185,204,173]` are unchanged (the f32 curve is
  byte-identical at those texels).

## Battery verdict

`flock /tmp/umber-cargo.lock`, `UMBER_ASSETS_DIR=/mnt/hdd/data/Projects/umber`,
`CARGO_BUILD_JOBS=3`, nice 19. Log `~/.hermes/cache/scratch/b5-battery2.log`:

- `rustfmt --edition 2021 --check` viewport.rs: CLEAN.
- `check-layers.py`: GREEN (16 crates). `scorecard.py --check`: current
  (README 3,408 → 3,411).
- `cargo clippy -p umber-app --all-targets -- -D warnings`: **exit 0**, clean
  (the first run failed dead-code on the removed helper; resolved, re-run green).
- `cargo test -p umber-app`: **0 failed** — 326 lib + 964 bin + integration
  targets (2/1/3/17/11/10/2/1/0). All five eyedropper/bilinear pins green.

## Review

Inline delta review (dragon-direct, single-file additive+removal diff; not a
load-bearing kill). Disposition: SHIP. The texel-centre regression guard is
pinned (bilinear at a centre == the old nearest read), the fall-through-on-invalid-tile
behaviour is preserved, and the dead-code removal leaves one curve source with
the C1 anchors proving byte-compatibility.

## Deviations

- **Brief wall "keep `linear_to_srgb_byte` (u8, tested)" was infeasible.** The
  brief was authored before the dead-code consequence was known; once the
  bilinear path replaced the nearest read, the u8 helper had no production
  caller and `clippy -D warnings` (a battery gate) failed on it. Resolution:
  removed the dead helper, made `linear_to_srgb_f32` the single curve source,
  and routed the C1 test through it — preserving the brief's intent (the curve
  behaviour is unchanged and still hand-pinned) while satisfying the gate. The
  C1 test's logic and pinned values are unchanged; only its expected-sRGB
  computation now calls the production curve.

## UNVERIFIED

- The live-GUI between-texel pick on a real display: the same environment
  boundary as the dogfood lane (headless WM-less Xvfb cannot drive a synthetic
  pointer stroke). The unit pins cover the bilinear contract, the curve, and
  the texel-centre regression; the end-to-end pointer pick is not driven here.

## Owed follow-ups

- **Drag-accumulate blend picking** (the other ABSENT half of the B5 verdict):
  a FEATURE, not a correctness fix — drag tracking through the pick with a
  blend-accumulation model. Queued as its own row for scoping/decision.
- **Cross-tile (UDIM seam) pick interpolation** (optional): the pick
  edge-clamps within the tile, matching display behaviour; a cross-tile gather
  is a refinement only if a seam pick is ever wanted.

## Lane

Dragon-direct (no claw). Author bytes: Razul. Code `19c3d9a6`; the docs commit
(this report + queue rows 668/669) follows.