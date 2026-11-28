# UDIM cross-tile stroke continuity — frozen-frame design

- Status: LANDED `0bb39011`; independent review `deleg_5b0a2f6b` SHIP; targeted CI `46178550560` SUCCESS.
- Lock: `razul-udim-continuity`.
- Requirements: `docs/specs/requirements.md` rows at `:29` and `:44`.
- Current boundary: `paint_state.rs:26-29,6000-6014` resets the conditioner whenever the original event changes tile.
- Prior design/research: `docs/specs/udim-design.md:74-82` and `docs/research/pwys-stroke-buffer.md:287-303`.

## Problem

Per-event UDIM routing already paints both sides of a tile crossing, but the tile-local coordinate jump resets `StrokeConditioner`. The first event on the new tile becomes a fresh seed: smoothing history and banked spacing are lost, so one physical stroke can thin or break at the crossing. The same coordinate discontinuity can affect seam mirrors and mixed-density tiles.

The missing behavior is continuous stroke evaluation, not more output routing. Export, tile creation, and per-event target selection already exist.

## Chosen architecture: one frozen frame per stroke

At accepted `begin_stroke_styled`, capture:

```text
StrokeFrame {
    tile: route_tile(start_uv),
    texels_per_uv: active-channel density at that tile,
}
```

For the rest of that stroke:

1. Convert every **original** UV into the frozen frame with the existing `local_texel` rule. Seam mirrors keep their own tile-local conditioning and direct staging.
2. Feed original-event coordinates to the existing `StrokeConditioner` without resetting on a tile transition.
3. Convert each conditioned `DabPlan` position back to global UV using the exact inverse of `local_texel`.
4. Route each original dab by its own global UV, but only into the pointer's previous or current tile. Other tiles keep the current pointer target, preventing mirror-return jumps from creating intermediate tiles. This matters when the smoothed dab path crosses a boundary before the raw pointer does.
5. Convert the dab position into its target tile's local frame and scale that target group's separate radius argument by `target_tpv / frame_tpv`, preserving the physical UV footprint and overlap across mixed-density tiles. `DabPlan` carries position/style, not radius.
6. Group original-event dabs by target tile in deterministic `BTreeMap` order, limited to the pointer's previous/current tile, call `ensure_tile` for each dab-selected target, and pass each group plus its scaled radius argument through the existing mask, wash, symmetry, retouch, undo-capture, and paint-staging path. Mirrors use their own direct target-local path.

The active tile still follows the original pointer for the view and target selection. It no longer controls the conditioner reset.

### Exact inverse

For frame tile offsets `(tile_u, tile_v)` and density `d`:

```text
global_u = frame_x / d + tile_u
global_v = tile_v + 1.0 - frame_y / d
```

Target conversion then uses the existing `local_texel(global_uv, target_tile, target_d)`.

When `target_tile == frame.tile && target_d == frame.d`, the dab is forwarded without a float round trip. This fast path is the single-tile and same-frame byte-identity contract.

## Why not the alternatives

- **Rebase conditioner components at each transition:** would require coordinate and scale transforms inside the one-euro filter, lazy mouse, line constraint, spacing accumulator, cursor/anchor, and method state. That is more ways to corrupt smoothing semantics with no routing benefit.
- **Deferred stroke buffer:** would re-solve conditioning, seam mirrors, symmetry, undo capture, and live preview at bake time. The approved work needs none of that expansion.

The frozen frame changes the paint-state coordinate contract, not the brush conditioner internals, GPU compositor, file formats, or export schema.

## Behavior contracts

