# Kill report: B5 Color Sampling parity check (research, docs-only)

- Date: 2026-12-17. Author: Razul (dragon-direct, lighter-process research per umber-wave-ops; no claw, no battery).
- Base/HEAD at authoring: `3fab054b937d770b7756f32bd3bd288f89b84b2c` (== origin/master). Kill lock `b5-color-sampling-parity` over the two new docs + `docs/loop/queue.md` only.
- Commission: `~/.hermes/state/active-hunts/umber-b5-color-sampling-parity-2026-12-17.constraints.md` (cron `project-watch-lai-umber`, 2026-12-17 08:41 fire). Brief: `docs/loop/briefs/2026-12-17-b5-color-sampling-parity.md`.

## Verdict

**PARTIAL.** Corner-domain UV accuracy at 3D picks is ALREADY-HAVE; drag-accumulate blending picks (candidate 1, wholly) and interpolated attribute-accurate color sampling (candidate 2's color half) are ABSENT. The 2026-12-15 "eyedropper exists" note is accurate but insufficient as parity proof — it evidences the click-pick, not either candidate behavior.

## Current evidence with file:line anchors (re-derived at HEAD `3fab054b`)

- Click-only gating, both views: `crates/umber-app/src/viewport.rs:1217-1221` (`clicked_by(Primary)` + "not a drag" doc `:1212-1216`); `crates/umber-app/src/uv_view.rs:245-246` (`ctrl && alt && primary_clicked()`), pick struct `uv_view.rs:61-65`, one-shot handoff `:125-127` / `:253-259`.
- Single nearest-texel readback everywhere: `viewport.rs:1237-1243` (round index), `main.rs:7743-7760` (`material_texel`, floor `:7744-7747`), inspector `uv_view.rs:615-621`. No blend/accumulate state in any pick chain; shell routing `main.rs:698-699`, `:793-810`.
- Corner-domain UV ALREADY-HAVE: `crates/umber-mesh/src/raycast.rs:145-151` (`uv_at` = barycentric `lerp2` over corner UVs, helper `:31`), used by every 3D pick via `viewport.rs:2415` (`pick_with`); pinned by `viewport.rs:3402` (`pick_uv_center_hits_center_uv`), `:3912` (`pick_uv_corner_misses`), `:4009`/`:4229` (ortho picks).
- No attribute substrate beyond UVs: `crates/umber-mesh/src/lib.rs:68-85` (`MeshData` = positions/normals/uvs/indices/materials).
- Channel scope: 3D pick baseColor-only (`crates/umber-paint/src/paint_state.rs:7229-7232` `read_tile`); UV pick channel-aware (`main.rs:7797`, all-channel `main.rs:7820-7865`).
- Prior-picker context honored: all-channel material picker (`docs/loop/kill-reports/2026-11-24-umber-material-picker-all-channels.md`, claim `7ccf37d0`, impl `663632c0`) and coverage kill (`docs/loop/kill-reports/2026-11-25-umber-material-picker-coverage.md`, claim `50d0d530`, impl `a40cdb7f`) shipped Ctrl+Alt+click fill picking — nearest-texel, click-only; neither touched drag-accumulate or interpolation, and their deferred lists already excluded a 3D-viewport material pick.
- Single-pick-site census re-confirmed: `docs/loop/kill-reports/2026-10-19-display-chain-eyedropper.md:41-56`.

## Gap analysis

1. Candidate 1 (drag-accumulate blending picks): no drag input, no sample accumulation, no blending rule in any view — the entire candidate is missing.
2. Candidate 2 (attribute-accurate corner-domain sampling): UV half present and test-pinned; color half missing — picks quantize to one nearest texel, so sub-texel picks can return the wrong-side texel instead of an interpolated sample. Bilinear machinery exists in-repo (`crates/umber-graph/src/nodes/spatial.rs:153`, `post.rs:318`) but is unwired to picking.
3. UNVERIFIED: exact Blender 5.1 semantics of 43cf72f1b8 / 7178bae1d1 (no external web per constraints); candidate wording taken at face value.

## Target and acceptance criteria (future kill — NOT opened; Bessa-gated)

Exact lock wall: `crates/umber-app/src/viewport.rs`, `crates/umber-app/src/main.rs`, `crates/umber-app/src/uv_view.rs`, `docs/loop/queue.md` (+ `crates/umber-mesh/src/raycast.rs` only if a shared interpolation helper is extracted).

Proposed test names: `eyedropper_drag_accumulates_blended_sample`, `eyedropper_click_sample_unchanged_by_drag_path`, `material_texel_bilinear_interpolates_fractional_uv`, `material_texel_bilinear_identity_at_texel_center`, `viewport_pick_fractional_uv_interpolates`.

Criteria: drag-accumulate pick with a decided blend rule, click behavior byte-identical to today; bilinear color sampling identity at exact texel centers; no `MeshData`/`uv_at`/display-chain changes; i18n both locales if new strings appear. Full detail in the brief.

## Verification plan

- This lane: docs gates only — `python3 scripts/check-layers.py`, `python3 scripts/scorecard.py --check`; anchors re-read at HEAD before writing (done; every cite above came from a live read this session).
- Future kill: standard wave battery at consumption (rustfmt, clippy -D warnings, `cargo test -p umber-app` under flock, layers, scorecard), RED-GREEN on the named tests.

## Walls and non-goals

- No implementation code; no future behavior-changing kill opened here.
- No external web fetch; upstream semantics named UNVERIFIED.
- No pre-existing doc edited; one queue row appended (662).
- Non-goals: per-corner color attribute domains (no substrate), pick-into mask/alpha channels, GPU-side sampling, 3D-viewport material pick (separately deferred by the 2026-11-24 report).

## Runtime non-coverage

- No app launch, no GUI run, no cargo/test execution (docs-only wall).
- All behavioral claims are structural code reads at HEAD `3fab054b`; existing pick tests were read, not re-run. Ad-hoc verification only — not suite green.

## Disposition

LANDED docs-only: brief + this report + queue row 662, committed under kill lock `b5-color-sampling-parity`, pushed via `scripts/safe-push.py` bare, origin read-back verified. Gap recorded for a Bessa-greenlit future kill; nothing else in the tree touched. Deviations: none. Owed follow-ups: Bessa ruling on the two acceptance criteria; the drag-accumulate blend rule is a design decision the future brief must settle.