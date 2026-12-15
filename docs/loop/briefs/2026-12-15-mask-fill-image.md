# Kill brief: W-B3 mask fill from image (absorption B9)

Date: 2026-12-15. Author: Razul (dragon). Status: dispatch contract —
**DISPATCH-BLOCKED until W-B2 lands** (paint_state.rs wall overlap + the
opencode lane serializes).

## Source

Absorption brief item B9 / TextureCraft #373 ("Mask Fill effects can take an
image source"), under Bessa's 2026-12-15 absorb directive. Parity batch 1
verdict: ABSORB-candidate (small-medium) — the engine half-exists
(`publish_fill` takes raw RGBA rasters; decode readers exist and are
fuzz-tested).

## Mission

"Fill the active mask from an image": the user picks an image in the mask UI;
Umber decodes it, converts to coverage (v1: luminance; alpha-channel source
is a follow-up), and publishes it into the active mask target (quick mask or
the layer mask being edited) as ONE undoable step.

## Files (lock wall — touch nothing else)

- `crates/umber-paint/src/paint_state.rs` (engine: mask-coverage publish hook)
- `crates/umber-app/src/brush_panel.rs` (mask controls + the picker button)
- `crates/umber-app/src/fill_layer.rs` (only if the fill-mask UI lives here)
- `crates/umber-app/src/commands.rs` (command-id registry, if exposed)
- this brief + `docs/loop/kill-reports/2026-12-15-mask-fill-image.md`

## Design anchors

- `publish_fill` / `publish_fill_channel` (paint_state.rs:3341 / :3375): the
  raster-publish precedent for fill planes. The mask-coverage hook mirrors
  that shape but targets the mask, never pixels.
- QuickMask API (undo-ops: `QuickMaskOp::from_event`,
  `QuickMaskUndoStack::push/undo/redo`): the new hook rides ONE undo step
  through the existing mask event path (`MaskUndoEvent`), never bypasses it.
- Decode: the existing PNG/EXR readers (import_asset.rs; reader fuzz targets
  already guard them). No new image library.
- Picker precedent: `rfd::FileDialog` (open_project, main.rs:4799).

## Acceptance criteria

1. The engine hook publishes image-derived coverage into the active mask
   target. Replacement-vs-gate semantics follow the existing mask model; if
   replacement is wrong for layer masks, record the judgment in the report.
2. One undo step through the existing mask undo path; redo restores.
3. UI: a picker button in the mask controls; a decode failure reports via the
   `notify_error` precedent and leaves the mask untouched.
4. Tests: engine hook (coverage bytes land; undo/redo), the decode-failure
   path, and a UI smoke.
5. No behavior change to existing fill/mask paths.

## Walls

- **Zero-cargo**: no `cargo fmt`/`clippy`/`test`/build. The dragon runs the
  battery.
- Do not commit. Do not touch `docs/loop/queue.md`. No new dependencies.
  Do not run the app.
- Only the files in the lock wall.

## Report

`docs/loop/kill-reports/2026-12-15-mask-fill-image.md`: what changed
(file:line anchors), gates-not-run declaration, UNVERIFIED list, deviations
with rationale, owed follow-ups.

## Lane

Author claw: opencode default lane (`deepseek-v4.1-flash-free`). Cross-review
per standing rules (different family when the lane is healthy; else the
combined same-family seat with the source-verified evidence rule, recorded).