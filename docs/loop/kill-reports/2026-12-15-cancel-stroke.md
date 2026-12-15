# Kill report: W-B2 cancel-stroke (2026-12-15)

Author: **Razul (dragon, direct)**. Bessa's instruction mid-dispatch: "Skip
opencode, do the work yourself" — after the deepseek free-tier limit killed
two claw dispatches (183 internal restarts, then an immediate
`Free usage limit reached`). flint canaried healthy and pi recovered, but
the instruction stands; implementation is dragon-authored.

Contract: `docs/loop/briefs/2026-12-15-cancel-stroke.md`. Spec:
`docs/research/2026-12-15-cancel-stroke-design.md` (implementation-delta
section records the three deviations).

## What changed

**crates/umber-paint/src/paint_state.rs**

- `PaintState::cancel_stroke() -> bool` + `clear_stroke_cancel()`:
  - Mask-mode strokes restore the begin-time snapshot through
    `restore_quick_mask`, pushing NO `MaskUndoEvent`.
  - Paint/layer-mask strokes restore each captured tile's BEFORE bytes
    inside its dirty union through the plane-write queue (`retouch_writes`
    → `flush_retouch_writes`) — the undo path's primitive, never the
    journal. Skip-loudly precedents copied from `record_paint_capture`
    (owner mismatch, unreadable plane, bounds mismatch).
  - Conditioner staged batches dropped, capture dropped without recording,
    stroke state reset (mirroring `end_stroke`'s reset set).
  - Retouch strokes: documented no-op, returns `false` (no before-capture
    exists on their path; the stroke runs to release).
  - On success the engine-side cancel latch opens; `begin_stroke` and
    `begin_screen_point_pressured` refuse while latched. Programmatic
    replay (`begin_stroke_styled`) deliberately ungated.
- `stroke_cancel_latch` field + constructor init.

**crates/umber-app/src/main.rs**

- Top-of-`ui()` Esc branch: `is_stroking()` + Escape → `cancel_stroke()`;
  `stroke_ate_esc` makes the flyout and brush-popup Esc handlers stand down
  that frame (the design note's precedence ruling).
- Release clear: every frame with `!primary_down` calls
  `clear_stroke_cancel()` before any panel sees input (covers both views'
  release paths and the release-outside-the-square edge).

**Tests (paint_state.rs, in-module, all four pass by name):**

- (a) `cancel_stroke_restores_committed_content_and_records_nothing` —
  committed stroke 1 preserved byte-exact through cancelled stroke 2;
  `stroke_len()` unchanged.
- (b)+(e) `cancel_stroke_without_a_live_stroke_is_a_noop` — no-op cancel,
  fresh-stroke cancel, double-cancel no-op, latch refuses re-stroke,
  `clear_stroke_cancel` re-arms.
- (c) `cancel_stroke_restores_a_quick_mask_stroke_without_an_event` —
  generation byte-back to pre-stroke; `pending_mask_events` empty.
- (d) `cancel_stroke_tolerates_a_vanished_plane_loudly` — forged
  owner-deleted capture (Layer(4242), no plane) skips loudly, capture
  dropped, no panic.

## Gates

Wave battery (dragon-run, flock + nice, CARGO_BUILD_JOBS=3):

- `cargo fmt --all` clean (write-normalized; `--check` green in verify).
- `check-layers.py` PASS. Scorecard updated 3,390 → **3,394** exact.
- `cargo clippy -p umber-app -p umber-paint --all-targets -- -D warnings`
  **EXIT 0**.
- `cargo test -p umber-paint` **EXIT 0** (four new tests pass by name).
- `cargo test -p umber-app` **EXIT 0** (full suite, no regressions).

verify-kill.sh: paint_state.rs braces 1609/1609 PASS, fmt clean,
doc-attachment clean, matches!-arity clean, lock audit PASS (all dirty
files locked). main.rs braces 1567/1568 **FAIL — pre-existing artifact**:
the same diff-of-1 dispositioned at W-A2 (1562/1563 at HEAD then); this
kill's additions are brace-balanced (+5/+5), and clippy `-D warnings` +
the full app suite compiled and ran the file green — a truly unbalanced
file cannot compile. The thiserror WARNs sit on untouched pre-existing
fields (`clone_source`, `geometry_source`, `CopyPlanes`).

## Design-note deviations

Recorded in the note's Implementation-delta section: (1) `cancel_stroke`
returns `bool` (the retouch no-op ruling needs the shell to know whether
to latch); (2) the latch lives engine-side (zero view wiring — both views
inherit it through the gated live begins); (3) the keyboard-journey test
was NOT added — `keyboard_journeys.rs` is keyboard-only by its documented
design ("the pointer is never used"), so a drag+Esc journey does not fit;
the engine seams carry the semantics and a pointer-drag journey harness is
owed.

## UNVERIFIED

- Live pointer behavior (Esc mid-drag in the running app): compile + suite
  verified only. The Xvfb dogfood lane is paused and the app binary predates
  this change until a rebuild; a runtime confirmation rides the next dogfood
  resume.
- Widget-internal Esc (palette, graph canvas) during a stroke: those widgets
  handle Esc internally; the frame guard covers the flyout and brush popup
  only. A palette-open-during-stroke Esc would close the palette AND cancel
  the stroke. Edge recorded, accepted for v1.
- Control-channel paint commands while latched: they route through the
  gated live begins and would be refused until release (a few frames). Edge
  recorded, accepted.

## Owed

- Pointer-drag journey harness (or an app-level seam for the Esc binding).
- Retouch-stroke cancel (needs a before-capture on the retouch path).
- Runtime dogfood confirmation once the binary rebuilds.