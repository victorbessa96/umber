# UDIM cross-tile stroke continuity implementation plan

> **For Hermes:** execute task-by-task with strict RED-GREEN verification and the `razul-udim-continuity` lock.

**Goal:** preserve conditioner smoothing, spacing, and UV footprint across UDIM tile transitions while keeping single-tile output byte-identical.

**Architecture:** freeze one tile+density frame at stroke start, condition every original/mirror event there, then inverse-map each conditioned dab to global UV and into its own target tile. Existing target-local hooks consume deterministic per-tile groups.

**Tech:** Rust, `egui::Pos2`, `umber_brush::{DabPlan, StrokeConditioner}`, `BTreeMap`, existing `local_texel`, existing paint staging.

---

### Task 1: Pin frame conversion and same-frame identity

**Files:** `crates/umber-paint/src/paint_state.rs`.

1. Add failing tests `stroke_frame_global_uv_round_trips_across_tiles_and_densities` and `same_frame_dabs_skip_the_float_round_trip`.
2. Run them under the repo flock and confirm RED for missing frame conversion.
3. Add private `StrokeFrame { tile, texels_per_uv }`, global-UV inverse, and dab-position/group-radius conversion helpers. Same-frame dabs and their radius argument return unchanged; other targets scale the radius argument by `target_tpv / frame_tpv`.
4. Re-run focused tests GREEN.
5. Run rustfmt on the touched file.

### Task 2: Preserve conditioning across original-event tile transitions

**Files:** `crates/umber-paint/src/paint_state.rs`.

1. Add failing `tile_crossing_preserves_exact_input_spacing` using a real two-tile mesh and exact input. Assert global-UV continuity and both target tiles.
2. Add failing `tile_crossing_does_not_reseed_smoothing` using non-exact input.
3. Capture `StrokeFrame` after stroke acceptance in `begin_stroke_styled`, using the start tile and its active-channel density.
4. Convert original UVs into that frame before `conditioner.push`; mirrors keep their own tile-local conditioning and direct staging. Remove only the original-event transition reset; keep active-tile view routing and `ensure_tile` behavior.
5. Group original conditioned dabs by each dab's global-UV target, limited to the pointer's previous/current tile, call `ensure_tile` for every dab-selected target, and call the existing target-local staging hook with converted dabs and the group's scaled radius argument. Same-frame groups bypass conversion.
6. Re-run both focused tests GREEN, then existing UDIM and seam tests.

### Task 3: Pin mixed-density geometry

**Files:** `crates/umber-paint/src/paint_state.rs`.

1. Add failing `mixed_density_conversion_preserves_uv_footprint` for a 256→512 texels/UV target, asserting global position and 2× target radius.
2. Keep the implementation minimal: use the Task-1 conversion helper, with no changes to brush-conditioner internals or target-local hook ordering.
3. Re-run focused conversion, continuity, mixed-density, and existing channel-density tests GREEN.

### Task 4: Route the finish tail through the same frame

**Files:** `crates/umber-paint/src/paint_state.rs`.

1. Add failing `drag_dot_finish_uses_the_frozen_frame` across a tile transition.
2. Change `end_stroke` to pass the frozen frame into the same dab-grouping path as live events; clear frame state only after the finish tail is staged.
3. Re-run finish, replay, mask, retouch, and full `umber-paint` suites.

### Task 5: Independent review, docs, and landing

**Files:** the design's locked documentation surfaces plus the kill report.

1. Run strict clippy for `umber-paint`, then `umber-app`; run both complete crate suites with real nonzero counts.
2. Run scorecard, parity, layers, rustfmt, and `git diff --check`.
3. Dispatch bounded independent review of the exact diff. Disposition every finding before landing.
4. Update `docs/specs/udim-design.md`, both affected requirement rows, generated `docs/parity.md`, `STATE.md`, `docs/ROADMAP.md`, and append the next live queue row read from the file.
5. Write `docs/loop/kill-reports/2026-11-28-udim-stroke-continuity.md` with RED/GREEN evidence, review verdict, and CI boundaries.
6. Commit path-limited with `.dragon/dcommit.py`, release the lock, push through `scripts/safe-push.py`, and verify `origin/master`.
7. Run targeted Ubuntu/Windows CI for the new continuity tests and inspect logs for nonzero execution.

### Implementation refinement discovered during TDD

Unrestricted mirror dab routing was rejected by real mirror tests. Final behavior: original events use the frozen frame and previous/current-tile dab routing; mirrors keep their own tile-local conditioning and direct staging; finish tails use the frozen conversion into the active target. This preserves the original goal while preventing phantom tiles, huge dirty regions, and mirror-island dab explosions.

### Non-goals

No deferred buffer, conditioner-internal rebase, new GPU pass, file-format change, mixed-density symmetry redesign, or release/tag action.