1. **Single-tile identity:** tile-1001 strokes retain their pre-change dab positions, radii, ordering, and staged bytes. Same-frame conversion returns the original `DabPlan` without an inverse/re-forward float round trip.
2. **Continuous spacing:** crossing 1001→1002 does not reseed the conditioner or discard residual spacing. Exact-input tests can assert global dab positions and spacing directly.
3. **Continuous smoothing:** non-exact strokes keep filter/lazy history across the transition; the first event on the new tile is not treated as a new seed.
4. **Dab-owned routing:** a smoothed dab is routed by its own global UV, so the conditioned path, not the raw pointer, decides which target receives it.
5. **Mixed density:** positions preserve global UV and radii scale by the density ratio. A frame at 256 texels/UV targeting 512 texels/UV doubles the dab radius in target texels while preserving its UV footprint.
6. **Mirrors:** seam-mirror UVs keep their own tile-local conditioning and direct staging. Mirror expansion still does not move the active tile and retains its existing recursion and symmetry boundaries; distant islands cannot create intermediate tiles or dabs.
7. **Finish path:** `conditioner.finish()` output uses the same frozen conversion into the active target, including Drag Dot.
8. **Determinism:** target groups use `BTreeMap`; same-frame dabs keep their original order, and target-local hooks keep their current per-group order.
9. **No format changes:** project files, sidecars, exported images, schemas, and persisted settings are untouched.

## Symmetry and retouch boundary

Existing symmetry transforms are snapshotted at the start tile's density and applied inside the existing target-local staging hook. This kill does not redesign symmetry across mixed densities or add seam-mirroring to retouch strokes. The change is limited to continuous conditioning, dab-owned routing, and density-correct radius conversion.

## Acceptance tests

1. `stroke_frame_global_uv_round_trips_across_tiles_and_densities` — inverse/forward conversion across 1001, 1002, and 1011 at two densities, with explicit finite tolerances only for float roundoff.
2. `same_frame_dabs_skip_the_float_round_trip` — a `DabPlan` position and its separate group-radius argument remain bit-identical.
3. `tile_crossing_preserves_exact_input_spacing` — exact-input stroke across 1001→1002 produces a continuous global-UV dab sequence and stages into both tiles.
4. `tile_crossing_does_not_reseed_smoothing` — non-exact conditioner remains live and the first post-transition event does not behave like a new seed.
5. `mixed_density_conversion_preserves_uv_footprint` — converted position and radius preserve the original global-UV dab geometry.
6. `drag_dot_finish_uses_the_frozen_frame` — release-tail output routes through the same conversion path.
7. Existing seam, mask, retouch, replay, single-tile, and full `umber-paint` suites remain green; the app suite guards its callers.

## Verification

- Every new behavior starts with a focused RED test and a recorded failure before production code.
- `rustfmt --edition 2021 --check crates/umber-paint/src/paint_state.rs`.
- `python3 scripts/check-layers.py`, `python3 scripts/scorecard.py --check`, `python3 scripts/parity.py --check`.
- `cargo clippy -p umber-paint --all-targets -- -D warnings` under `/tmp/umber-cargo.lock`.
- `cargo test -p umber-paint` under the same lock and the repository's low-memory test environment.
- `cargo clippy -p umber-app --all-targets -- -D warnings` and `cargo test -p umber-app` before landing.
- Independent bounded review of coordinate math, routing, hook ordering, single-tile identity, and test honesty.
- Targeted Ubuntu/Windows CI for the new continuity tests; no unfiltered full-matrix claim without the corresponding run evidence.

## Implementation refinement after the full-suite mirror oracle

The first unrestricted interpretation routed every mirror dab by its own global UV. Existing mirror tests exposed two defects: a mirror island many UV units away created every intermediate UDIM tile, and conditioning that jump in the primary frame produced 33,023 dabs and a wgpu OOM. The landed routing rule is narrower:

- **Original events** use the frozen start frame and dab-owned routing only across the pointer's previous/current tile.
- **Seam mirrors** keep their own tile-local conditioning and direct staging, exactly preventing the island-jump allocation/dab explosion.
- **Finish tails** use the frozen conversion but keep the active target, matching the established finish lifecycle.

This is the approved frozen-frame architecture applied only to the original pointer path, not a deferred buffer or a new mirror conditioner. The complete paint suite passes 221/221 and the full app battery passes 939 bin tests plus every integration target.

## Non-goals

- No deferred stroke buffer, camera snapshotting, new GPU pass, or compositor change.
- No new tile-offset seam correspondence and no retouch seam-mirror expansion.
- No mixed-density symmetry redesign, projection changes, export changes, or file-format changes.
- No human dogfood, native-speaker, signing, tag, or release-gate claim.
