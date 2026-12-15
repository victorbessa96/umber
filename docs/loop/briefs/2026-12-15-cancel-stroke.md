# Kill brief: W-B2 cancel-stroke (absorption B2)

Date: 2026-12-15. Author: Razul (dragon). Status: dispatch contract.

## Source

Absorption brief `docs/loop/briefs/2026-12-15-texturecraft-blender-absorption.md`
item B2 (Blender 5.1 commit 746c83811b, "Texture Paint strokes can be
cancelled with Esc"), under Bessa's 2026-12-15 absorb directive.

**The design note is the spec**: `docs/research/2026-12-15-cancel-stroke-design.md`
(commit `6fa17300`). Read it first, in full. This brief is the contract; the
design note carries the semantics, rulings, and anchors. Where they differ,
the design note wins and the difference goes in the report.

## Mission

Implement `PaintState::cancel_stroke()` per the design note's Engine API
section, plus the app-side Esc wiring (both views) with the release latch,
plus the test seams. A cancelled stroke leaves the document byte-identical to
its pre-stroke state, records nothing, and is not undoable.

## Files (lock wall — touch nothing else)

- `crates/umber-paint/src/paint_state.rs` (engine: `cancel_stroke`)
- `crates/umber-app/src/main.rs` (Esc binding + precedence)
- `crates/umber-app/src/uv_view.rs` (2D stroke-loop latch)
- `crates/umber-app/src/viewport.rs` (3D stroke-loop latch)
- `crates/umber-app/src/keyboard_journeys.rs` (app-level tests)
- this brief + `docs/loop/kill-reports/2026-12-15-cancel-stroke.md`

## Acceptance criteria

1. `cancel_stroke()` implements design-note Engine API items 1-7: restore
   BEFORE bytes inside the dirty union using the undo path's restore
   primitive; skip loudly on owner mismatch / missing plane / out-of-bounds
   rect; drop the conditioner's staged batches; drop `paint_capture` with no
   `record_paint_capture` call; reset stroke state; mask-mode strokes restore
   from `mask_stroke_before` with NO `MaskUndoEvent` pushed; empty capture =
   clean close; owner-deleted-mid-stroke tolerated (no double-retire).
2. App: Esc while `is_stroking()` cancels in BOTH the UV 2D view and the 3D
   viewport; stroke-cancel takes precedence over the other Esc handlers
   (flyout, graph canvas, palette) while stroking; the cancelled-until-
   primary-release latch prevents an immediate re-stroke and clears on
   pointer release; Esc when not stroking behaves exactly as today.
3. Retouch strokes (clone/smudge): Esc is a documented no-op — the stroke
   runs to release and is never partially committed. Note it in code and in
   the report.
4. Tests: engine seams (a)-(e) from the design note's Test-seams section,
   plus the keyboard-journey check (Esc during drag cancels; latch prevents
   immediate re-stroke; release re-arms).
5. No journal entry, no merge, and no undo-stack change from a cancelled
   stroke.

## Walls

- **Zero-cargo**: do not run `cargo fmt`, `clippy`, `test`, or any build.
  The dragon runs the wave battery.
- Do not commit. Do not touch `docs/loop/queue.md`. No new dependencies.
- Do not run the app.

## Report

`docs/loop/kill-reports/2026-12-15-cancel-stroke.md`: what changed (file:line
anchors), gates-not-run declaration (zero-cargo wall), UNVERIFIED list, any
deviation from the design note with rationale, owed follow-ups.

## Lane

Author claw: opencode default lane (`deepseek-v4.1-flash-free`, the
operator's pin). Cross-review per standing rules: a different model family
when the lane is healthy (flint canaried 2026-12-15), else the combined
same-family seat with the source-verified evidence rule, recorded in the
review artifact.