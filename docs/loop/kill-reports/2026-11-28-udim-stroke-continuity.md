# UDIM cross-tile stroke continuity

- Lock: `razul-udim-continuity`.
- Approved design and plan: `a4e98749`.
- Implementation review `deleg_5b0a2f6b`: **SHIP — zero findings**.
- Implementation `0bb39011` is committed and pushed to origin/master. Targeted CI `46178550560` completed **SUCCESS** on Ubuntu and Windows; all six new tests executed and passed on both platforms.

## Outcome

Original pointer events now condition in one frozen start-tile + active-channel-density frame. Tile transitions no longer reseed smoothing or residual spacing. Conditioned dabs inverse-map to global UV and route only across the pointer's previous/current tile, with target-local radius scaled by density. Same-frame dabs bypass the float round trip and retain exact single-tile output.

Seam mirrors retain their established tile-local conditioning and direct staging. Finish tails use the same frame conversion into the active target. This refinement is documented in the design after full-suite mirror tests rejected unrestricted mirror dab routing.

## RED-GREEN evidence

- `stroke_frame_global_uv_round_trips_across_tiles_and_densities`: RED `E0422`, missing `StrokeFrame`; GREEN 1/1 after the minimal frame implementation.
- `same_frame_dabs_skip_the_float_round_trip`: RED same missing type; GREEN 1/1, position and radius unchanged exactly.
- `tile_crossing_preserves_exact_input_spacing`: RED old reset emitted **0** crossing dabs. After implementation the first oracle's hand math was corrected against actual spacing semantics: spacing resumes from the last emitted dab, yielding 3 crossing dabs and 22 total, GREEN 1/1.
- `tile_crossing_does_not_reseed_smoothing`: RED old first smoothed event after transition emitted no dab; GREEN 1/1.
- `mixed_density_conversion_preserves_uv_footprint`: a deliberate radius-scaling mutation failed `8.0 != 16.0`; restoration GREEN 1/1. An initial invalid cross-tile fixture was corrected before the meaningful RED.
- `drag_dot_finish_uses_the_frozen_frame`: the first any-paint oracle was too weak and was strengthened to exact input plus target-region pixels; RED with no paint in the correct tile-1002 region, then GREEN 1/1 after finish used the frame helper.

## Mirror regression found and fixed

The first unrestricted per-dab mirror routing produced phantom intermediate UDIM tiles and a 33,023-dab island jump, ending in wgpu OOM. The final split keeps mirrors on their own tile-local conditioning and direct staging, while original events alone use frozen-frame dab routing bounded to previous/current pointer tiles. The mirror census returned to only 1001 and 1100 and 1,088 dabs. All three previously failing mirror tests then passed.

## Verification

- Complete `umber-paint` suite: **221 passed, 0 failed**; doc-tests 0 failures.
- Complete `umber-app`: **939 bin tests passed, 0 failed**, plus every integration target with zero failures (including Gate 0 and real snapshot comparisons).
- Strict `cargo clippy -p umber-paint --all-targets -- -D warnings`: clean.
- Strict `cargo clippy -p umber-app --all-targets -- -D warnings`: clean.
- `rustfmt --edition 2021 --check crates/umber-paint/src/paint_state.rs`: clean.
- `scripts/check-layers.py`: GREEN, 16 crates.
- `scripts/parity.py --check`: current.
- `scripts/scorecard.py --check`: current at **3,366 tests**.
- `git diff --check`: clean.

## Honest boundaries

- Independent review `deleg_5b0a2f6b`: **SHIP**, zero concrete defects. Two non-blocking observations only: the intentional previous/current bound and a harmless same-frame inverse calculation.
- Commit/push: `0bb39011` is origin-verified. Targeted Ubuntu/Windows CI `46178550560` is **SUCCESS**, with all six new tests executed on each platform.
- No deferred stroke buffer, new GPU pass, file-format change, mixed-density symmetry redesign, or release/tag action is included.
